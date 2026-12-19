//! Extract real relation names from the parsed SQL syntax.

use std::collections::BTreeSet;
use std::ops::ControlFlow;

use sqlparser::ast::{
    CopySource, Expr, FromTable, Ident, ObjectName, ObjectNamePart, ObjectType, Query, Select,
    SetExpr, Statement, Table, TableFactor, TableObject, Visit, Visitor,
};

use super::super::{
    operation_path::OperationKind,
    sql_effect::{Effect, effect},
};

#[derive(Default)]
pub(super) struct Relations {
    pub(super) names: BTreeSet<String>,
    pub(super) unrepresentable: BTreeSet<String>,
    pub(super) incomplete: bool,
}

impl Relations {
    fn add(&mut self, name: &ObjectName) {
        let parts = name
            .0
            .iter()
            .map(|part| match part {
                ObjectNamePart::Identifier(id) if representable(&id.value) => {
                    Some(id.value.as_str())
                }
                _ => None,
            })
            .collect::<Option<Vec<_>>>();
        if let Some(parts) = parts.filter(|parts| !parts.is_empty()) {
            self.names.insert(parts.join("."));
        } else {
            self.unrepresentable.insert(name.to_string());
        }
    }

    fn add_factor(&mut self, factor: &TableFactor) {
        match factor {
            TableFactor::Table {
                name, args: None, ..
            } => self.add(name),
            _ => self.incomplete = true,
        }
    }
}

// The directory syntax uses "." for an explicit schema and "__" to separate
// relations. Do not silently conflate an identifier containing a separator.
fn representable(value: &str) -> bool {
    !value.is_empty() && !value.contains("__") && !value.contains(['.', '/', '\\', '\0'])
}

pub(super) fn collect(kind: OperationKind, statement: &Statement) -> Relations {
    let mut result = Relations::default();
    match (kind, effect(statement)) {
        (OperationKind::Query, Effect::Read) => collect_reads(statement, &mut result),
        (OperationKind::Mutation, Effect::Write(_)) => {
            let _ = statement.visit(&mut Writes(&mut result));
        }
        (_, Effect::Unknown) | (OperationKind::Query, Effect::Write(_)) => {
            result.incomplete = true;
        }
        _ => {}
    }
    result
}

fn collect_reads(statement: &Statement, result: &mut Relations) {
    match statement {
        Statement::Query(query)
        | Statement::Copy {
            source: CopySource::Query(query),
            to: true,
            ..
        } => {
            let _ = query.visit(&mut Reads {
                result,
                scopes: Vec::new(),
            });
        }
        Statement::Copy {
            source: CopySource::Table { table_name, .. },
            to: true,
            ..
        } => result.add(table_name),
        // effect already established that EXPLAIN executes its child.
        Statement::Explain { statement, .. } => collect_reads(statement, result),
        _ => result.incomplete = true,
    }
}

#[derive(Default)]
struct CteScope {
    visible: BTreeSet<String>,
    // Pointer identity is used only to identify which AST child has finished.
    // We never dereference a stored pointer.
    pending: Vec<(*const Query, String)>,
}

impl CteScope {
    fn new(query: &Query) -> Self {
        let mut scope = Self::default();
        let Some(with) = &query.with else {
            return scope;
        };
        for cte in &with.cte_tables {
            let name = cte.alias.name.value.clone();
            if with.recursive {
                scope.visible.insert(name);
            } else {
                scope
                    .pending
                    .push((std::ptr::from_ref(cte.query.as_ref()), name));
            }
        }
        scope
    }

    fn complete(&mut self, query: &Query) {
        let pointer = std::ptr::from_ref(query);
        if let Some(index) = self.pending.iter().position(|(child, _)| *child == pointer) {
            let (_, name) = self.pending.remove(index);
            self.visible.insert(name);
        }
    }
}

struct Reads<'a> {
    result: &'a mut Relations,
    scopes: Vec<CteScope>,
}

