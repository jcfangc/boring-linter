//! Compare explicit column assignments across independent database operations.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use boring_linter::{general::LineReasons, git_worktree::Worktree, rust::DatabaseTestReview};
use sqlparser::ast::{
    Assignment, Ident, Insert, Merge, MergeAction, MergeClause, MergeUpdateKind, ObjectName,
    ObjectNamePart, OnConflictAction, OnInsert, Statement, TableFactor, TableObject,
};
use sqlparser::tokenizer::Location;

use super::{Review, Site, update_evidence::written_columns};

pub(super) const SHARED_RULE: u16 = 91;
pub(super) const TEST_RULE: u16 = 92;

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Column<'a> {
    base: &'a Path,
    relation: String,
    field: String,
}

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

#[derive(Default)]
pub(super) struct SharedWrites<'a, 'cfg> {
    root: Option<&'cfg Path>,
    bases: BTreeMap<&'a Path, &'a Path>,
    columns: BTreeMap<Column<'a>, Writers<'a>>,
}

fn relation_key(name: &ObjectName) -> Option<String> {
    // Quote each component separately so "a.b" and a.b stay distinct. The lexer
    // has already folded the case of unquoted identifiers.
    let parts = name
        .0
        .iter()
        .map(|part| {
            // A dynamic relation cannot establish an overlap.
            let ObjectNamePart::Identifier(id) = part else {
                return None;
            };
            Some(Ident::with_quote('"', &id.value).to_string())
        })
        .collect::<Option<Vec<_>>>()?;
    Some(parts.join("."))
}

fn target(factor: &TableFactor) -> Option<&ObjectName> {
    // A table-valued expression is not evidence of a physical write target.
    let TableFactor::Table {
        name, args: None, ..
    } = factor
    else {
        return None;
    };
    Some(name)
}

fn operation_base<'a>(root: Option<&Path>, base: &'a Path) -> &'a Path {
    // Partial scans cannot inspect an unstaged or unselected manifest.
    let Some(root) = root else {
        return base;
    };
    // A workspace member may itself be named src.
    if base.file_name().is_some_and(|part| part == "src")
        && root
            .join(base)
            .join("Cargo.toml")
            .symlink_metadata()
            .is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
    {
        return base.parent().unwrap_or(base);
    }
    base
}

fn merge_set(clause: &MergeClause) -> Option<(Location, &[Assignment])> {
    // Keep only actions that explicitly replace values.
    let MergeAction::Update(update) = &clause.action else {
        return None;
    };
    // Wildcard expansion would require a catalog.
    let MergeUpdateKind::Set(assignments) = &update.kind else {
        return None;
    };
    Some((update.update_token.0.span.start, assignments))
}

impl<'a, 'cfg> SharedWrites<'a, 'cfg> {
    pub(super) fn new(root: Option<&'cfg Path>) -> Self {
        Self {
            root,
            ..Self::default()
        }
    }

    fn merge_assignments(&mut self, site: &Site<'a, '_>, merge: &Merge) {
        // Each update has its own keyword, even within the same MERGE.
        for (at, assignments) in merge.clauses.iter().filter_map(merge_set) {
            self.record(site, target(&merge.table), at, assignments);
        }
    }

    fn insert_assignments(&mut self, site: &Site<'a, '_>, insert: &Insert) {
        // Plain appends and DO NOTHING have no update assignments.
        if let TableObject::TableName(name) = &insert.table
            && let Some(OnInsert::OnConflict(conflict)) = &insert.on
            && let OnConflictAction::DoUpdate(update) = &conflict.action
        {
            self.record(
                site,
                Some(name),
                insert.insert_token.0.span.start,
                &update.assignments,
            );
        }
    }

