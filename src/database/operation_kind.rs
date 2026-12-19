//! Classify explicitly visible SQL for the database operation directory.

use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use sqlparser::ast::{CopySource, Expr, Select, Statement, Value, Visit, Visitor};

use super::{Review, Site};

pub(super) const RULE: u16 = 70;

#[derive(Clone, Copy, PartialEq, Eq)]
enum OperationKind {
    Query,
    Mutation,
    Other,
}

// The suffix is structural, independent of the crate's location in a workspace.
// Integration test mirrors are not production operation implementations.
fn operation_kind(path: &Path) -> Option<OperationKind> {
    if path.file_stem()? == "mod" {
        return None;
    }
    let relations = path.parent()?;
    let kind = relations.parent()?;
    let databases = kind.parent()?;
    if databases.file_name()? != "databases"
        || databases
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|name| name == "tests")
    {
        return None;
    }
    match kind.file_name()?.to_str()? {
        "query" => Some(OperationKind::Query),
        "mutation" => Some(OperationKind::Mutation),
        _ => Some(OperationKind::Other),
    }
}

pub(super) fn is_operation(path: &Path) -> bool {
    operation_kind(path).is_some()
}

enum Effect {
    Read,
    Write(&'static str),
    Neutral,
    Unknown,
}

fn direct_write(statement: &Statement) -> Option<&'static str> {
    match statement {
        Statement::Insert(_) => Some("INSERT"),
        Statement::Update(_) => Some("UPDATE"),
        Statement::Delete(_) => Some("DELETE"),
        Statement::Merge(_) => Some("MERGE"),
        Statement::Truncate(_) => Some("TRUNCATE"),
        Statement::Copy { to: false, .. } => Some("COPY FROM"),
        Statement::CreateTable(_) => Some("CREATE TABLE"),
        Statement::CreateForeignTable(_) => Some("CREATE FOREIGN TABLE"),
        Statement::AlterTable(_) => Some("ALTER TABLE"),
        Statement::Drop { .. } => Some("DROP"),
        Statement::CreateView(_) => Some("CREATE VIEW"),
        Statement::AlterView(_) => Some("ALTER VIEW"),
        Statement::CreateIndex(_) => Some("CREATE INDEX"),
        Statement::AlterIndex { .. } => Some("ALTER INDEX"),
        Statement::RefreshMaterializedView(_) => Some("REFRESH MATERIALIZED VIEW"),
        _ => None,
    }
}

// Data-modifying CTEs are represented as Statements nested in a Query.
// SELECT INTO is a write even though the root is a query.
struct QueryWrites;

impl Visitor for QueryWrites {
    type Break = &'static str;

    fn pre_visit_statement(&mut self, statement: &Statement) -> ControlFlow<Self::Break> {
        match direct_write(statement) {
            Some(kind) => ControlFlow::Break(kind),
            None => ControlFlow::Continue(()),
        }
    }

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<Self::Break> {
        if select.into.is_some() {
            ControlFlow::Break("SELECT INTO")
        } else {
            ControlFlow::Continue(())
        }
    }
}

fn effect(statement: &Statement) -> Effect {
    if let Some(kind) = direct_write(statement) {
        return Effect::Write(kind);
    }
    match statement {
        Statement::Query(query)
        | Statement::Copy {
            to: true,
            source: CopySource::Query(query),
            ..
        } => match query.visit(&mut QueryWrites) {
            ControlFlow::Break(kind) => Effect::Write(kind),
            ControlFlow::Continue(()) => Effect::Read,
        },
        Statement::Copy { to: true, .. } => Effect::Read,
        Statement::Explain {
            analyze,
            options,
            statement,
            ..
        } => match executes_explain(*analyze, options.as_deref().unwrap_or(&[])) {
            Some(true) => effect(statement),
            Some(false) => Effect::Neutral,
            None => Effect::Unknown,
        },
        Statement::StartTransaction { .. }
        | Statement::Commit { .. }
        | Statement::Rollback { .. }
        | Statement::Savepoint { .. }
        | Statement::ReleaseSavepoint { .. }
        | Statement::Set(_) => Effect::Neutral,
        _ => Effect::Unknown,
    }
}

// An ordinary EXPLAIN does not execute its child statement. The parser keeps
// PostgreSQL's parenthesized utility options separate from the ANALYZE flag.
fn executes_explain(analyze: bool, options: &[sqlparser::ast::UtilityOption]) -> Option<bool> {
    let mut options = options
        .iter()
        .filter(|option| option.name.value.eq_ignore_ascii_case("analyze"));
    let Some(option) = options.next() else {
        return Some(analyze);
    };
    if options.next().is_some() {
        return None;
    }
    match option.arg.as_ref() {
        None => Some(true),
        Some(Expr::Value(value)) => match &value.value {
            Value::Boolean(enabled) => Some(*enabled),
            Value::Number(number, _) => boolean_option(number),
            Value::SingleQuotedString(value) => boolean_option(value),
            _ => None,
        },
        Some(Expr::Identifier(ident)) => boolean_option(&ident.value),
        _ => None,
    }
}

// PostgreSQL's boolean input also accepts unambiguous prefixes and ignores
// surrounding whitespace. In particular, a lone "o" is ambiguous.
fn boolean_option(value: &str) -> Option<bool> {
    let value = value.trim().to_ascii_lowercase();
    if value.is_empty() {
        return None;
    }
    let enabled = ["true", "on", "yes", "1"]
        .iter()
        .any(|word| word.starts_with(&value));
    let disabled = ["false", "off", "no", "0"]
        .iter()
        .any(|word| word.starts_with(&value));
    match (enabled, disabled) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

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