impl Reads<'_> {
    fn add(&mut self, name: &ObjectName) {
        // A qualified name cannot denote an unqualified CTE alias.
        if let [ObjectNamePart::Identifier(id)] = name.0.as_slice()
            && self
                .scopes
                .iter()
                .any(|scope| scope.visible.contains(&id.value))
        {
            return;
        }
        self.result.add(name);
    }

    fn table(&mut self, table: &Table) {
        let Some(name) = table.table_name.as_ref() else {
            self.result.incomplete = true;
            return;
        };
        let parts = table
            .schema_name
            .iter()
            .chain([name])
            .cloned()
            .map(ObjectNamePart::Identifier)
            .collect();
        self.add(&ObjectName(parts));
    }

    // TABLE is a SetExpr rather than a TableFactor. Visit only the local set
    // expression tree here, since nested queries get their own CTE scopes.
    fn table_commands(&mut self, body: &SetExpr) {
        match body {
            SetExpr::Table(table) => self.table(table),
            SetExpr::SetOperation { left, right, .. } => {
                self.table_commands(left);
                self.table_commands(right);
            }
            _ => {}
        }
    }
}

impl Visitor for Reads<'_> {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        self.scopes.push(CteScope::new(query));
        ControlFlow::Continue(())
    }

    fn post_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        self.table_commands(&query.body);
        self.scopes.pop();
        if let Some(parent) = self.scopes.last_mut() {
            parent.complete(query);
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_table_factor(&mut self, factor: &TableFactor) -> ControlFlow<()> {
        if let TableFactor::Table {
            name, args: None, ..
        } = factor
        {
            self.add(name);
        }
        ControlFlow::Continue(())
    }
}

struct Writes<'a>(&'a mut Relations);

impl Writes<'_> {
    fn delete_target(&mut self, delete: &sqlparser::ast::Delete) {
        let (FromTable::WithFromKeyword(from) | FromTable::WithoutKeyword(from)) = &delete.from;
        // PostgreSQL DELETE has exactly one explicit target. USING is a read.
        if let [table] = from.as_slice()
            && table.joins.is_empty()
            && delete.tables.is_empty()
        {
            self.0.add_factor(&table.relation);
        } else {
            self.0.incomplete = true;
        }
    }

    fn add_select_into_target(&mut self, target: &Expr) {
        let parts: &[Ident] = match target {
            Expr::Identifier(id) => std::slice::from_ref(id),
            Expr::CompoundIdentifier(ids) => ids,
            _ => {
                self.0.incomplete = true;
                return;
            }
        };
        self.0.add(&ObjectName(
            parts
                .iter()
                .cloned()
                .map(ObjectNamePart::Identifier)
                .collect(),
        ));
    }
}

impl Visitor for Writes<'_> {
    type Break = ();

    fn pre_visit_statement(&mut self, statement: &Statement) -> ControlFlow<()> {
        match statement {
            Statement::Insert(insert) => match &insert.table {
                TableObject::TableName(name) => self.0.add(name),
                _ => self.0.incomplete = true,
            },
            Statement::Update(update) if update.table.joins.is_empty() => {
                self.0.add_factor(&update.table.relation)
            }
            Statement::Delete(delete) => self.delete_target(delete),
            Statement::Merge(merge) => self.0.add_factor(&merge.table),
            Statement::Truncate(truncate) => truncate
                .table_names
                .iter()
                .for_each(|target| self.0.add(&target.name)),
            Statement::Copy {
                source: CopySource::Table { table_name, .. },
                to: false,
                ..
            } => self.0.add(table_name),
            Statement::CreateTable(table) => self.0.add(&table.name),
            Statement::CreateForeignTable(table) => self.0.add(&table.name),
            Statement::AlterTable(table) => self.0.add(&table.name),
            Statement::CreateView(view) => self.0.add(&view.name),
            Statement::AlterView(view) => self.0.add(&view.name),
            Statement::RefreshMaterializedView(view) => self.0.add(&view.name),
            Statement::Drop {
                object_type:
                    ObjectType::Table
                    | ObjectType::ForeignTable
                    | ObjectType::View
                    | ObjectType::MaterializedView,
                names,
                ..
            } => {
                names.iter().for_each(|name| self.0.add(name));
            }
            // Traversal reaches writes inside the query body or executed plan.
            Statement::Query(_) | Statement::Explain { .. } | Statement::Copy { to: true, .. } => {}
            // Index-only or unsupported statements lack explicit table targets.
            _ => self.0.incomplete = true,
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<()> {
        if let Some(into) = &select.into {
            for target in &into.targets {
                self.add_select_into_target(target);
            }
        }
        ControlFlow::Continue(())
    }
}
