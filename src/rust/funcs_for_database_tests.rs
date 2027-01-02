//! theme: database_tests
//! Match database operations and migrations with integration tests in the same crate.

// boring:reason[110] Test paths and database operations use one package-relative identity. Keep migration and operation matching beside its derivation.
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

use crate::consts::{
    DATABASE_MIGRATION_SUITE as SUITE, DATABASE_MIGRATION_TEST as MIGRATION,
    DATABASE_OPERATION_TEST as OPERATION,
};

pub const DATABASE_TEST_RULES: std::ops::RangeInclusive<u16> = OPERATION..=SUITE;
const ALL_MIGRATIONS: &str = "tests/migrations/tests_for_all_migrations.rs";

const SOURCE: &str = "src";
const DATABASES: &str = "databases";
const MIGRATIONS: &str = "migrations";
const DATABASE_TESTS: &str = "tests/databases";
const MIGRATION_TESTS: &str = "tests/migrations";
const RUST: &str = "rs";
const TEST_PREFIX: &str = "tests_for_";
const MODULE: &str = "mod";
const QUERY: &str = "query";
const MUTATION: &str = "mutation";
const SEPARATOR: char = '.';
const IDENTIFIER_SEPARATOR: &str = "_";

pub(super) fn test_rule(path: &Path) -> Option<u16> {
    // Only Rust test modules participate in the mirror convention.
    if path.extension()? != RUST || !path.file_stem()?.to_str()?.starts_with(TEST_PREFIX) {
        // Ignore test binaries, helpers and SQL fixtures.
        return None;
    }
    // The suite is reserved even though its filename looks like an individual migration test.
    if path == Path::new(ALL_MIGRATIONS) {
        // Give the whole history its own obligation.
        return Some(SUITE);
    }
    path.starts_with(MIGRATION_TESTS)
        .then_some(MIGRATION)
        .or_else(|| path.starts_with(DATABASE_TESTS).then_some(OPERATION))
}

fn operation_test(path: &Path) -> Option<PathBuf> {
    let path = path.strip_prefix(SOURCE).unwrap_or(path);
    let relative = path.strip_prefix(DATABASES).ok()?;
    let mut parts = relative.iter();
    let kind = parts.next()?.to_str()?;
    let relations = parts.next()?;
    let file = Path::new(parts.next()?);
    let operation = file.file_stem()?.to_str()?;
    // Only operation files have test mirrors. Module declarations do not own tests.
    if !matches!(kind, QUERY | MUTATION)
        || parts.next().is_some()
        || (file.extension()? != RUST && !is_sql(file))
        || operation == MODULE
    {
        // Reject nested helpers even when their leaf names look like operations.
        return None;
    }
    Some(
        Path::new(DATABASE_TESTS)
            .join(kind)
            .join(relations)
            .join(format!("{TEST_PREFIX}{operation}.{RUST}")),
    )
    // boring:reason[51] The cursor consumes three components and must verify exhaustion before emitting the mirror.
}

fn migration_test(path: &Path) -> Option<PathBuf> {
    // SQLx resolves migration files at the top level of the migration directory.
    if path.parent()? != Path::new(MIGRATIONS) || !is_sql(path) {
        // Nested SQL fixtures cannot claim a migration test.
        return None;
    }
    // Keep the up and down directions in distinct Rust module names.
    let stem = path
        .file_stem()?
        .to_str()?
        .replace(SEPARATOR, IDENTIFIER_SEPARATOR);
    Some(Path::new(MIGRATION_TESTS).join(format!("{TEST_PREFIX}{stem}.{RUST}")))
}

// An expected file with no owner is an orphan. Multiple owners cannot share one test.
#[derive(Default)]
struct Pair {
    owners: Vec<PathBuf>,
    present: bool,
}

// Distinguish the suite from a migration that happens to map to the same Rust path.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Obligation {
    number: u16,
    test: PathBuf,
}

type Pairs = BTreeMap<Obligation, Pair>;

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
            // Keep one canonical owner when both implementations are present.
            source.clone_into(owner);
        }
        return;
    }
    pair.owners.push(source.to_owned());
}

