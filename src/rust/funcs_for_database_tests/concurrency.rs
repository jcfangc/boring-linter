//! Check the dedicated test for each operation known to share a write.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use super::{
    CargoPackage, DatabaseTestReview, Pair, TestProblem, Worktree, check_pair, operation_test,
    test_packages,
};

const CONCURRENCY: u16 = 92;
const CONDITIONAL: &str = "Cannot verify conditional test wiring for";

// The closest package supplies the relative root for both operation and test paths.
struct Placement<'a> {
    base: &'a Path,
    package: &'a CargoPackage,
}

// Keep the Cargo package attached to its test even when another package has the same relative path.
struct Claim<'a> {
    package: &'a CargoPackage,
    pair: Pair,
}

fn concurrency_test(relative: &Path) -> Option<PathBuf> {
    let mirror = operation_test(relative)?;
    Some(mirror.with_file_name(format!("concurrency_{}", mirror.file_name()?.to_str()?)))
}

fn record(
    problems: &mut BTreeMap<PathBuf, String>,
    test: &Path,
    // boring:reason[50] Transfer the stored owner paths into the result map without cloning them.
    pair: Pair,
    // boring:reason[50] The optional shared reference is Copy and leaves the verdict with the caller.
    issue: Option<&TestProblem>,
) {
    // A unique, active declaration satisfies the structural check.
    let Some(issue) = issue else {
        // Leave successful owners absent from the failure map.
        return;
    };
    // Rule 92 permits a local reason for any missing evidence.
    let message = match issue {
        // Retain the specific problem found by the common integration-test check.
        TestProblem::Required(message) => *message,
        // Cargo feature and platform choices are outside this scan.
        TestProblem::UnverifiedWiring => CONDITIONAL,
    };
    // Ambiguous test names need a diagnostic at every distinct operation.
    for owner in pair.owners {
        // Name the shared mirror so each claimant can resolve the collision.
        problems.insert(owner, format!("{message} {}.", test.display()));
    }
}

impl DatabaseTestReview {
    /// Return missing or unverified concurrency tests keyed by the original write source.
    pub fn concurrency_problems(
        tree: &Worktree,
        owners: &BTreeSet<PathBuf>,
    ) -> io::Result<BTreeMap<PathBuf, String>> {
        // boring:reason[24] The caller needs random access by source path to attach each failure to its write.
        let mut problems = BTreeMap::new();
        // An empty set of shared writes needs no Cargo probe.
        if owners.is_empty() {
            // A malformed manifest cannot affect a check without writers.
            return Ok(problems);
        }
        let packages = test_packages(&tree.root)?;
        let claims = {
            // boring:reason[24] Detect collisions across both operation roots before accepting a mirror, at most one entry per owner.
            let mut claims = BTreeMap::new();
            // Attribute a write to its closest real Cargo package.
            for owner in owners {
                // boring:reason[25] Virtual workspaces and SQL-only roots cannot provide a Cargo target.
                let Some(Placement { base, package }) = owner.ancestors().find_map(|base| {
                    // Keep the matching ancestor with its package to avoid reinterpreting manifest paths.
                    Some(Placement {
                        base,
                        package: packages.get(base)?.as_ref()?,
                    })
                }) else {
                    // Only operations owned by a package have a concurrency test obligation.
                    continue;
                };
                // boring:reason[25] Skip files outside the supported operation layout.
                let Some(test) = owner.strip_prefix(base).ok().and_then(concurrency_test) else {
                    // The owner uses a path outside the supported operation layout.
                    continue;
                };
                let claim = claims.entry(base.join(test)).or_insert_with(|| Claim {
                    package,
                    pair: Pair::default(),
                });
                let pair = &mut claim.pair;
                pair.owners.push(owner.clone());
            }
            claims
            // boring:reason[51] Only the last owner can complete the collision set for an earlier mirror.
        };
        // boring:reason[24] Cache one module graph per manifest for all its claimed mirrors.
        let mut modules = BTreeMap::new();
        // boring:reason[26] The ordered map yields each mirror path with its accumulated claim.
        for (test, Claim { package, mut pair }) in claims {
            // Each package has independent targets even when operations have identical names.
            pair.present = tree.sources.contains(&test);
            let graph = modules.entry(&package.manifest_path).or_default();
            let issue = check_pair(tree, Some(package), graph, CONCURRENCY, &test, &pair)?;
            record(&mut problems, &test, pair, issue.as_ref());
            // boring:reason[51] Presence is known after grouping and the completed pair is consumed by reporting.
        }
        Ok(problems)
        // boring:reason[51] A later claim can populate a new graph and add failures through the last iteration.
    }
}

#[cfg(test)]
mod tests_for_concurrency_problems;
#[cfg(test)]
mod tests_for_concurrency_test;
#[cfg(test)]
mod tests_for_record;
