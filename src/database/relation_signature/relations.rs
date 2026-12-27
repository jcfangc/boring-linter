//! Extract real relation names from the parsed SQL syntax.

use crate::database::read_scope::{CteScope, physical, table_commands};
use std::collections::BTreeSet;
const SCHEMA: &str = ".";
const DELIMITER: &str = "__";
const RESERVED: [char; 4] = ['.', '/', '\\', '\0'];
use std::ops::ControlFlow;

use sqlparser::ast::{
    CopySource, Expr, FromTable, Ident, ObjectName, ObjectNamePart, ObjectType, Query, Select,
    Statement, TableFactor, TableObject, Visit, Visitor,
};

use super::super::{
    operation_path::OperationKind,
    sql_effect::{Effect, effect},
};

// Distinct visible names and evidence that prevents an exact comparison.
#[derive(Default)]
pub(super) struct Relations {
    // boring:reason[24] Deduplicate repeated reads per statement before merging companion sources.
    pub(super) names: BTreeSet<String>,
    // boring:reason[24] Retain each ambiguous name once for a separate diagnostic.
    pub(super) unrepresentable: BTreeSet<String>,
    pub(super) incomplete: bool,
}

impl Relations {
    fn add(&mut self, name: &ObjectName) {
        // boring:reason[24] Validate all components of one qualified name before joining them.
        let parts = name
            .0
            .iter()
            // Reject the entire name if any component is ambiguous.
            .map(|part| match part {
                // Only literal identifier parts have a directory spelling.
                // Check reserved separators before joining schema components.
                ObjectNamePart::Identifier(id) if representable(&id.value) => {
                    // Borrow the validated spelling until the join.
                    Some(id.value.as_str())
                }
                // Dynamic names cannot be encoded.
                _ => None,
            })
            .collect::<Option<Vec<_>>>();
        // An empty name is not a table.
        if let Some(parts) = parts.filter(|parts| !parts.is_empty()) {
            // Store the canonical schema-qualified form.
            self.names.insert(parts.join(SCHEMA));
        } else {
            // Keep the original SQL spelling for review.
            self.unrepresentable.insert(name.to_string());
        }
    }

    fn add_factor(&mut self, factor: &TableFactor) {
        // Only a direct table factor proves a write target.
        match factor {
            // Exclude table-valued functions.
            TableFactor::Table {
                name, args: None, ..
            } => self.add(name),
            // Unrecognized target shapes make the summary partial.
            _ => self.incomplete = true,
        }
    }
}

// The directory syntax uses "." for an explicit schema and "__" to separate
// relations. Do not silently conflate an identifier containing a separator.
fn representable(value: &str) -> bool {
    !value.is_empty() && !value.contains(DELIMITER) && !value.contains(RESERVED)
}

// boring:reason[50] OperationKind is a Copy selector supplied by the directory.
pub(super) fn collect(kind: OperationKind, statement: &Statement) -> Relations {
    let mut result = Relations::default();
    // Select the relevant side of the statement using its proven effect.
    match effect(statement) {
        // Reads contribute only to query signatures.
        Effect::Read => {
            // Mutation helpers can read without adding a target.
            if kind == OperationKind::Query {
                // Resolve local aliases before adding relation names.
                collect_reads(statement, &mut result);
            }
        }
        // Writes contribute their explicit targets, including nested writes.
        Effect::Write(_) => {
            // A write in a query prevents an exact read signature.
            match kind {
                // Visit only target-bearing nodes.
                OperationKind::Mutation => {
                    // Accumulate writes from every executed descendant.
                    let _ = statement.visit(&mut result);
                }
                // Keep any evidence gathered from other statements.
                OperationKind::Query => result.incomplete = true,
                // No direction was declared.
                OperationKind::Other => {}
            }
        }
        // An unclassified effect cannot prove the absence of other relations.
        Effect::Unknown => result.incomplete = true,
        // Non-executing statements contribute no data access.
        _ => {}
    }
    result
    // boring:reason[51] Each effect populates the same returned summary until the match finishes.
}

fn collect_reads(statement: &Statement, result: &mut Relations) {
    // COPY and EXPLAIN may wrap the query to traverse.
    match statement {
        // Visit the inner query once with its own alias stack.
        Statement::Query(query)
        | Statement::Copy {
            source: CopySource::Query(query),
            to: true,
            ..
        } => {
            // Start with no enclosing aliases.
            let _ = query.visit(&mut Reads {
                result,
                // boring:reason[24] Retain one frame per active query to resolve outer references.
                scopes: Vec::new(),
            });
        }
        // COPY table TO reads the table directly.
        Statement::Copy {
            source: CopySource::Table { table_name, .. },
            to: true,
            ..
        } => result.add(table_name),
        // effect already established that EXPLAIN executes its child.
        Statement::Explain { statement, .. } => collect_reads(statement, result),
        // Unsupported reads cannot establish an exact signature.
        _ => result.incomplete = true,
    }
}

/// Resolve table factors against the active query ancestry.
struct Reads<'a> {
    result: &'a mut Relations,
    scopes: Vec<CteScope>,
}