fn collect(tree: &Worktree, base: &Path, src_is_package: bool, migrations: bool) -> Pairs {
    let mut pairs = Pairs::new();
    // Discover tests and owners independently so either can be missing.
    let nested = src_is_package.then(|| Path::new(SOURCE).join(DATABASES));
    // Borrow the original source until a recognized test or owner needs storage.
    for source in &tree.sources {
        // boring:reason[25] Membership depends on the current package and its nested source crate.
        let Some(relative) = source.strip_prefix(base).ok().filter(|path| {
            // A nested src crate owns its own databases subtree.
            !nested
                .as_ref()
                .is_some_and(|prefix| path.starts_with(prefix))
        }) else {
            // Leave other packages to their own indexes.
            continue;
        };
        // boring:reason[25] Test modules supply presence, while implementations supply ownership in the same index.
        if let Some(number) = test_rule(relative) {
            // Keep an orphan even if no implementation follows.
            pairs
                .entry(Obligation {
                    number,
                    test: source.clone(),
                })
                .or_default()
                .present = true;
            continue;
        }
        let target = operation_test(relative)
            .map(|test| Obligation {
                number: OPERATION,
                test: base.join(test),
            })
            .or_else(|| {
                // A migration can only claim its direction-specific mirror.
                migration_test(relative).map(|test| Obligation {
                    number: MIGRATION,
                    test: base.join(test),
                })
            });
        // boring:reason[25] A source may be unrelated to either mirror convention.
        if let Some(key) = target {
            // Merge companions before evaluating ambiguity.
            let number = key.number;
            add_owner(pairs.entry(key).or_default(), number, source);
        }
    }
    // One stable path per crate keeps suite exemptions independent of migration order.
    if migrations {
        // Even an empty migration directory requires a suite.
        let suite = base.join(ALL_MIGRATIONS);
        pairs
            .entry(Obligation {
                number: SUITE,
                test: suite.clone(),
            })
            .or_default()
            .owners
            .push(suite);
    }
    pairs
    // boring:reason[51] Tests and implementations arrive in either order and the suite may complete an existing entry last.
}

fn selected_pair(
    paths: &BTreeSet<PathBuf>,
    base: &Path,
    number: u16,
    owner: &Path,
    test: &Path,
) -> bool {
    // Both sides of the pair are valid explicit selectors.
    if paths.contains(owner) || paths.contains(test) {
        // Direct matches need no companion lookup.
        return true;
    }
    // Expand only selectors with additional implied obligations.
    match number {
        // Selecting the SQL companion must also select the Rust owner of a paired operation.
        OPERATION => paths.iter().any(|p| is_sql(p) && same_operation(p, owner)),
        // Any migration in this package exercises its history.
        SUITE => {
            // Restrict the lookup to immediate children of this package.
            let migrations = base.join(MIGRATIONS);
            paths
                .iter()
                .any(|p| p.parent() == Some(&migrations) && is_sql(p))
        }
        // Individual migration tests have no companion selectors.
        _ => false,
    }
}

type TestPackages = BTreeMap<PathBuf, Option<CargoPackage>>;

const ROOT: &str = "";
const MANIFEST: &str = "Cargo.toml";
const OPERATION_CODE: &str = "DATABASE_OPERATION_TEST";
const MIGRATION_CODE: &str = "DATABASE_MIGRATION_TEST";
const SUITE_CODE: &str = "DATABASE_MIGRATION_SUITE";
const FILE_START: usize = 1;
const ORPHAN: &str = "Orphan database test. No matching operation or migration remains for";
const RESERVED: &str = "The suite name is reserved and cannot serve as an individual test";
const AMBIGUOUS: &str = "Multiple sources claim the same test file";
const MISSING: &str = "Missing database integration test";
const SQLX: &str = "sqlx";
const SQLX_ENTRYPOINTS: [u16; 4] = [72, 76, 79, 97];

fn test_packages(root: &Path) -> io::Result<TestPackages> {
    let mut packages = TestPackages::new();
    // Keep the root in scope even when its Cargo target or manifest is missing.
    packages.insert(PathBuf::new(), None);
    let manifest = root.join(MANIFEST);
    // Standalone SQL repositories can still have missing test obligations.
    if !manifest.is_file() {
        // Retain the synthetic root without invoking Cargo.
        return Ok(packages);
    }
    // A real root package replaces the synthetic entry.
    for package in workspace_packages(&manifest)? {
        // boring:reason[25] Cargo may resolve workspace members outside the checked repository.
        let Some(base) = package
            .manifest_path
            .parent()
            .and_then(|p| p.strip_prefix(root).ok())
        else {
            // External manifests cannot own repository paths.
            continue;
        };
        packages.insert(base.to_owned(), Some(package));
    }
    Ok(packages)
    // boring:reason[51] Each workspace member adds a distinct owner until metadata is exhausted.
}

fn finding(
    number: u16,
    path: &Path,
    // boring:reason[50] The diagnostic takes ownership of the formatted message without copying it.
    cause: String,
) -> OwnerModuleFinding {
    // Use the rule code expected by the CLI and lock matcher.
    let rule = match number {
        // Operations include SQL-only implementations.
        OPERATION => OPERATION_CODE,
        // A migration owns its direction-specific test.
        MIGRATION => MIGRATION_CODE,
        // The history suite is independent of the individual migrations.
        SUITE => SUITE_CODE,
        // Only mirror obligations are reported through this function.
        _ => unreachable!(),
    };
    OwnerModuleFinding {
        rule,
        path: path.to_owned(),
        line: FILE_START,
        cause,
    }
}

