//! Check the dedicated test for each operation known to share a write.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use super::{
    DatabaseTestReview, Pair, TestProblem, Worktree, check_pair, is_sql, operation_test,
    test_packages,
};

const CONCURRENCY: u16 = 92;

fn concurrency_test(relative: &Path) -> Option<PathBuf> {
    // A SQL companion and an inline SQLx call name the same operation.
    if !is_sql(relative) && relative.extension()? != "rs" {
        return None;
    }
    let mirror = operation_test(&relative.with_extension("rs"))?;
    Some(mirror.with_file_name(format!("concurrency_{}", mirror.file_name()?.to_str()?)))
}

fn record(
    problems: &mut BTreeMap<PathBuf, String>,
    test: &Path,
    pair: Pair,
    issue: Option<TestProblem>,
) {
    // A unique, active declaration satisfies the structural check.
    let Some(issue) = issue else {
        return;
    };
    // Rule 92 permits a local reason for any missing evidence.
    let message = match issue {
        // Retain the specific problem found by the common integration-test check.
        TestProblem::Required(message) => message,
        // Cargo feature and platform choices are outside this scan.
        TestProblem::UnverifiedWiring => "Cannot verify conditional test wiring for",
    };
    // Ambiguous test names need a diagnostic at every distinct operation.
    for owner in pair.owners {
        problems.insert(owner, format!("{message} {}.", test.display()));
    }
}

impl DatabaseTestReview {
    /// Return missing or unverified concurrency tests keyed by the original write source.
    pub fn concurrency_problems(
        tree: &Worktree,
        owners: &BTreeSet<PathBuf>,
    ) -> io::Result<BTreeMap<PathBuf, String>> {
        // An empty set of shared writes needs no Cargo probe.
        if owners.is_empty() {
            return Ok(BTreeMap::new());
        }
        let packages = test_packages(&tree.root)?;
        // A virtual workspace root and a SQL-only repository have no package of their own.
        let tests = owners.iter().filter_map(|owner| {
            let (base, package) = owner
                .ancestors()
                .find_map(|base| packages.get(base)?.as_ref().map(|package| (base, package)))?;
            let test = concurrency_test(owner.strip_prefix(base).ok()?)?;
            Some((owner, package, base.join(test)))
        });
        let mut claims = BTreeMap::new();
        // Both supported operation roots can name the same mirror within a package.
        for (owner, package, test) in tests {
            let (_, pair) = claims.entry(test).or_insert((package, Pair::default()));
            pair.owners.push(owner.clone());
        }
        let mut modules = BTreeMap::new();
        let mut problems = BTreeMap::new();
        // Each package has independent test targets, even when its operations have the same names.
        for (test, (package, mut pair)) in claims {
            pair.present = tree.sources.contains(&test);
            let graph = modules.entry(&package.manifest_path).or_default();
            let issue = check_pair(tree, Some(package), graph, CONCURRENCY, &test, &pair)?;
            record(&mut problems, &test, pair, issue);
        }
        Ok(problems)
    }
}
