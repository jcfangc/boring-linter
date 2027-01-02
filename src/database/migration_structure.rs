//! Keep explicit changes to database schema objects in migration files.

use std::ops::ControlFlow;
use std::path::Path;

use boring_linter::git_worktree::is_sql;
use sqlparser::ast::{ObjectType, Select, Statement, Visit, Visitor};

use super::{Review, Site, sql_effect::executes_explain};

pub(super) use boring_linter::consts::MIGRATION_STRUCTURE_RULE as RULE;

const DIRECTORY: &str = "migrations";
const TESTS: &str = "tests";
const DATABASES: &str = "databases";
const SELECT_INTO: &str = "SELECT INTO";
const CREATE_TABLE: &str = "CREATE TABLE";
const CREATE_FOREIGN_TABLE: &str = "CREATE FOREIGN TABLE";
const ALTER_TABLE: &str = "ALTER TABLE";
const RENAME_TABLE: &str = "RENAME TABLE";
const CREATE_VIEW: &str = "CREATE VIEW";
const ALTER_VIEW: &str = "ALTER VIEW";
const CREATE_INDEX: &str = "CREATE INDEX";
const ALTER_INDEX: &str = "ALTER INDEX";
const CREATE_SCHEMA: &str = "CREATE SCHEMA";
const ALTER_SCHEMA: &str = "ALTER SCHEMA";
const CREATE_SEQUENCE: &str = "CREATE SEQUENCE";
const CREATE_TYPE: &str = "CREATE TYPE";
const ALTER_TYPE: &str = "ALTER TYPE";
const CREATE_DOMAIN: &str = "CREATE DOMAIN";
const DROP_DOMAIN: &str = "DROP DOMAIN";
const CREATE_FUNCTION: &str = "CREATE FUNCTION";
const ALTER_FUNCTION: &str = "ALTER FUNCTION";
const DROP_FUNCTION: &str = "DROP FUNCTION";
const CREATE_PROCEDURE: &str = "CREATE PROCEDURE";
const DROP_PROCEDURE: &str = "DROP PROCEDURE";
const CREATE_TRIGGER: &str = "CREATE TRIGGER";
const ALTER_TRIGGER: &str = "ALTER TRIGGER";
const DROP_TRIGGER: &str = "DROP TRIGGER";
const CREATE_POLICY: &str = "CREATE POLICY";
const ALTER_POLICY: &str = "ALTER POLICY";
const DROP_POLICY: &str = "DROP POLICY";
const CREATE_RULE: &str = "CREATE RULE";
const DROP_RULE: &str = "DROP RULE";
const CREATE_EXTENSION: &str = "CREATE EXTENSION";
const DROP_EXTENSION: &str = "DROP EXTENSION";
const CREATE_COLLATION: &str = "CREATE COLLATION";
const ALTER_COLLATION: &str = "ALTER COLLATION";
const CREATE_OPERATOR: &str = "CREATE OPERATOR";
const ALTER_OPERATOR: &str = "ALTER OPERATOR";
const DROP_OPERATOR: &str = "DROP OPERATOR";
const CREATE_TEXT_SEARCH: &str = "CREATE TEXT SEARCH";
const ALTER_TEXT_SEARCH: &str = "ALTER TEXT SEARCH";
const CREATE_AGGREGATE: &str = "CREATE AGGREGATE";
const CREATE_SERVER: &str = "CREATE SERVER";
const CREATE_FOREIGN_DATA_WRAPPER: &str = "CREATE FOREIGN DATA WRAPPER";
const DROP_SCHEMA_OBJECT: &str = "DROP schema object";

fn is_migration(path: &Path) -> bool {
    // Only a direct parent can own the migration.
    let Some(directory) = path.parent() else {
        // A filesystem root cannot be a migration file.
        return false;
    };
    // Rust inline SQL remains application code even under migrations/.
    if !is_sql(path) || directory.file_name().is_none_or(|name| name != DIRECTORY) {
        // Subdirectories do not inherit migration status.
        return false;
    }
    // A test mirror and an operation whose relation is named migrations do
    // not own versioned migrations, even when their directory names match.
    let container = directory.parent();
    container
        .and_then(Path::file_name)
        .is_none_or(|name| name != TESTS)
        && container
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .is_none_or(|name| name != DATABASES)
}