// Only uncertain Cargo discovery can be confirmed by a file-scoped exemption.
enum TestProblem {
    Required(&'static str),
    UnverifiedWiring,
}

fn check_pair(
    tree: &Worktree,
    // boring:reason[50] This optional shared reference is Copy and is forwarded to lazy graph discovery.
    package: Option<&CargoPackage>,
    modules: &mut Option<TestModules>,
    number: u16,
    test: &Path,
    pair: &Pair,
) -> io::Result<Option<TestProblem>> {
    // Resolve structural defects before consulting the Cargo graph.
    let message = if pair.owners.is_empty() {
        // A leftover test cannot attest to any implementation.
        ORPHAN
    // Reserve the history path even when the individual migration exists.
    } else if number == MIGRATION && test.ends_with(ALL_MIGRATIONS) {
        // Sharing the history target would collapse two independent obligations.
        RESERVED
    // Multiple distinct sources need distinct tests even if the mirror exists.
    } else if matches!(pair.owners.as_slice(), [_, _, ..]) {
        // Ambiguity takes precedence over absence so owners can be disambiguated first.
        AMBIGUOUS
    // The graph can only confirm a file that exists in this snapshot.
    } else if !pair.present {
        // An absent target cannot be restored by confirming feature flags.
        MISSING
    // Resolve the module graph once per crate, on the first complete pair.
    } else {
        // Subsequent pairs reuse the same Cargo targets and feature evidence.
        let graph = match modules {
            // A previous test already paid the discovery cost.
            Some(graph) => graph,
            // Propagate discovery failures rather than reporting missing tests.
            None => modules.insert(TestModules::collect(tree, package)?),
        };
        return Ok(graph.problem(test));
    };
    Ok(Some(TestProblem::Required(message)))
}

// Preserve exemption evidence separately from rendered messages and enabled rule numbers.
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
        // Keep mandatory failures outside the exemption index.
        let cause = match problem {
            // A structural defect must be fixed at the reported owner.
            TestProblem::Required(message) => {
                // Show the expected counterpart even for a missing test.
                format!("{message} {}. Cannot be exempted.", test.display())
            }
            // Only conditional wiring can be confirmed by the caller.
            TestProblem::UnverifiedWiring => {
                // Bind confirmation to the owner, never the shared target binary.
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
    migrations: bool,
    // boring:reason[50] Copy the optional borrow into each owner filter without copying any selected paths.
    selected: Option<&BTreeSet<PathBuf>>,
    rules: &[u16],
    review: &mut DatabaseTestReview,
) -> io::Result<()> {
    let package = packages[base].as_ref();
    let src_is_package = packages.contains_key(&base.join(SOURCE));
    let mut modules = None;
    // boring:reason[26] BTreeMap yields each obligation alongside its paired evidence.
    for (Obligation { number, test }, pair) in collect(tree, base, src_is_package, migrations) {
        // boring:reason[25] Do not inspect Cargo wiring for rules outside the requested subset.
        if !rules.is_empty() && !rules.contains(&number) {
            // Leave excluded rule numbers out of the enabled set too.
            continue;
        }
        let mut owners = pair
            .owners
            .iter()
            .chain(pair.owners.is_empty().then_some(&test))
            .filter(|owner| {
                // An orphan uses its own path as the only possible selector.
                selected.is_none_or(|paths| selected_pair(paths, base, number, owner, &test))
            })
            .peekable();
        // boring:reason[25] Counterpart discovery spans more files than a restricted report.
        if owners.peek().is_none() {
            // Avoid building a test graph for unrelated owners.
            continue;
        }
        review.enabled.insert(number);
        // boring:reason[25] A valid pair enables its rule without producing a diagnostic.
        let Some(problem) = check_pair(tree, package, &mut modules, number, &test, &pair)? else {
            // Valid wiring needs no confirmation.
            continue;
        };
        // Each selected owner of an ambiguous mirror needs its own diagnostic.
        for owner in owners {
            // Reuse the single graph verdict for every affected owner.
            review.report(number, owner, &test, &problem);
        }
        // boring:reason[51] The peeked owner must survive the graph check and be included in reporting.
    }
    Ok(())
    // boring:reason[51] The module cache is populated lazily and shared across all pairs in this crate.
}

// File selectors narrow the report, while counterpart and module discovery use the whole worktree.
pub fn check_database_tests(
    selected: &Worktree,
    restricted: bool,
    rules: &[u16],
) -> io::Result<DatabaseTestReview> {
    DatabaseTestReview::inspect(selected, restricted, rules, &[])
}

impl DatabaseTestReview {
    /// File selection narrows reports, while excluded directories cannot provide evidence.
    pub fn inspect(
        selected: &Worktree,
        restricted: bool,
        rules: &[u16],
        skip: &[PathBuf],
    ) -> io::Result<Self> {
        let mut review = Self::default();
        let root = &selected.root;
        let check_pairs = rules.is_empty() || rules.iter().any(|n| DATABASE_TEST_RULES.contains(n));
        let relevant = check_pairs
            && selected.sources.iter().any(|path| {
                // Compare whole path components so related directory names cannot trigger a probe.
                path.iter()
                    .any(|part| part == MIGRATIONS || part == DATABASES)
            });
        // A member can have a migrations directory before it contains any scanned source files.
        let inspect_suites = !restricted && (rules.is_empty() || rules.contains(&SUITE));
        let explicit_entrypoint = rules.iter().any(|number| SQLX_ENTRYPOINTS.contains(number));
        let inspect_sqlx = explicit_entrypoint || rules.is_empty() && !restricted;
        // A narrow unrelated selection needs no Cargo metadata.
        if !relevant && !inspect_suites && !inspect_sqlx {
            // Preserve an empty report for non-database checks.
            return Ok(review);
        }
        let excluded = |relative: &Path| skip.iter().any(|dir| relative.starts_with(dir));
        let has_migrations = |base: &Path| {
            // Apply exclusions before accessing even an empty migration directory.
            let relative = base.join(MIGRATIONS);
            !excluded(&relative)
                && root
                    .join(relative)
                    .symlink_metadata()
                    .is_ok_and(|meta| meta.is_dir())
        };
        // Cargo failures are actionable when the user explicitly requested a database probe.
        let packages = {
            // Delay propagating failure until we know whether Cargo evidence is required.
            let discovered = test_packages(root);
            // An optional workspace probe must not require Cargo in unrelated repositories.
            if discovered.is_err()
                && !explicit_entrypoint
                && !relevant
                && !has_migrations(Path::new(ROOT))
            {
                // No visible database evidence requires this optional probe.
                return Ok(review);
            }
            let mut visible = discovered?;
            visible.retain(|base, _| !excluded(base));
            visible
            // boring:reason[51] Prune once after discovery so the remaining checks share an immutable package map.
        };
        // SQLx checks share discovery with mirror checks but run independently.
        if inspect_sqlx {
            // Cargo resolves inherited declarations and reports the package name
            // separately from a dependency rename. --no-deps excludes transitives.
            review.sqlx_dependency = packages.values().flatten().any(|package| {
                // Match the resolved package name even when the manifest renames it.
                package
                    .dependencies
                    .iter()
                    .any(|dependency| dependency.name == SQLX)
            });
            review.sqlx_migrations =
                review.sqlx_dependency && packages.keys().any(|base| has_migrations(base));
        }
        // SQLx probes alone need no test graph.
        if !relevant && !inspect_suites {
            // Keep the dependency flags collected above.
            return Ok(review);
        }
        let complete = restricted
            .then(|| Worktree::discover_outside(root.clone(), None, skip))
            .transpose()?;
        let tree = complete.as_ref().unwrap_or(selected);
        let paths = restricted.then_some(&selected.sources);
        // Resolve package boundaries against the complete workspace, even for file selectors.
        for base in packages.keys() {
            // A package with no relevant sources may still need an empty-directory migration suite.
            let migrations = has_migrations(base);
            // boring:reason[25] Only a visible migration directory creates an obligation without sources.
            if !relevant && !migrations {
                // Skip unrelated workspace members.
                continue;
            }
            check_package(tree, base, &packages, migrations, paths, rules, &mut review)?;
        }
        Ok(review)
        // boring:reason[51] Dependency flags and all package findings accumulate into one report before return.
    }
}

#[cfg(test)]
mod tests_for_add_owner;

#[cfg(test)]
mod tests_for_collect;

#[cfg(test)]
mod tests_for_migration_test;

#[cfg(test)]
mod tests_for_operation_test;

#[cfg(test)]
mod tests_for_same_operation;

#[cfg(test)]
mod tests_for_selected_pair;

#[cfg(test)]
mod tests_for_test_rule;

#[cfg(test)]
mod tests_for_allows_exemption;

#[cfg(test)]
mod tests_for_check_database_tests;

#[cfg(test)]
mod tests_for_check_package;

#[cfg(test)]
mod tests_for_check_pair;

#[cfg(test)]
mod tests_for_finding;

#[cfg(test)]
mod tests_for_inspect;

#[cfg(test)]
mod tests_for_report;

#[cfg(test)]
mod tests_for_test_packages;
