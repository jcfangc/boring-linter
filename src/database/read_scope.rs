//! Resolve PostgreSQL CTE visibility and TABLE operands for read-side checks.
use sqlparser::ast::{ObjectName, ObjectNamePart, Query, SetExpr, Table};
use std::collections::{BTreeMap, BTreeSet};

// One WITH namespace, indexed by visibility and AST child identity.
#[derive(Default)]
pub(super) struct CteScope {
    // boring:reason[24] Index visible aliases in this WITH for repeated table lookups.
    visible: BTreeSet<String>,
    // Pointer identity is used only to identify which AST child has finished.
    // We never dereference a stored pointer.
    // boring:reason[24] Index unfinished sibling bodies for logarithmic removal without scanning all aliases.
    pending: BTreeMap<*const Query, String>,
}

impl CteScope {
    pub(super) fn new(query: &Query) -> Self {
        // A query without WITH still gets its own stack frame.
        let Some(with) = &query.with else {
            // No aliases to publish.
            return Self::default();
        };
        let mut scope = Self::default();
        // Publish recursive aliases together, otherwise wait for each child.
        for cte in &with.cte_tables {
            // Keep the parsed spelling after identifier normalization.
            let alias = &cte.alias;
            let id = &alias.name;
            let name = id.value.clone();
            // boring:reason[25] All aliases in this WITH follow the same visibility mode.
            if with.recursive {
                // A recursive body may refer to itself.
                scope.visible.insert(name);
            } else {
                // A nonrecursive body can still read a real table with its own name.
                scope
                    .pending
                    .insert(std::ptr::from_ref(cte.query.as_ref()), name);
            }
        }
        scope
        // boring:reason[51] Both alias indexes are built across the complete WITH list.
    }

    pub(super) fn complete(&mut self, query: &Query) {
        // Only a directly owned CTE body unlocks its alias.
        if let Some(name) = self.pending.remove(&std::ptr::from_ref(query)) {
            // Later siblings and the main body can now see this alias.
            self.visible.insert(name);
        }
    }
}

pub(super) fn physical(scopes: &[CteScope], name: &ObjectName) -> bool {
    // A schema-qualified reference cannot denote an unqualified alias.
    let [ObjectNamePart::Identifier(id)] = name.0.as_slice() else {
        // Retain qualified names for the consumer's own encoding.
        return true;
    };
    !scopes
        .iter()
        .rev()
        .any(|scope| scope.visible.contains(&id.value))
}

fn table(table: &Table) -> Option<ObjectName> {
    let name = table.table_name.as_ref()?;
    // boring:reason[24] The parser's ObjectName representation owns at most a schema and a table here.
    let parts = table
        .schema_name
        .iter()
        .chain([name])
        .cloned()
        .map(ObjectNamePart::Identifier)
        .collect();
    Some(ObjectName(parts))
}

pub(super) fn table_commands(body: &SetExpr, emit: &mut impl FnMut(Option<ObjectName>)) {
    // Visit the local set expression only. Nested queries own separate scopes.
    match body {
        // TABLE reads a relation without creating a TableFactor.
        SetExpr::Table(source) => emit(table(source)),
        // Visit both inputs regardless of union, intersection or difference.
        SetExpr::SetOperation { left, right, .. } => {
            // Retain SQL order when emitting operands.
            table_commands(left, emit);
            table_commands(right, emit);
        }
        // Regular SELECT inputs are handled by the table-factor visitor.
        _ => {}
    }
}

#[cfg(test)]
mod tests_for_new;

#[cfg(test)]
mod tests_for_complete;

#[cfg(test)]
mod tests_for_table;

#[cfg(test)]
mod tests_for_table_commands;

#[cfg(test)]
mod tests_for_physical;

#[cfg(test)]
mod test_support_for_read_scope;
