//! theme: database_tests
//! Match database operations and migrations with integration tests in the same crate.
mod concurrency;
mod isolation;
pub(super) mod test_modules;

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use super::OwnerModuleFinding;
use super::funcs_for_cargo_metadata::{CargoPackage, workspace_packages};
use crate::git_worktree::{Worktree, is_sql};
use test_modules::TestModules;

pub const DATABASE_TEST_RULES: std::ops::RangeInclusive<u16> = 61..=63;
const OPERATION: u16 = 61;
const MIGRATION: u16 = 62;
const SUITE: u16 = 63;
const ALL_MIGRATIONS: &str = "tests/migrations/tests_for_all_migrations.rs";

pub(super) fn test_rule(path: &Path) -> Option<u16> {
    if path.extension()? != "rs" || !path.file_stem()?.to_str()?.starts_with("tests_for_") {
        return None;
    }
    if path == Path::new(ALL_MIGRATIONS) {
        Some(SUITE)
    } else if path.starts_with("tests/migrations") {
        Some(MIGRATION)
    } else if path.starts_with("tests/databases") {
        Some(OPERATION)
    } else {
        None
    }
}

fn operation_test(path: &Path) -> Option<PathBuf> {
    let path = path.strip_prefix("src").unwrap_or(path);
    let relative = path.strip_prefix("databases").ok()?;
    let mut parts = relative.iter();
    let kind = parts.next()?.to_str()?;
    let relations = parts.next()?;
    let file = Path::new(parts.next()?);
    let operation = file.file_stem()?.to_str()?;
    // Only operation files have test mirrors. Module declarations do not own tests.
    if !matches!(kind, "query" | "mutation")
        || parts.next().is_some()
        || (file.extension()? != "rs" && !is_sql(file))
        || operation == "mod"
    {
        return None;
    }
    Some(
        Path::new("tests/databases")
            .join(kind)
            .join(relations)
            .join(format!("tests_for_{operation}.rs")),
    )
}

fn migration_test(path: &Path) -> Option<PathBuf> {
    if path.parent()? != Path::new("migrations") || !is_sql(path) {
        return None;
    }
    // SQLx reversible migrations have two distinct owners, e.g. add_price.up.sql and add_price.down.sql.
    let stem = path.file_stem()?.to_str()?.replace('.', "_");
    Some(Path::new("tests/migrations").join(format!("tests_for_{stem}.rs")))
}

// An expected file with no owner is an orphan. Multiple owners cannot share one test.
#[derive(Default)]
struct Pair {
    owners: Vec<PathBuf>,
    present: bool,
}

type Pairs = BTreeMap<(u16, PathBuf), Pair>;

fn same_operation(left: &Path, right: &Path) -> bool {
    left.parent() == right.parent() && left.file_stem() == right.file_stem()
}

fn add_owner(pair: &mut Pair, number: u16, source: &Path) {
    // Only companions of the same operation may share a test. A different root or
    // a colliding migration name still requires an ambiguity diagnostic.
    if number == OPERATION
        && let Some(owner) = pair
            .owners
            .iter_mut()
            .find(|owner| same_operation(owner, source))
    {
        // Keep the Rust diagnostic and exemption path stable regardless of extension ordering.
        if !is_sql(source) {
            source.clone_into(owner);
        }
        return;
    }
    pair.owners.push(source.to_owned());
}

fn collect(tree: &Worktree, base: &Path, src_is_package: bool) -> Pairs {
    let mut pairs = Pairs::new();
    // Discover tests and sources independently so a missing side still produces a finding.
    for source in &tree.sources {
        // Workspace members own their own operation and migration tests.
        let Ok(relative) = source.strip_prefix(base) else {
            continue;
        };
        // A member named src owns its databases/ tree even when the parent also has a package.
        if src_is_package && relative.starts_with("src/databases") {
            continue;
        }
        // Test files do not constitute operation implementations.
        if let Some(number) = test_rule(relative) {
            pairs.entry((number, source.clone())).or_default().present = true;
            continue;
        }
        let target = operation_test(relative)
            .map(|test| (OPERATION, test))
            .or_else(|| migration_test(relative).map(|test| (MIGRATION, test)));
        // Only recognized operation and migration paths can claim a test.
        if let Some((number, test)) = target {
            let pair = pairs.entry((number, base.join(test))).or_default();
            add_owner(pair, number, source);
        }
    }
    // One stable path per crate keeps suite exemptions independent of migration order.
    if tree
        .root
        .join(base)
        .join("migrations")
        .symlink_metadata()
        .is_ok_and(|meta| meta.is_dir())
    {
        let suite = base.join(ALL_MIGRATIONS);
        pairs
            .entry((SUITE, suite.clone()))
            .or_default()
            .owners
            .push(suite);
    }
    pairs
}

