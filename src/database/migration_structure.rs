//! Keep explicit changes to database schema objects in migration files.

use std::ops::ControlFlow;
use std::path::Path;

use boring_linter::git_worktree::is_sql;
use sqlparser::ast::{ObjectType, Select, Statement, Visit, Visitor};

use super::{Review, Site, sql_effect::executes_explain};

pub(super) const RULE: u16 = 77;

fn is_migration(path: &Path) -> bool {
    let Some(directory) = path.parent() else {
        return false;
    };
    if !is_sql(path)
        || directory
            .file_name()
            .is_none_or(|name| name != "migrations")
    {
        return false;
    }
    // A test mirror and an operation whose relation is named migrations do
    // not own versioned migrations, even when their directory names match.
    let container = directory.parent();
    container
        .and_then(Path::file_name)
        .is_none_or(|name| name != "tests")
        && container
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .is_none_or(|name| name != "databases")
}

fn schema_change(statement: &Statement) -> Option<&'static str> {
    let kind = match statement {
        Statement::CreateTable(_) => "CREATE TABLE",
        Statement::CreateForeignTable(_) => "CREATE FOREIGN TABLE",
        Statement::AlterTable(_) => "ALTER TABLE",
        Statement::RenameTable(_) => "RENAME TABLE",
        Statement::CreateView(_) => "CREATE VIEW",
        Statement::AlterView(_) => "ALTER VIEW",
        Statement::CreateIndex(_) => "CREATE INDEX",
        Statement::AlterIndex { .. } => "ALTER INDEX",
        Statement::CreateSchema { .. } => "CREATE SCHEMA",
        Statement::AlterSchema(_) => "ALTER SCHEMA",
        Statement::CreateSequence { .. } => "CREATE SEQUENCE",
        Statement::CreateType { .. } => "CREATE TYPE",
        Statement::AlterType(_) => "ALTER TYPE",
        Statement::CreateDomain(_) => "CREATE DOMAIN",
        Statement::DropDomain(_) => "DROP DOMAIN",
        Statement::CreateFunction(_) => "CREATE FUNCTION",
        Statement::AlterFunction(_) => "ALTER FUNCTION",
        Statement::DropFunction(_) => "DROP FUNCTION",
        Statement::CreateProcedure { .. } => "CREATE PROCEDURE",
        Statement::DropProcedure { .. } => "DROP PROCEDURE",
        Statement::CreateTrigger(_) => "CREATE TRIGGER",
        Statement::AlterTrigger(_) => "ALTER TRIGGER",
        Statement::DropTrigger(_) => "DROP TRIGGER",
        Statement::CreatePolicy(_) => "CREATE POLICY",
        Statement::AlterPolicy(_) => "ALTER POLICY",
        Statement::DropPolicy(_) => "DROP POLICY",
        Statement::CreateRule(_) => "CREATE RULE",
        Statement::DropRule(_) => "DROP RULE",
        Statement::CreateExtension(_) => "CREATE EXTENSION",
        Statement::DropExtension(_) => "DROP EXTENSION",
        Statement::CreateCollation(_) => "CREATE COLLATION",
        Statement::AlterCollation(_) => "ALTER COLLATION",
        Statement::CreateOperator(_)
        | Statement::CreateOperatorFamily(_)
        | Statement::CreateOperatorClass(_) => "CREATE OPERATOR",
        Statement::AlterOperator(_)
        | Statement::AlterOperatorFamily(_)
        | Statement::AlterOperatorClass(_) => "ALTER OPERATOR",
        Statement::DropOperator(_)
        | Statement::DropOperatorFamily(_)
        | Statement::DropOperatorClass(_) => "DROP OPERATOR",
        Statement::CreateTextSearch(_) => "CREATE TEXT SEARCH",
        Statement::AlterTextSearch(_) => "ALTER TEXT SEARCH",
        Statement::CreateAggregate(_) => "CREATE AGGREGATE",
        Statement::CreateServer(_) => "CREATE SERVER",
        Statement::CreateForeignDataWrapper(_) => "CREATE FOREIGN DATA WRAPPER",
        Statement::Drop {
            object_type:
                ObjectType::Collation
                | ObjectType::Table
                | ObjectType::ForeignTable
                | ObjectType::View
                | ObjectType::MaterializedView
                | ObjectType::Index
                | ObjectType::Schema
                | ObjectType::Sequence
                | ObjectType::Type,
            ..
        } => "DROP schema object",
        Statement::Query(query) => return query.visit(&mut SelectInto).break_value(),
        Statement::Explain {
            analyze,
            options,
            statement,
            ..
        } if executes_explain(*analyze, options.as_deref().unwrap_or(&[])) == Some(true) => {
            return schema_change(statement);
        }
        _ => return None,
    };
    Some(kind)
}

struct SelectInto;

impl Visitor for SelectInto {
    type Break = &'static str;

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<Self::Break> {
        if select.into.is_some() {
            ControlFlow::Break("SELECT INTO")
        } else {
            ControlFlow::Continue(())
        }
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn migration_structure(
        &mut self,
        site: &Site<'a, '_>,
        line: usize,
        statement: &Statement,
    ) {
        if is_migration(site.path) {
            return;
        }
        if let Some(kind) = schema_change(statement) {
            self.report(
                site,
                line,
                RULE,
                format!("{kind} changes a schema object outside a migration SQL file."),
            );
        }
    }
}
