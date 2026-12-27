//! Check SQLx's deterministic query cache without connecting to a database.
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};

use boring_linter::{
    general::LineReasons,
    git_worktree::tracked_selection,
    rust::{SqlxFileReference, SqlxSources},
};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::{Review, Site, operation_path::resolve_reference};

pub(super) use boring_linter::consts::SQLX_OFFLINE_RULE as RULE;
const DIRECTORY: &str = ".sqlx";
const NO_SOURCE: &str = "SQLx query source was selected but never read";

// SQLx stores both the exact query text and its digest alongside the description.
#[derive(Deserialize)]
struct QueryData {
    query: String,
    hash: String,
    db_name: String,
    describe: serde_json::Value,
}

// A resolved macro retains its host location even after releasing the Rust input.
struct Reference<'a> {
    host: &'a Path,
    line: usize,
    file: &'a Path,
}

// Share only the current selection's digests and validation results.
pub(super) struct OfflineCache<'a, 'cfg> {
    root: &'cfg Path,
    tracked: Option<BTreeSet<PathBuf>>,
    results: HashMap<String, Option<String>>,
    hashes: HashMap<&'a Path, String>,
    references: Vec<Reference<'a>>,
}

impl<'a, 'cfg> OfflineCache<'a, 'cfg> {
    pub(super) fn new(root: &'cfg Path) -> Self {
        Self {
            root,
            tracked: None,
            // boring:reason[24] Check a metadata file only once per distinct query digest in this scan.
            results: HashMap::new(),
            // boring:reason[24] Keep one digest per SQL file so later references see the same bytes as the parser.
            hashes: HashMap::new(),
            // boring:reason[24] Retain one review site per file macro until all SQL inputs have been read.
            references: Vec::new(),
        }
    }

    pub(super) fn record(&mut self, path: &'a Path, sql: &str) {
        self.hashes.insert(path, digest(sql));
    }

    fn problem(&mut self, hash: &str) -> io::Result<Option<String>> {
        // One query may be used at many macro locations.
        if let Some(problem) = self.results.get(hash) {
            // Each failing location needs its own diagnostic.
            return Ok(problem.clone());
        }
        let directory = Path::new(DIRECTORY);
        // Query Git only when a checked macro actually needs metadata.
        let tracked = match &self.tracked {
            // Reuse the repository-root inventory for subsequent queries.
            Some(files) => files,
            // Restrict Git before probing paths so test projects are never traversed.
            None => self
                .tracked
                .insert(tracked_selection(self.root, &[directory], &[])?),
        };
        let path = directory.join(format!("query-{hash}.json"));
        // Untracked metadata cannot establish a reproducible offline build.
        let problem = if !tracked.contains(&path) {
            // Report missing and untracked files consistently.
            Some(format!(
                "Missing tracked SQLx query metadata {}.",
                path.display()
            ))
        } else {
            // A matching filename alone cannot prove the cached query is current.
            let contents = std::fs::read(self.root.join(&path))?;
            let valid = serde_json::from_slice::<QueryData>(&contents).is_ok_and(|data| {
                // Validate the stored bytes independently of the JSON hash field.
                data.hash == hash
                    && digest(&data.query) == hash
                    && !data.db_name.is_empty()
                    && data.describe.is_object()
            });
            (!valid).then(|| {
                // Retain the exact cache filename for remediation.
                format!(
                    "SQLx query metadata {} does not match the query or expected JSON fields.",
                    path.display()
                )
            })
        };
        self.results.insert(hash.to_owned(), problem.clone());
        Ok(problem)
    }
}

// SQLx hashes the unmodified query bytes, including whitespace and line endings.
fn digest(sql: &str) -> String {
    format!("{:x}", Sha256::digest(sql.as_bytes()))
}

impl<'a> Review<'a, '_> {
    pub(super) fn sqlx_offline(
        &mut self,
        site: &Site<'a, '_>,
        sqlx: &SqlxSources,
        cache: &mut OfflineCache<'a, '_>,
        files: &HashSet<&'a Path>,
    ) -> io::Result<bool> {
        // Runtime SQLx calls are not checked against compile-time metadata.
        for &index in &sqlx.macro_literals {
            // The extractor supplies indices into the same immutable literal list.
            let literal = &sqlx.literals[index];
            // boring:reason[25] Each distinct inline query can have different metadata.
            if let Some(problem) = cache.problem(&digest(&literal.1))? {
                // Preserve independent host-line reasons for identical queries.
                self.report(site, literal.0, RULE, problem);
            }
        }
        let mut applicable = !sqlx.macro_literals.is_empty();
        // File macros use the package root, unlike runtime include_str! calls.
        for entry in &sqlx.external {
            // boring:reason[25] Only crate-relative references correspond to SQLx file macros.
            let SqlxFileReference::CrateRelative(file) = &entry.1 else {
                // Runtime loading creates no offline obligation.
                continue;
            };
            applicable = true;
            let line = entry.0;
            let candidate = resolve_reference(cache.root, site.path, &entry.1);
            // boring:reason[25] Never consult files outside the selected source inventory.
            let Some(target) = candidate.as_deref().and_then(|path| files.get(path)) else {
                // An unresolved macro has no query bytes to hash.
                self.report(
                    site,
                    line,
                    RULE,
                    format!("Cannot verify SQLx query metadata for unresolved SQL file {file:?}."),
                );
                continue;
            };
            // boring:reason[25] Resolve host explanations before releasing this source's comments.
            if !site.reasons.contains(line, RULE) {
                // Defer validation until even later SQL files have supplied their digests.
                cache.references.push(Reference {
                    host: site.path,
                    line,
                    file: target,
                });
            }
        }
        Ok(applicable)
        // boring:reason[51] Any file macro can establish applicability, including an unresolved final reference.
    }

    // boring:reason[50] Consume the per-snapshot cache so its pending references cannot run twice.
    pub(super) fn finish_offline(&mut self, mut cache: OfflineCache<'a, '_>) -> io::Result<()> {
        let hashes = std::mem::take(&mut cache.hashes);
        let reasons = LineReasons::default();
        // Each reference belongs to an already selected and scanned SQL file.
        for reference in std::mem::take(&mut cache.references) {
            // Missing reader evidence is an internal scan failure, never a successful check.
            let hash = hashes
                .get(reference.file)
                .ok_or_else(|| io::Error::other(NO_SOURCE))?;
            // boring:reason[25] Multiple host sites may share a cached failure or success.
            if let Some(problem) = cache.problem(hash)? {
                // Local reasons were already applied when queuing the host location.
                let site = Site {
                    path: reference.host,
                    inline: None,
                    reasons: &reasons,
                };
                self.report(&site, reference.line, RULE, problem);
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests_for_digest;
#[cfg(test)]
mod tests_for_finish_offline;
#[cfg(test)]
mod tests_for_new;
#[cfg(test)]
mod tests_for_problem;
#[cfg(test)]
mod tests_for_record;
#[cfg(test)]
mod tests_for_sqlx_offline;
