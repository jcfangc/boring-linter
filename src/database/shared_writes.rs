//! Compare explicit column assignments across independent database operations.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use boring_linter::{general::LineReasons, git_worktree::Worktree, rust::DatabaseTestReview};
use sqlparser::ast::{
    Assignment, Ident, Insert, Merge, MergeAction, MergeClause, MergeUpdateKind, ObjectName,
    OnConflictAction, OnInsert, Statement, TableFactor, TableObject,
};
use sqlparser::tokenizer::Location;

use super::{
    Review, Site, actions::keyword, funcs_for_relation_key::relation_key,
    update_evidence::written_columns,
};

pub(super) use boring_linter::consts::SHARED_WRITES_SHARED_RULE as SHARED_RULE;
pub(super) use boring_linter::consts::SHARED_WRITES_TEST_RULE as TEST_RULE;

const SOURCE: &str = "src";
const MANIFEST: &str = "Cargo.toml";
const SINGLE: usize = 1;
const BASE_DEPTH: usize = 4;
const NO_EXTENSION: &str = "";
const QUOTE: char = '"';
const HAS_PEER: &str = "at least two operations";
const HAS_SITE: &str = "writes recorded at insertion";

// Keep columns from different workspace members separate.
#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Column<'a> {
    base: &'a Path,
    relation: String,
    field: String,
}

// Preserve the source location and each independent local decision.
#[derive(Clone, Copy)]
struct Write<'a> {
    path: &'a Path,
    line: usize,
    sql: Location,
    explained: bool,
    test_explained: bool,
}

// Keep every local review site but count the two halves of an operation only once.
type Writers<'a> = BTreeMap<PathBuf, Vec<Write<'a>>>;

// Cache layout resolution and group sites by physical column.
#[derive(Default)]
pub(super) struct SharedWrites<'a, 'cfg> {
    root: Option<&'cfg Path>,
    bases: BTreeMap<&'a Path, &'a Path>,
    columns: BTreeMap<Column<'a>, Writers<'a>>,
}

fn target(factor: &TableFactor) -> Option<&ObjectName> {
    // A table-valued expression is not evidence of a physical write target.
    let TableFactor::Table {
        name, args: None, ..
    } = factor
    else {
        // An unresolved target cannot prove sharing.
        return None;
    };
    Some(name)
}

// boring:reason[50] The optional root is a Copy view of the worktree.
fn operation_base<'a>(root: Option<&Path>, base: &'a Path) -> &'a Path {
    // Partial scans cannot inspect an unstaged or unselected manifest.
    let Some(root) = root else {
        // Keep distinct bases separate without manifest evidence.
        return base;
    };
    // A workspace member may itself be named src.
    if base.file_name().is_some_and(|part| part == SOURCE)
        && root
            .join(base)
            .join(MANIFEST)
            .symlink_metadata()
            .is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
    {
        // Merge the member source folder with its package root.
        return base.parent().unwrap_or(base);
    }
    base
}

// One concrete SET arm owns its location and borrowed assignment slice.
struct MergeSet<'a> {
    at: Location,
    assignments: &'a [Assignment],
}

fn merge_set(clause: &MergeClause) -> Option<MergeSet<'_>> {
    // Only updates replace existing values.
    let MergeAction::Update(update) = &clause.action else {
        // Discard inserts and deletes.
        return None;
    };
    // Wildcard expansion would require a catalog.
    let MergeUpdateKind::Set(assignments) = &update.kind else {
        // No explicit assignments are available.
        return None;
    };
    Some(MergeSet {
        at: keyword(&update.update_token),
        assignments,
    })
}

impl<'a, 'cfg> SharedWrites<'a, 'cfg> {
    // boring:reason[50] Store the Copy root view for lazy package resolution.
    pub(super) fn new(root: Option<&'cfg Path>) -> Self {
        Self {
            root,
            ..Self::default()
        }
    }

    fn merge_assignments(&mut self, site: &Site<'a, '_>, merge: &Merge) {
        // Each update has its own keyword, even within the same MERGE.
        for arm in merge.clauses.iter().filter_map(merge_set) {
            // Keep explanations local to the branch keyword.
            self.record(site, target(&merge.table), arm.at, arm.assignments);
        }
    }