impl Reads<'_> {
    fn add(&mut self, name: &ObjectName) {
        // CTE aliases are local names, not physical relation dependencies.
        if physical(&self.scopes, name) {
            // Keep the original identifier spelling for directory validation.
            self.result.add(name);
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
        // Resolve TABLE commands after all nonrecursive aliases have become visible.
        table_commands(&query.body, &mut |name| {
            // An absent operand prevents a complete signature.
            if let Some(name) = name {
                // Apply the same alias rules as a FROM clause.
                self.add(&name);
            } else {
                // Preserve any already known names.
                let result = &mut self.result;
                result.incomplete = true;
            }
        });
        self.scopes.pop();
        // Only nested queries can complete an alias in a parent scope.
        if let Some(parent) = self.scopes.last_mut() {
            // Let the parent verify the child identity.
            parent.complete(query);
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_table_factor(&mut self, factor: &TableFactor) -> ControlFlow<()> {
        // Function arguments distinguish calls from physical relations.
        if let TableFactor::Table {
            name, args: None, ..
        } = factor
        {
            // Resolve this name before recording it.
            self.add(name);
        }
        ControlFlow::Continue(())
    }
}

impl Relations {
    fn delete_target(&mut self, delete: &sqlparser::ast::Delete) {
        let (FromTable::WithFromKeyword(from) | FromTable::WithoutKeyword(from)) = &delete.from;
        // PostgreSQL DELETE has exactly one explicit target. USING is a read.
        if let [table] = from.as_slice()
            && table.joins.is_empty()
            && delete.tables.is_empty()
        {
            // Record the target without USING sources.
            self.add_factor(&table.relation);
        } else {
            // Multi-target DELETE cannot prove one PostgreSQL target.
            self.incomplete = true;
        }
    }

    fn add_select_into_target(&mut self, target: &Expr) {
        // SELECT INTO stores its target as an expression.
        let parts: &[Ident] = match target {
            // A bare target needs one component.
            Expr::Identifier(id) => std::slice::from_ref(id),
            // Keep schema qualification intact.
            Expr::CompoundIdentifier(ids) => ids,
            // Reject targets that would require expression evaluation.
            _ => {
                // Computed expressions have no definite identifier.
                self.incomplete = true;
                return;
            }
        };
        self.add(&ObjectName(
            // boring:reason[24] ObjectName owns the parts of this single INTO target.
            parts
                .iter()
                .cloned()
                .map(ObjectNamePart::Identifier)
                .collect(),
        ));
    }
}

impl Visitor for Relations {
    type Break = ();

    fn pre_visit_statement(&mut self, statement: &Statement) -> ControlFlow<()> {
        // Read-side factors never add implicit targets.
        match statement {
            // INSERT SELECT writes only the destination.
            // Distinguish named relations from function destinations.
            Statement::Insert(insert) => match &insert.table {
                // Named destinations identify exact targets.
                TableObject::TableName(name) => self.add(name),
                // Function destinations do not identify a physical table.
                _ => self.incomplete = true,
            },
            // PostgreSQL UPDATE names its target separately from FROM.
            Statement::Update(update) => {
                // A joined target cannot be reduced to its leading factor.
                let table = &update.table;
                // Only the single-table form has a definite target.
                if table.joins.is_empty() {
                    // Exclude read-side sources.
                    self.add_factor(&table.relation);
                } else {
                    // Preserve evidence from other statements.
                    self.incomplete = true;
                }
            }
            // Exclude DELETE USING reads.
            Statement::Delete(delete) => self.delete_target(delete),
            // MERGE writes the destination, not its source.
            Statement::Merge(merge) => self.add_factor(&merge.table),
            // Every explicitly listed table is affected.
            Statement::Truncate(truncate) => truncate
                .table_names
                .iter()
                .for_each(|target| self.add(&target.name)),
            // COPY FROM writes the destination table.
            Statement::Copy {
                source: CopySource::Table { table_name, .. },
                to: false,
                ..
            } => self.add(table_name),
            // CTAS reads do not belong to the write signature.
            Statement::CreateTable(table) => self.add(&table.name),
            // A foreign table has a local SQL name.
            Statement::CreateForeignTable(table) => self.add(&table.name),
            // Use the explicitly named existing relation.
            Statement::AlterTable(table) => self.add(&table.name),
            // Record the view rather than its underlying sources.
            Statement::CreateView(view) => self.add(&view.name),
            // The modified view owns the operation.
            Statement::AlterView(view) => self.add(&view.name),
            // The materialized destination is rewritten.
            Statement::RefreshMaterializedView(view) => self.add(&view.name),
            // Restrict DROP to objects represented by relation directories.
            Statement::Drop {
                object_type:
                    ObjectType::Table
                    | ObjectType::ForeignTable
                    | ObjectType::View
                    | ObjectType::MaterializedView,
                names,
                ..
            } => {
                // Implicit cascades are outside the statement.
                names.iter().for_each(|name| self.add(name));
            }
            // Traversal reaches writes inside the query body or executed plan.
            Statement::Query(_) | Statement::Explain { .. } | Statement::Copy { to: true, .. } => {}
            // Index-only or unsupported statements lack explicit table targets.
            _ => self.incomplete = true,
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<()> {
        // SELECT without INTO creates no destination.
        if let Some(into) = &select.into {
            // Check every explicit destination.
            for target in &into.targets {
                // Resolve the expression as a relation name.
                self.add_select_into_target(target);
            }
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
pub(super) mod test_support_for_collect;

#[cfg(test)]
mod tests_for_representable;

#[cfg(test)]
mod tests_for_relations_add;

#[cfg(test)]
mod tests_for_add_factor;

#[cfg(test)]
mod tests_for_collect;

#[cfg(test)]
mod tests_for_collect_reads;

#[cfg(test)]
mod tests_for_reads_add;

#[cfg(test)]
mod tests_for_pre_visit_query;

#[cfg(test)]
mod tests_for_post_visit_query;

#[cfg(test)]
mod tests_for_pre_visit_table_factor;

#[cfg(test)]
mod tests_for_delete_target;

#[cfg(test)]
mod tests_for_add_select_into_target;

#[cfg(test)]
mod tests_for_pre_visit_statement;

#[cfg(test)]
mod tests_for_pre_visit_select;
