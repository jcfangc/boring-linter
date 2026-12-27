//! Compare explicit table constraints with the column roles in the SQL header.
use sqlparser::ast::{
    AlterTable, AlterTableOperation, ColumnDef, ColumnOption, CreateTable, DataType, Expr,
    GeneratedExpressionMode, TableConstraint,
};
use std::collections::HashSet;

use super::{Document, Review, Site};

const TABLE_RULE: u16 = 53;
const COLUMN_RULE: u16 = 54;
const PRIMARY_RULE: u16 = 55;
const REFERENCE_RULE: u16 = 56;
const SEPARATOR: &str = ", ";
const SERIAL_TYPES: [&str; 6] = [
    "smallserial",
    "serial",
    "bigserial",
    "serial2",
    "serial4",
    "serial8",
];

// Compare only the local members of each key with the declared columns.
#[derive(Default)]
struct Keys<'a> {
    primary: HashSet<&'a str>,
    foreign: HashSet<&'a str>,
}

impl<'a> Keys<'a> {
    fn collect(table: &'a CreateTable) -> Self {
        let mut keys = Self::default();
        // Table-level constraints can protect several columns together.
        for constraint in &table.constraints {
            // boring:reason[25] Different key types supply independent guarantees.
            match constraint {
                // Only simple identifiers establish primary-key membership.
                TableConstraint::PrimaryKey(key) => {
                    // Keep local column spellings rather than rendering expressions.
                    keys.primary.extend(key.columns.iter().filter_map(|col| {
                        // Expressions do not establish a non-null guarantee for their inputs.
                        let part = &col.column;
                        // Require a bare identifier in this key position.
                        let Expr::Identifier(name) = &part.expr else {
                            // Skip functions and expressions.
                            return None;
                        };
                        Some(name.value.as_str())
                    }));
                }
                // References name the local columns separately from the remote key.
                TableConstraint::ForeignKey(key) => keys
                    .foreign
                    .extend(key.columns.iter().map(|id| id.value.as_str())),
                // Unique and check constraints are not primary or foreign keys.
                _ => {}
            }
        }
        // Inline constraints protect only their own column.
        for column in &table.columns {
            // Borrow names for the lifetime of the parsed CREATE TABLE.
            let name = &column.name;
            // Multiple constraint types may coexist on one column.
            for option in &column.options {
                // boring:reason[25] Record each key independently of its position in the option list.
                match option.option {
                    // An inline primary key implies non-nullability.
                    ColumnOption::PrimaryKey(_) => {
                        // Share the same index with table-level key members.
                        keys.primary.insert(&name.value);
                    }
                    // An inline REFERENCES clause covers the local identifier.
                    ColumnOption::ForeignKey(_) => {
                        // Do not substitute the referenced remote column.
                        keys.foreign.insert(&name.value);
                    }
                    // Other options cannot establish these two key types.
                    _ => {}
                }
            }
        }
        keys
        // boring:reason[51] Both constraint passes contribute to the same pair of key indexes.
    }
}

fn stored(column: &ColumnDef) -> bool {
    column.options.iter().any(|opt| {
        // A virtual expression is recomputed and does not persist a result.
        matches!(
            opt.option,
            ColumnOption::Generated {
                generation_expr_mode: Some(GeneratedExpressionMode::Stored),
                ..
            }
        )
    })
}

fn required(column: &ColumnDef) -> bool {
    // PostgreSQL expands an unqualified serial pseudo-type to an integer with NOT NULL.
    if let DataType::Custom(name, modifiers) = &column.data_type
        && modifiers.is_empty()
        && let [part] = name.0.as_slice()
        && let Some(ident) = part.as_ident()
        && SERIAL_TYPES.contains(&ident.value.as_str())
    {
        // Only the built-in unqualified spelling supplies this guarantee.
        return true;
    }
    column.options.iter().any(|opt| {
        // Identity generation implies NOT NULL, unlike a computed expression.
        matches!(
            opt.option,
            ColumnOption::NotNull
                | ColumnOption::Generated {
                    generation_expr: None,
                    ..
                }
        )
    })
}