    fn insert_assignments(&mut self, site: &Site<'a, '_>, insert: &Insert) {
        // Plain appends and DO NOTHING have no update assignments.
        if let TableObject::TableName(name) = &insert.table
            && let Some(OnInsert::OnConflict(conflict)) = &insert.on
            && let OnConflictAction::DoUpdate(update) = &conflict.action
        {
            // Attribute conflict assignments to their containing insert.
            self.record(
                site,
                Some(name),
                keyword(&insert.insert_token),
                &update.assignments,
            );
        }
    }

    pub(super) fn observe(&mut self, site: &Site<'a, '_>, statement: &Statement) {
        // Only an explicit assignment can establish which columns may be overwritten.
        match statement {
            // Nested writes arrive separately through the shared SQL visitor.
            Statement::Update(update) => {
                // Only the destination participates in shared-write detection.
                let table = &update.table;
                self.record(
                    site,
                    target(&table.relation),
                    keyword(&update.update_token),
                    &update.assignments,
                );
            }
            // An insert can also replace stored values on a unique conflict.
            Statement::Insert(insert) => self.insert_assignments(site, insert),
            // Each branch carries a distinct explanation site.
            Statement::Merge(merge) => self.merge_assignments(site, merge),
            // A row deletion or append has no SET column to compare.
            _ => {}
        }
    }