fn selected_pair(
    paths: &BTreeSet<PathBuf>,
    base: &Path,
    number: u16,
    owner: &Path,
    test: &Path,
) -> bool {
    if paths.contains(owner) || paths.contains(test) {
        return true;
    }
    match number {
        // Selecting the SQL companion must also select the Rust owner of a paired operation.
        OPERATION => paths.iter().any(|p| is_sql(p) && same_operation(p, owner)),
        SUITE => {
            let migrations = base.join("migrations");
            paths
                .iter()
                .any(|p| p.parent() == Some(&migrations) && is_sql(p))
        }
        _ => false,
    }
}

type TestPackages = BTreeMap<PathBuf, Option<CargoPackage>>;

fn test_packages(root: &Path) -> io::Result<TestPackages> {
    // Keep the root in scope even when its Cargo target or manifest is missing.
    let mut packages = BTreeMap::from([(PathBuf::new(), None)]);
    let manifest = root.join("Cargo.toml");
    if !manifest.is_file() {
        return Ok(packages);
    }
    for package in workspace_packages(&manifest)? {
        let Some(base) = package
            .manifest_path
            .parent()
            .and_then(|p| p.strip_prefix(root).ok())
        else {
            continue;
        };
        packages.insert(base.to_owned(), Some(package));
    }
    Ok(packages)
}

fn finding(number: u16, path: &Path, cause: String) -> OwnerModuleFinding {
    let rule = match number {
        OPERATION => "DATABASE_OPERATION_TEST",
        MIGRATION => "DATABASE_MIGRATION_TEST",
        SUITE => "DATABASE_MIGRATION_SUITE",
        _ => unreachable!(),
    };
    OwnerModuleFinding {
        rule,
        path: path.to_owned(),
        line: 1,
        cause,
    }
}

enum TestProblem {
    Required(&'static str),
    UnverifiedWiring,
}

fn check_pair(
    tree: &Worktree,
    package: Option<&CargoPackage>,
    modules: &mut Option<TestModules>,
    number: u16,
    test: &Path,
    pair: &Pair,
) -> io::Result<Option<TestProblem>> {
    let message = if pair.owners.is_empty() {
        "Orphan database test. No matching operation or migration remains for"
    } else if number == MIGRATION && test.ends_with(ALL_MIGRATIONS) {
        "The suite name is reserved and cannot serve as an individual test"
    } else if pair.owners.len() > 1 {
        "Multiple sources claim the same test file"
    } else if !pair.present {
        "Missing database integration test"
    } else {
        let modules = match modules {
            Some(modules) => modules,
            None => modules.insert(TestModules::collect(tree, package)?),
        };
        return Ok(modules.problem(test));
    };
    Ok(Some(TestProblem::Required(message)))
}

#[derive(Default)]
pub struct DatabaseTestReview {
    pub enabled: BTreeSet<u16>,
    pub findings: Vec<OwnerModuleFinding>,
    pub sqlx_dependency: bool,
    pub sqlx_migrations: bool,
    unverified: BTreeMap<u16, BTreeSet<PathBuf>>,
}

impl DatabaseTestReview {
    fn report(&mut self, number: u16, owner: &Path, test: &Path, problem: &TestProblem) {
        let cause = match problem {
            TestProblem::Required(message) => {
                format!("{message} {}. Cannot be exempted.", test.display())
            }
            TestProblem::UnverifiedWiring => {
                self.unverified
                    .entry(number)
                    .or_default()
                    .insert(owner.to_owned());
                format!(
                    "Cannot verify conditional test wiring for {}. After confirming Cargo discovers the test, use exempt {number} --file {} --reason <reason>.",
                    test.display(),
                    owner.display()
                )
            }
        };
        self.findings.push(finding(number, owner, cause));
    }