impl<'a> Review<'a, '_> {
    pub(super) fn create_table(
        &mut self,
        site: &Site<'a, '_>,
        line: usize,
        table: &CreateTable,
        doc: &mut Document,
    ) {
        let name = table.name.to_string();
        let keys = Keys::collect(table);
        let declaration = doc.tables.remove(&name);
        // Check the complete declaration against this table before reporting its columns.
        if let Some(entry) = &declaration {
            // Keep the header location for classification errors.
            let spec = &entry.table;
            let mut errors = spec.validate(&table.columns);
            // A stored generated expression is derived by construction.
            for column in &table.columns {
                // Match on the parsed identifier value, preserving quoted case.
                let identifier = &column.name;
                // boring:reason[25] Only stored generated columns force the derived role.
                if stored(column) && !spec.derived.contains(&identifier.value) {
                    // Combine role mismatches with missing and stale names.
                    errors.push(format!(
                        "stored generated column {identifier} must be derived"
                    ));
                }
            }
            // A valid declaration has no header-level finding.
            if !errors.is_empty() {
                // Preserve one grouped explanation per table header.
                self.report(
                    site,
                    entry.line,
                    TABLE_RULE,
                    format!("{name}: {}.", errors.join(SEPARATOR)),
                );
            }
            // boring:reason[51] The last generated column can still add a classification error before reporting.
        } else {
            // Missing declarations do not suppress structural checks.
            self.report(
                site,
                line,
                TABLE_RULE,
                format!("No file header declaration for table {name}."),
            );
        }
        // Primary keys must be visible in the current statement.
        if keys.primary.is_empty() {
            // A later ALTER cannot be inferred from this CREATE.
            self.report(
                site,
                line,
                PRIMARY_RULE,
                format!("CREATE TABLE {name} declares no primary key in this statement."),
            );
        }
        let spec = declaration.as_ref().map(|entry| &entry.table);
        // Report column obligations at the identifier, not the table header.
        for column in &table.columns {
            // Use the SQL token span for per-column reasons.
            let identifier = &column.name;
            let span = identifier.span;
            let start = span.start;
            let line = start.line as usize;
            let id = &identifier.value;
            // boring:reason[25] Primary-key membership is an independent non-null guarantee.
            if !required(column) && !keys.primary.contains(id.as_str()) {
                // Keep the declared spelling visible in the finding.
                self.report(
                    site,
                    line,
                    COLUMN_RULE,
                    format!("Column {identifier} lacks an explicit non-null guarantee here."),
                );
            }
            // boring:reason[25] Only explicitly declared references require a local foreign key.
            if spec.is_some_and(|table| table.references.contains(id))
                && !keys.foreign.contains(id.as_str())
            {
                // Remote names alone cannot satisfy a local reference.
                let cause = format!(
                    "{name}.{identifier} is declared as a reference but has no foreign key in this statement."
                );
                self.report(site, line, REFERENCE_RULE, cause);
            }
            // boring:reason[25] A stored expression and a declared derivation create one obligation together.
            if stored(column) || spec.is_some_and(|table| table.derived.contains(id)) {
                // Use the qualified column name as the materialization key.
                self.materialization(site, line, doc, &format!("{name}.{identifier}"));
            }
        }
    }

    pub(super) fn alter_table(
        &mut self,
        site: &Site<'a, '_>,
        table: &AlterTable,
        doc: &mut Document,
    ) {
        // A single ALTER can add several independently reviewable fields.
        for operation in &table.operations {
            // boring:reason[25] Renames and constraint changes do not introduce new fields.
            let AlterTableOperation::AddColumn { column_def, .. } = operation else {
                // Preserve later ADD COLUMN actions in the same statement.
                continue;
            };
            let identifier = &column_def.name;
            let span = identifier.span;
            let start = span.start;
            let line = start.line as usize;
            self.report(
                site,
                line,
                COLUMN_RULE,
                format!("ALTER TABLE adds {identifier}."),
            );
            // boring:reason[25] New stored expressions also require a maintenance decision.
            if stored(column_def) {
                // Match the same qualified form as CREATE TABLE.
                self.materialization(site, line, doc, &format!("{}.{identifier}", table.name));
            }
        }
    }
}

#[cfg(test)]
mod tests_for_collect;

#[cfg(test)]
mod tests_for_stored;

#[cfg(test)]
mod tests_for_required;

#[cfg(test)]
mod tests_for_create_table;

#[cfg(test)]
mod tests_for_alter_table;
