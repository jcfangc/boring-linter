//! Check SQLx's deterministic query cache without connecting to a database.
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};

use boring_linter::{
    general::LineReasons,
    git_worktree::tracked_regular_files,
    rust::{self, SqlxFileReference, SqlxSources},
};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::{Review, Site, operation_path::resolve_reference};

pub(super) const RULE: u16 = 75;

#[derive(Deserialize)]
struct QueryData {
    query: String,
    hash: String,
    db_name: String,
    describe: serde_json::Value,
}

pub(super) struct OfflineCache<'a> {
    root: &'a Path,
    tracked: Option<BTreeSet<PathBuf>>,
    results: HashMap<String, Option<String>>,
}

impl<'a> OfflineCache<'a> {
    pub(super) fn new(root: &'a Path) -> Self {
        Self {
            root,
            tracked: None,
            results: HashMap::new(),
        }
    }

    fn problem(&mut self, sql: &str) -> io::Result<Option<String>> {
        // SQLx hashes the exact query bytes, including whitespace.
        let hash = format!("{:x}", Sha256::digest(sql.as_bytes()));
        if let Some(problem) = self.results.get(&hash) {
            return Ok(problem.clone());
        }
        if self.tracked.is_none() {
            self.tracked = Some(tracked_regular_files(self.root)?);
        }
        let path = Path::new(".sqlx").join(format!("query-{hash}.json"));
        let problem = if !self.tracked.as_ref().unwrap().contains(&path) {
            Some(format!(
                "Missing tracked SQLx query metadata {}.",
                path.display()
            ))
        } else {
            let contents = std::fs::read(self.root.join(&path))?;
            match serde_json::from_slice::<QueryData>(&contents) {
                Ok(data)
                    if data.query == sql
                        && data.hash == hash
                        && !data.db_name.is_empty()
                        && data.describe.is_object() =>
                {
                    None
                }
                _ => Some(format!(
                    "SQLx query metadata {} does not match the query or expected JSON fields.",
                    path.display()
                )),
            }
        };
        self.results.insert(hash, problem.clone());
        Ok(problem)
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn sqlx_offline(
        &mut self,
        path: &'a Path,
        source: &str,
        sqlx: &SqlxSources,
        cache: &mut OfflineCache<'_>,
        files: &HashSet<&Path>,
    ) -> io::Result<bool> {
        if sqlx.macro_literals.is_empty()
            && !sqlx
                .external
                .iter()
                .any(|(_, reference)| matches!(reference, SqlxFileReference::CrateRelative(_)))
        {
            return Ok(false);
        }
        let reasons = LineReasons::new(source, rust::line_comments(source).map(|(line, _)| line));
        let site = Site {
            path,
            inline: None,
            reasons: &reasons,
        };
        let mut applicable = false;
        for &index in &sqlx.macro_literals {
            applicable = true;
            let (line, sql) = &sqlx.literals[index];
            if let Some(problem) = cache.problem(sql)? {
                self.report(&site, *line, RULE, problem);
            }
        }
        for (line, reference) in &sqlx.external {
            let SqlxFileReference::CrateRelative(file) = reference else {
                continue;
            };
            applicable = true;
            let candidate = resolve_reference(cache.root, path, reference);
            let Some(candidate) = candidate.filter(|path| files.contains(path.as_path())) else {
                self.report(
                    &site,
                    *line,
                    RULE,
                    format!("Cannot verify SQLx query metadata for unresolved SQL file {file:?}."),
                );
                continue;
            };
            let sql = std::fs::read_to_string(cache.root.join(candidate))?;
            if let Some(problem) = cache.problem(&sql)? {
                self.report(&site, *line, RULE, problem);
            }
        }
        Ok(applicable)
    }
}