    // Both writing and applying a lock entry require fresh evidence for this exact diagnostic.
    pub fn allows_exemption(&self, number: u16, path: &Path) -> bool {
        self.unverified
            .get(&number)
            .is_some_and(|paths| paths.contains(path))
    }
}

fn check_package(
    tree: &Worktree,
    base: &Path,
    packages: &TestPackages,
    selected: Option<&BTreeSet<PathBuf>>,
    rules: &[u16],
    review: &mut DatabaseTestReview,
) -> io::Result<()> {
    let package = packages[base].as_ref();
    let src_is_package = packages.contains_key(&base.join("src"));
    let mut modules = None;
    // All pairs in one package use the same integration test targets.
    for ((number, test), pair) in collect(tree, base, src_is_package) {
        if !rules.is_empty() && !rules.contains(&number) {
            continue;
        }
        let mut owners = pair
            .owners
            .iter()
            .chain(pair.owners.is_empty().then_some(&test))
            .filter(|owner| {
                selected.is_none_or(|paths| selected_pair(paths, base, number, owner, &test))
            })
            .peekable();
        if owners.peek().is_none() {
            continue;
        }
        review.enabled.insert(number);
        let Some(problem) = check_pair(tree, package, &mut modules, number, &test, &pair)? else {
            continue;
        };
        for owner in owners {
            review.report(number, owner, &test, &problem);
        }
    }
    Ok(())
}

// File selectors narrow the report, while counterpart and module discovery use the whole worktree.
pub fn check_database_tests(
    selected: &Worktree,
    restricted: bool,
    rules: &[u16],
) -> io::Result<DatabaseTestReview> {
    let mut review = DatabaseTestReview::default();
    let root = &selected.root;
    let check_pairs = rules.is_empty() || rules.iter().any(|n| DATABASE_TEST_RULES.contains(n));
    let relevant = check_pairs
        && selected.sources.iter().any(|path| {
            path.iter()
                .any(|part| part == "migrations" || part == "databases")
        });
    // A member can have a migrations directory before it contains any scanned source files.
    let inspect_suites = !restricted && (rules.is_empty() || rules.contains(&SUITE));
    let explicit_entrypoint = rules
        .iter()
        .any(|number| matches!(number, 72 | 76 | 79 | 97));
    let inspect_sqlx = explicit_entrypoint || rules.is_empty() && !restricted;
    if !relevant && !inspect_suites && !inspect_sqlx {
        return Ok(review);
    }
    let packages = match test_packages(root) {
        // An optional workspace probe must not require Cargo in unrelated repositories.
        Err(_) if !explicit_entrypoint && !relevant && !root.join("migrations").is_dir() => {
            return Ok(review);
        }
        result => result?,
    };
    if inspect_sqlx {
        // Cargo resolves inherited declarations and reports the package name
        // separately from a dependency rename. --no-deps excludes transitives.
        review.sqlx_dependency = packages.values().flatten().any(|package| {
            package
                .dependencies
                .iter()
                .any(|dependency| dependency.name == "sqlx")
        });
        review.sqlx_migrations = review.sqlx_dependency
            && packages.keys().any(|base| {
                root.join(base)
                    .join("migrations")
                    .symlink_metadata()
                    .is_ok_and(|meta| meta.is_dir())
            });
    }
    if !relevant && !inspect_suites {
        return Ok(review);
    }
    let complete = restricted
        .then(|| Worktree::discover_at(root.clone(), None))
        .transpose()?;
    let tree = complete.as_ref().unwrap_or(selected);
    let paths = restricted.then_some(&selected.sources);
    // Resolve package boundaries against the complete workspace, even for file selectors.
    for base in packages.keys() {
        // A package with no relevant sources may still need an empty-directory migration suite.
        if !relevant && !root.join(base).join("migrations").is_dir() {
            continue;
        }
        check_package(tree, base, &packages, paths, rules, &mut review)?;
    }
    Ok(review)
}
