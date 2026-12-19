//! Classify explicitly visible SQL for the database operation directory.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use sqlparser::ast::Statement;

use super::{
    Review, Site,
    operation_path::{OperationKind, operation_kind},
    sql_effect::{Effect, effect},
};

pub(super) const RULE: u16 = 70;

struct ReadSite<'a> {
    path: &'a Path,
    line: usize,
    explained: bool,
}

#[derive(Default)]
struct Mutation<'a> {
    first_read: Option<ReadSite<'a>>,
    has_write: bool,
    unknown: bool,
}

pub(super) struct OperationKinds<'a> {
    full_scope: bool,
    mutations: BTreeMap<PathBuf, Mutation<'a>>,
}

impl OperationKinds<'_> {
    pub(super) fn new(full_scope: bool) -> Self {
        Self {
            full_scope,
            mutations: BTreeMap::new(),
        }
    }
}

impl<'a> OperationKinds<'a> {
    fn mutation(&mut self, path: &Path) -> Option<&mut Mutation<'a>> {
        // A staged or selected subset may omit a same-stem file containing a write.
        if !self.full_scope || operation_kind(path) != Some(OperationKind::Mutation) {
            return None;
        }
        Some(self.mutations.entry(path.with_extension("")).or_default())
    }

    pub(super) fn unknown(&mut self, path: &Path) {
        if let Some(mutation) = self.mutation(path) {
            mutation.unknown = true;
        }
    }

    fn observe(&mut self, site: &Site<'a, '_>, line: usize, effect: Effect) {
        let Some(mutation) = self.mutation(site.path) else {
            return;
        };
        match effect {
            Effect::Read => {
                let line = site.inline.unwrap_or(line);
                mutation.first_read.get_or_insert(ReadSite {
                    path: site.path,
                    line,
                    explained: site.reasons.contains(line, RULE),
                });
            }
            Effect::Write(_) => mutation.has_write = true,
            Effect::Unknown => mutation.unknown = true,
            Effect::Neutral => {}
        }
    }

    fn missing_writes(self) -> impl Iterator<Item = ReadSite<'a>> {
        self.mutations
            .into_values()
            .filter(|mutation| !mutation.has_write && !mutation.unknown)
            .filter_map(|mutation| mutation.first_read)
            .filter(|read| !read.explained)
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn operation_statement(
        &mut self,
        site: &Site<'a, '_>,
        line: usize,
        statement: &Statement,
    ) {
        if !self.selected.is_empty() && !self.selected.contains(&RULE) {
            return;
        }
        let Some(kind) = operation_kind(site.path) else {
            return;
        };
        let effect = effect(statement);
        match (kind, effect) {
            (OperationKind::Query, Effect::Write(operation)) => self.report(
                site,
                line,
                RULE,
                format!("This query operation contains an explicit {operation} database write."),
            ),
            (OperationKind::Other, Effect::Read | Effect::Write(_)) => self.report(
                site,
                line,
                RULE,
                "This SQL operation is outside the query or mutation kind directory.".into(),
            ),
            (OperationKind::Mutation, effect) => self.operation_kinds.observe(site, line, effect),
            _ => {}
        }
    }

    pub(super) fn finish_operation_kinds(&mut self) {
        let operations = std::mem::replace(&mut self.operation_kinds, OperationKinds::new(false));
        let reasons = boring_linter::general::LineReasons::default();
        for read in operations.missing_writes() {
            let site = Site {
                path: read.path,
                inline: None,
                reasons: &reasons,
            };
            self.report(&site, read.line, RULE, "This mutation operation has visible read SQL but no explicit write in its parsed SQL.".into());
        }
    }
}
