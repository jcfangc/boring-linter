//! theme: database_tests
//! Match Rust database operations and SQL migrations with integration tests in the same crate.
mod test_modules;

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use super::OwnerModuleFinding;
use super::funcs_for_cargo_metadata::workspace_packages;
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
    if !matches!(kind, "query" | "mutation")
        || parts.next().is_some()
        || file.extension()? != "rs"
        || file == Path::new("mod.rs")
    {
        return None;
    }
    let operation = file.file_stem()?.to_str()?;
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

fn collect(tree: &Worktree, base: &Path) -> Pairs {
    let mut pairs = Pairs::new();
    for source in &tree.sources {
        let Ok(relative) = source.strip_prefix(base) else {
            continue;
        };
        if let Some(number) = test_rule(relative) {
            pairs.entry((number, source.clone())).or_default().present = true;
            continue;
        }
        let target = operation_test(relative)
            .map(|test| (OPERATION, test))
            .or_else(|| migration_test(relative).map(|test| (MIGRATION, test)));
        if let Some((number, test)) = target {
            pairs
                .entry((number, base.join(test)))
                .or_default()
                .owners
                .push(source.clone());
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
        OPERATION => paths.contains(&owner.with_extension("sql")),
        SUITE => {
            let migrations = base.join("migrations");
            paths
                .iter()
                .any(|p| p.parent() == Some(&migrations) && is_sql(p))
        }
        _ => false,
    }
}

fn test_targets(root: &Path) -> io::Result<BTreeMap<PathBuf, Vec<PathBuf>>> {
    let mut packages = BTreeMap::from([(PathBuf::new(), Vec::new())]);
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
        let entries = package
            .targets
            .into_iter()
            .filter(|target| target.test && target.kind.iter().any(|kind| kind == "test"))
            .filter_map(|target| target.src_path.strip_prefix(root).ok().map(Path::to_owned))
            .collect();
        packages.insert(base.to_owned(), entries);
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

fn check_pair(
    tree: &Worktree,
    entries: &[PathBuf],
    modules: &mut Option<TestModules>,
    number: u16,
    test: &Path,
    pair: &Pair,
) -> io::Result<Option<String>> {
    let problem = if pair.owners.is_empty() {
        return Ok(Some(
            "Orphan database test. No matching operation or migration remains.".into(),
        ));
    } else if number == MIGRATION && test.ends_with(ALL_MIGRATIONS) {
        Some("The suite name is reserved and cannot serve as an individual test")
    } else if pair.owners.len() > 1 {
        Some("Multiple sources claim the same test file")
    } else if !pair.present {
        Some("Missing database integration test")
    } else {
        let modules = match modules {
            Some(modules) => modules,
            None => modules.insert(TestModules::collect(tree, entries)?),
        };
        modules.problem(test)
    };
    Ok(problem.map(|message| format!("{message} {}.", test.display())))
}

#[derive(Default)]
pub struct DatabaseTestReview {
    pub enabled: BTreeSet<u16>,
    pub findings: Vec<OwnerModuleFinding>,
}

fn check_package(
    tree: &Worktree,
    base: &Path,
    entries: &[PathBuf],
    selected: Option<&BTreeSet<PathBuf>>,
    rules: &[u16],
    review: &mut DatabaseTestReview,
) -> io::Result<()> {
    let mut modules = None;
    for ((number, test), pair) in collect(tree, base) {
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
        if let Some(cause) = check_pair(tree, entries, &mut modules, number, &test, &pair)? {
            review
                .findings
                .extend(owners.map(|owner| finding(number, owner, cause.clone())));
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
    let relevant = selected.sources.iter().any(|path| {
        path.iter()
            .any(|part| part == "migrations" || part == "databases")
    });
    if !relevant && (restricted || !root.join("migrations").is_dir()) {
        return Ok(review);
    }
    let complete = restricted
        .then(|| Worktree::discover_at(root.clone(), None))
        .transpose()?;
    let tree = complete.as_ref().unwrap_or(selected);
    let paths = restricted.then_some(&selected.sources);
    for (base, entries) in test_targets(root)? {
        check_package(tree, &base, &entries, paths, rules, &mut review)?;
    }
    Ok(review)
}