    fn record(
        &mut self,
        site: &Site<'a, '_>,
        // boring:reason[50] The optional borrowed name is Copy.
        name: Option<&ObjectName>,
        // boring:reason[50] Copy the location into each affected column site.
        sql: Location,
        assignments: &[Assignment],
    ) {
        // Keep unknown identifiers and operations outside the declared layout out of the index.
        let Some(directory) = site.path.ancestors().nth(BASE_DEPTH) else {
            // The operation has no enclosing database root.
            return;
        };
        // Resolve component boundaries before comparing table names.
        let Some(relation) = name.and_then(relation_key) else {
            // No static relation could be identified.
            return;
        };
        let base = *self
            .bases
            .entry(directory)
            .or_insert_with(|| operation_base(self.root, directory));
        let line = site.inline.unwrap_or(sql.line as usize);
        let write = Write {
            path: site.path,
            line,
            sql,
            explained: site.reasons.contains(line, SHARED_RULE),
            test_explained: site.reasons.contains(line, TEST_RULE),
        };
        // Preserve peer evidence even when this site has a local exception.
        for field in written_columns(assignments) {
            // Index each distinct assigned column independently.
            let column = Column {
                base,
                relation: relation.clone(),
                field,
            };
            self.columns
                .entry(column)
                .or_default()
                .entry(site.path.with_extension(NO_EXTENSION))
                .or_default()
                .push(write);
        }
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn finish_shared_writes(
        &mut self,
        // boring:reason[50] The optional Cargo root is a Copy view.
        full_root: Option<&Path>,
        paths: &[&Path],
    ) -> io::Result<bool> {
        // boring:reason[24] Retain the earliest site per operation across all shared columns for test discovery.
        let mut owners = BTreeMap::new();
        let index = std::mem::take(&mut self.shared_writes);
        // A single operation can update a column repeatedly without sharing it.
        for entry in index
            .columns
            .into_iter()
            .filter(|entry| entry.1.len() > SINGLE)
        {
            // Release this column's sites after reporting the overlap.
            self.review_column(&entry.0, &entry.1, &mut owners);
        }
        // Only a full Cargo worktree can supply evidence of test discovery.
        let Some(root) = full_root.filter(|root| {
            // Skip metadata entirely unless a test owner exists.
            !owners.is_empty() && root.join(MANIFEST).is_file()
        }) else {
            // No concurrency test obligations apply.
            return Ok(false);
        };
        // No test discovery is needed when all owners supplied their own reason.
        if owners.values().all(|w| w.test_explained) {
            // Keep the rule applicable even when locally explained.
            return Ok(true);
        }
        let tree = Worktree {
            root: root.to_owned(),
            // boring:reason[24] Test discovery requires the complete selected file inventory for mirror matching.
            sources: paths.iter().map(|path| path.to_path_buf()).collect(),
        };
        // boring:reason[24] Include each owner once so even explained operations claim their mirror.
        let paths = owners.values().map(|site| site.path.to_owned()).collect();
        // Each failed mirror maps back to the operation by removing its extension.
        for entry in DatabaseTestReview::concurrency_problems(&tree, &paths)? {
            // Recover the precise line that owns this test.
            let write = &owners[&entry.0.with_extension(NO_EXTENSION)];
            // boring:reason[25] Local explanations affect reporting only after global mirror claims are known.
            if !write.test_explained {
                // Report the missing test on the first shared assignment.
                self.report_write(write, TEST_RULE, entry.1);
            }
        }
        Ok(true)
        // boring:reason[51] The owner map accumulates across columns and is consumed by the final mirror review.
    }

    fn review_column(
        &mut self,
        column: &Column<'_>,
        writers: &Writers<'a>,
        owners: &mut BTreeMap<PathBuf, Write<'a>>,
    ) {
        // Show one concrete peer per operation without expanding every possible pair.
        for entry in writers {
            // BTreeMap order chooses a deterministic distinct peer.
            let operation = entry.0;
            let peer = writers
                .keys()
                .find(|other| *other != operation)
                .expect(HAS_PEER);
            self.review_sites(column, operation, entry.1, peer, owners);
        }
    }

    fn review_sites(
        &mut self,
        column: &Column<'_>,
        operation: &Path,
        writes: &[Write<'a>],
        peer: &Path,
        owners: &mut BTreeMap<PathBuf, Write<'a>>,
    ) {
        // Rule 91 alone requires no test index.
        if self.enabled(TEST_RULE) {
            // Choose source order independently of column and visitor order.
            let first = *writes
                .iter()
                .min_by(|a, b| a.path.cmp(b.path).then_with(|| a.line.cmp(&b.line)))
                .expect(HAS_SITE);
            let owner = owners.entry(operation.to_owned()).or_insert(first);
            // The same operation may share several fields with different peers.
            if first.path < owner.path || first.path == owner.path && first.line < owner.line {
                // Only the earliest shared assignment owns the test obligation.
                *owner = first;
            }
        }
        // Test coverage does not depend on whether rule 91 is selected or explained.
        if !self.enabled(SHARED_RULE) {
            // Test-only scans need no peer messages.
            return;
        }
        // A second site needs its own reason even within the same operation.
        for write in writes.iter().filter(|write| !write.explained) {
            // Preserve the SQL column even when the host line is in Rust.
            let sql = write.sql;
            self.report_write(
                write,
                SHARED_RULE,
                format!(
                    "Write to {}.{} at SQL line {}, column {} also occurs in operation {}.",
                    column.relation,
                    Ident::with_quote(QUOTE, &column.field),
                    sql.line,
                    sql.column,
                    peer.display()
                ),
            );
        }
    }

    // boring:reason[50] Transfer the formatted cause directly into the diagnostic.
    fn report_write(&mut self, write: &Write<'a>, number: u16, cause: String) {
        // Inline mapping and line reasons were resolved before the source was released.
        let site = Site {
            path: write.path,
            inline: None,
            reasons: &LineReasons::default(),
        };
        self.report(&site, write.line, number, cause);
    }
}
#[cfg(test)]
mod test_support_for_shared_writes;
#[cfg(test)]
mod tests_for_finish_shared_writes;
#[cfg(test)]
mod tests_for_insert_assignments;
#[cfg(test)]
mod tests_for_merge_assignments;
#[cfg(test)]
mod tests_for_merge_set;
#[cfg(test)]
mod tests_for_new;
#[cfg(test)]
mod tests_for_observe;
#[cfg(test)]
mod tests_for_operation_base;
#[cfg(test)]
mod tests_for_record;
#[cfg(test)]
mod tests_for_report_write;
#[cfg(test)]
mod tests_for_review_column;
#[cfg(test)]
mod tests_for_review_sites;
#[cfg(test)]
mod tests_for_target;