fn schema_change(statement: &Statement) -> Option<&'static str> {
    // Classify syntax nodes rather than searching literals or routine bodies for DDL.
    let kind = match statement {
        // Table creation introduces a new row shape.
        Statement::CreateTable(_) => CREATE_TABLE,
        // Foreign tables still require a local catalog definition.
        Statement::CreateForeignTable(_) => CREATE_FOREIGN_TABLE,
        // Table alterations change existing column or constraint contracts.
        Statement::AlterTable(_) => ALTER_TABLE,
        // Renaming affects callers even without changing any rows.
        Statement::RenameTable(_) => RENAME_TABLE,
        // A view stores a query definition in the catalog.
        Statement::CreateView(_) => CREATE_VIEW,
        // Changing a view can break existing readers.
        Statement::AlterView(_) => ALTER_VIEW,
        // Index creation adds a persistent access path.
        Statement::CreateIndex(_) => CREATE_INDEX,
        // Index changes belong to the schema history.
        Statement::AlterIndex { .. } => ALTER_INDEX,
        // A new namespace changes object resolution.
        Statement::CreateSchema { .. } => CREATE_SCHEMA,
        // Namespace changes affect qualified names.
        Statement::AlterSchema(_) => ALTER_SCHEMA,
        // A sequence has an independent definition beyond its current value.
        Statement::CreateSequence { .. } => CREATE_SEQUENCE,
        // New types change which values the database can represent.
        Statement::CreateType { .. } => CREATE_TYPE,
        // Type alterations affect dependent columns.
        Statement::AlterType(_) => ALTER_TYPE,
        // A domain defines a reusable constraint contract.
        Statement::CreateDomain(_) => CREATE_DOMAIN,
        // Domain removal must be coordinated with dependent columns.
        Statement::DropDomain(_) => DROP_DOMAIN,
        // Stored functions introduce executable database definitions.
        Statement::CreateFunction(_) => CREATE_FUNCTION,
        // Changes to function properties affect callers.
        Statement::AlterFunction(_) => ALTER_FUNCTION,
        // Function removal can invalidate callers.
        Statement::DropFunction(_) => DROP_FUNCTION,
        // Procedures are persisted separately from ordinary queries.
        Statement::CreateProcedure { .. } => CREATE_PROCEDURE,
        // Removing a procedure changes the callable interface.
        Statement::DropProcedure { .. } => DROP_PROCEDURE,
        // A trigger adds behavior to future writes.
        Statement::CreateTrigger(_) => CREATE_TRIGGER,
        // Changes to trigger definitions alter future execution.
        Statement::AlterTrigger(_) => ALTER_TRIGGER,
        // Removing a trigger disables a persistent action.
        Statement::DropTrigger(_) => DROP_TRIGGER,
        // A policy defines row visibility or write permissions.
        Statement::CreatePolicy(_) => CREATE_POLICY,
        // Policy edits change the database access contract.
        Statement::AlterPolicy(_) => ALTER_POLICY,
        // Policy removal changes the set of enforced conditions.
        Statement::DropPolicy(_) => DROP_POLICY,
        // Rewrite rules persist beyond the statement that defines them.
        Statement::CreateRule(_) => CREATE_RULE,
        // Removing a rule changes future query rewriting.
        Statement::DropRule(_) => DROP_RULE,
        // Enabling an extension registers database objects.
        Statement::CreateExtension(_) => CREATE_EXTENSION,
        // Disabling an extension can remove dependent definitions.
        Statement::DropExtension(_) => DROP_EXTENSION,
        // Collations define comparison semantics.
        Statement::CreateCollation(_) => CREATE_COLLATION,
        // Changing a collation can affect existing indexes.
        Statement::AlterCollation(_) => ALTER_COLLATION,
        // Operators and their index support objects are catalog entries.
        Statement::CreateOperator(_)
        | Statement::CreateOperatorFamily(_)
        | Statement::CreateOperatorClass(_) => CREATE_OPERATOR,
        // Operator families and classes share the alteration policy.
        Statement::AlterOperator(_)
        | Statement::AlterOperatorFamily(_)
        | Statement::AlterOperatorClass(_) => ALTER_OPERATOR,
        // All three removal forms can invalidate query or index behavior.
        Statement::DropOperator(_)
        | Statement::DropOperatorFamily(_)
        | Statement::DropOperatorClass(_) => DROP_OPERATOR,
        // Text search definitions determine how input is indexed.
        Statement::CreateTextSearch(_) => CREATE_TEXT_SEARCH,
        // Search configuration changes must be reproducible.
        Statement::AlterTextSearch(_) => ALTER_TEXT_SEARCH,
        // A user-defined aggregate changes available query operations.
        Statement::CreateAggregate(_) => CREATE_AGGREGATE,
        // A foreign server is a persistent schema dependency.
        Statement::CreateServer(_) => CREATE_SERVER,
        // Foreign data wrappers define the bridge to a remote source.
        Statement::CreateForeignDataWrapper(_) => CREATE_FOREIGN_DATA_WRAPPER,
        // Generic DROP also covers roles and databases, which are outside this rule.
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
        } => DROP_SCHEMA_OBJECT,
        // SELECT INTO is represented inside a query, not as CREATE TABLE.
        Statement::Query(query) => return query.visit(&mut SelectInto).break_value(),
        // Ordinary plan inspection does not execute the child.
        Statement::Explain {
            analyze,
            options,
            statement,
            ..
        } => {
            // Require explicit execution before inspecting a planned change.
            if executes_explain(*analyze, options.as_deref().unwrap_or(&[])) != Some(true) {
                // Disabled or unresolved options cannot prove a schema change.
                return None;
            }
            // Only a proven executing plan inherits its child change.
            return schema_change(statement);
        }
        // Data writes and server administration have separate review policies.
        _ => return None,
    };
    Some(kind)
}

/// Stop at the first destination because reporting is per statement.
struct SelectInto;

impl Visitor for SelectInto {
    type Break = &'static str;

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<Self::Break> {
        // Ordinary projections do not define persistent objects.
        if select.into.is_some() {
            // INTO supplies a destination even without FROM.
            ControlFlow::Break(SELECT_INTO)
        } else {
            // Nested SELECT nodes may still have a destination.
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
        // Skip the AST walk for disabled checks and migration files.
        let relative = self
            .package_root
            .and_then(|owner| site.path.strip_prefix(owner).ok())
            .unwrap_or(site.path);
        // Interpret migration layout inside the owning package.
        if !self.enabled(RULE) || is_migration(relative) {
            // Neither case creates a runtime DDL obligation.
            return;
        }
        // Only explicit schema changes require an explanation.
        if let Some(kind) = schema_change(statement) {
            // Keep the statement location so a reason applies locally.
            self.report(
                site,
                line,
                RULE,
                format!("{kind} changes a schema object outside a migration SQL file."),
            );
        }
    }
}

#[cfg(test)]
mod tests_for_is_migration;

#[cfg(test)]
mod tests_for_schema_change;

#[cfg(test)]
mod tests_for_pre_visit_select;

#[cfg(test)]
mod tests_for_migration_structure;