    pub(super) fn observe(&mut self, site: &Site<'a, '_>, statement: &Statement) {
        // Only an explicit assignment can establish which columns may be overwritten.
        match statement {
            // Nested writes arrive separately through the shared SQL visitor.
            Statement::Update(update) => self.record(
                site,
                target(&update.table.relation),
                update.update_token.0.span.start,
                &update.assignments,
            ),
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
        name: Option<&ObjectName>,
        sql: Location,
        assignments: &[Assignment],
    ) {
        // Keep unknown identifiers and operations outside the declared layout out of the index.
        let (Some(directory), Some(relation)) =
            (site.path.ancestors().nth(4), name.and_then(relation_key))
        else {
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
            let column = Column {
                base,
                relation: relation.clone(),
                field,
            };
            self.columns
                .entry(column)
                .or_default()
                .entry(site.path.with_extension(""))
                .or_default()
                .push(write);
        }
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn finish_shared_writes(
        &mut self,
        full_root: Option<&Path>,
        paths: &[&Path],
    ) -> io::Result<bool> {
        let mut owners = BTreeMap::new();
        let index = std::mem::take(&mut self.shared_writes);
        // A single operation can update a column repeatedly without sharing it.
        for (column, writers) in index
            .columns
            .into_iter()
            .filter(|(_, writers)| writers.len() > 1)
        {
            self.review_column(&column, &writers, &mut owners);
        }
        // Only a full Cargo worktree can supply evidence of test discovery.
        let Some(root) = full_root.filter(|root| {
            self.enabled(TEST_RULE) && !owners.is_empty() && root.join("Cargo.toml").is_file()
        }) else {
            return Ok(false);
        };
        // No test discovery is needed when all owners supplied their own reason.
        if owners.values().all(|w| w.test_explained) {
            return Ok(true);
        }
        let tree = Worktree {
            root: root.to_owned(),
            sources: paths.iter().map(|path| path.to_path_buf()).collect(),
        };
        let sites: BTreeMap<_, _> = owners
            .into_values()
            .map(|w| (w.path.to_owned(), w))
            .collect();
        let problems =
            DatabaseTestReview::concurrency_problems(&tree, &sites.keys().cloned().collect())?;
        // An explained owner still claims its mirror, but needs no report itself.
        for (site, cause) in problems
            .into_iter()
            .map(|(path, cause)| (sites[&path], cause))
            .filter(|(site, _)| !site.test_explained)
        {
            self.report_write(site, TEST_RULE, cause);
        }
        Ok(true)
    }

    fn review_column(
        &mut self,
        column: &Column<'_>,
        writers: &Writers<'a>,
        owners: &mut BTreeMap<PathBuf, Write<'a>>,
    ) {
        // Show one concrete peer per operation without expanding every possible pair.
        for (operation, writes) in writers {
            let peer = writers
                .keys()
                .find(|other| *other != operation)
                .expect("at least two operations");
            self.review_sites(column, operation, writes, peer, owners);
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
        // Use the first shared site in source order as the stable test owner.
        let first = *writes
            .iter()
            .min_by_key(|w| (w.path, w.line))
            .expect("writes recorded at insertion");
        let owner = owners.entry(operation.to_owned()).or_insert(first);
        // The same operation may share several fields with different peers.
        if (first.path, first.line) < (owner.path, owner.line) {
            *owner = first;
        }
        // Test coverage does not depend on whether rule 91 is selected or explained.
        if !self.enabled(SHARED_RULE) {
            return;
        }
        // A second site needs its own reason even within the same operation.
        for &write in writes.iter().filter(|write| !write.explained) {
            self.report_write(
                write,
                SHARED_RULE,
                format!(
                    "Write to {}.{} at SQL line {}, column {} also occurs in operation {}.",
                    column.relation,
                    Ident::with_quote('"', &column.field),
                    write.sql.line,
                    write.sql.column,
                    peer.display()
                ),
            );
        }
    }

    fn report_write(&mut self, write: Write<'a>, number: u16, cause: String) {
        // Inline mapping and line reasons were resolved before the source was released.
        let site = Site {
            path: write.path,
            inline: None,
            reasons: &LineReasons::default(),
        };
        self.report(&site, write.line, number, cause);
    }
}
