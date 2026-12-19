use sqlparser::ast::{
    AlterTable, AlterTableOperation, ColumnDef, ColumnOption, CreateTable, DataType, Expr,
    GeneratedExpressionMode, TableConstraint,
};
use std::collections::HashSet;

use super::{Document, Review, Site};

// Compare only the local members of each key with the declared columns.
#[derive(Default)]
struct Keys<'a> {
    primary: HashSet<&'a str>,
    foreign: HashSet<&'a str>,
}

impl<'a> Keys<'a> {
    fn collect(table: &'a CreateTable) -> Self {
        let mut keys = Self::default();
        for constraint in &table.constraints {
            match constraint {
                TableConstraint::PrimaryKey(key) => {
                    for col in &key.columns {
                        if let Expr::Identifier(name) = &col.column.expr {
                            keys.primary.insert(&name.value);
                        }
                    }
                }
                TableConstraint::ForeignKey(key) => keys
                    .foreign
                    .extend(key.columns.iter().map(|id| id.value.as_str())),
                _ => {}
            }
        }
        for column in &table.columns {
            for option in &column.options {
                match option.option {
                    ColumnOption::PrimaryKey(_) => {
                        keys.primary.insert(&column.name.value);
                    }
                    ColumnOption::ForeignKey(_) => {
                        keys.foreign.insert(&column.name.value);
                    }
                    _ => {}
                }
            }
        }
        keys
    }
}

fn stored(column: &ColumnDef) -> bool {
    column.options.iter().any(|opt| {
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
        && matches!(
            ident.value.as_str(),
            "smallserial" | "serial" | "bigserial" | "serial2" | "serial4" | "serial8"
        )
    {
        return true;
    }
    column.options.iter().any(|opt| {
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
        if let Some((header, spec)) = &declaration {
            let mut errors = spec.validate(&table.columns);
            for column in &table.columns {
                if stored(column) && !spec.derived.contains(&column.name.value) {
                    errors.push(format!(
                        "stored generated column {} must be derived",
                        column.name
                    ));
                }
            }
            if !errors.is_empty() {
                self.report(site, *header, 53, format!("{name}: {}.", errors.join(", ")));
            }
        } else {
            self.report(
                site,
                line,
                53,
                format!("No file header declaration for table {name}."),
            );
        }
        if keys.primary.is_empty() {
            self.report(
                site,
                line,
                55,
                format!("CREATE TABLE {name} declares no primary key in this statement."),
            );
        }
        for column in &table.columns {
            let line = column.name.span.start.line as usize;
            let id = &column.name.value;
            if !required(column) && !keys.primary.contains(id.as_str()) {
                self.report(
                    site,
                    line,
                    54,
                    format!(
                        "Column {} lacks an explicit non-null guarantee here.",
                        column.name
                    ),
                );
            }
            if declaration
                .as_ref()
                .is_some_and(|(_, spec)| spec.references.contains(id))
                && !keys.foreign.contains(id.as_str())
            {
                let cause = format!(
                    "{name}.{} is declared as a reference but has no foreign key in this statement.",
                    column.name
                );
                self.report(site, line, 56, cause);
            }
            if stored(column)
                || declaration
                    .as_ref()
                    .is_some_and(|(_, spec)| spec.derived.contains(id))
            {
                self.materialization(site, line, doc, &format!("{name}.{}", column.name));
            }
        }
    }

    pub(super) fn alter_table(
        &mut self,
        site: &Site<'a, '_>,
        table: &AlterTable,
        doc: &mut Document,
    ) {
        for operation in &table.operations {
            if let AlterTableOperation::AddColumn { column_def, .. } = operation {
                let line = column_def.name.span.start.line as usize;
                self.report(
                    site,
                    line,
                    54,
                    format!("ALTER TABLE adds {}.", column_def.name),
                );
                if stored(column_def) {
                    self.materialization(
                        site,
                        line,
                        doc,
                        &format!("{}.{}", table.name, column_def.name),
                    );
                }
            }
        }
    }
}
