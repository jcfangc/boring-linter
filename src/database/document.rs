//! Only declarations in PostgreSQL line comments before the first statement are authoritative.
use boring_linter::general::has_intent_text;
use serde::Deserialize;
use sqlparser::ast::ColumnDef;
use sqlparser::tokenizer::{Token, TokenWithSpan, Whitespace};
use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

use super::{Review, Site};

const TABLE: &str = "boring:table";
const MATERIAL: &str = "boring:materialization";
const TABLE_RULE: u16 = 53;
const MATERIAL_RULE: u16 = 59;
const LINE_PREFIX: &str = "--";
const OBJECT: char = '{';
const INVALID: &str = "expected a JSON object with named fields";
const DUPLICATE: &str = "duplicate declaration for the same object";
const EMPTY_MATERIAL: &str = "empty materialization explanation";
const EMPTY_PURPOSE: &str = "missing table purpose";

/// Link validation errors back to the first accepted table header.
pub(super) struct Declaration {
    pub(super) line: usize,
    pub(super) table: Table,
}

/// Declarations remaining after the SQL walk are stale.
#[derive(Default)]
pub(super) struct Document {
    pub tables: BTreeMap<String, Declaration>,
    materials: BTreeMap<String, usize>,
}

/// Each physical column belongs to exactly one declared category.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Table {
    name: String,
    purpose: String,
    facts: Vec<String>,
    pub derived: Vec<String>,
    pub references: Vec<String>,
}

/// A final value has a stability condition, while mutable values need a maintenance plan.
#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Materialization {
    Final {
        name: String,
        #[serde(rename = "final")]
        condition: String,
    },
    Mutable {
        name: String,
        why: String,
        maintain: String,
        invalidate: String,
        rebuild: String,
    },
}

impl Document {
    fn insert(&mut self, kind: &str, json: &str, line: usize) -> Result<(), String> {
        // Serde also accepts positional arrays for structs. A declaration needs explicit keys.
        if !json.starts_with(OBJECT) {
            // Reject positional input before deserialization can discard field names.
            return Err(INVALID.into());
        }
        // A rejected duplicate must never overwrite earlier reference or derivation evidence.
        if kind == TABLE {
            // The table name is the exact SQL object key.
            let table: Table = serde_json::from_str(json).map_err(|error| error.to_string())?;
            // Retain only the first declaration and its original line.
            let Entry::Vacant(slot) = self.tables.entry(table.name.clone()) else {
                // Preserve the original classification for downstream checks.
                return Err(DUPLICATE.into());
            };
            slot.insert(Declaration { line, table });
        } else {
            // Header parsing dispatches only the two recognized declaration forms.
            let material: Materialization =
                serde_json::from_str(json).map_err(|error| error.to_string())?;
            // Final and mutable values have different evidence requirements.
            let name = match material {
                // A final value must state what prevents future changes.
                Materialization::Final { name, condition } => {
                    // A placeholder is not a stability condition.
                    if !has_intent_text(&condition) {
                        // Invalid evidence must not reserve the declaration key.
                        return Err(EMPTY_MATERIAL.into());
                    }
                    name
                }
                // Mutable results require a complete recovery plan.
                Materialization::Mutable {
                    name,
                    why,
                    maintain,
                    invalidate,
                    rebuild,
                } => {
                    // Require an independent explanation of each action.
                    let actions = [why, maintain, invalidate, rebuild];
                    // A single placeholder leaves the plan incomplete.
                    if !actions.iter().all(|text| has_intent_text(text)) {
                        // No partial contract may satisfy the materialization check.
                        return Err(EMPTY_MATERIAL.into());
                    }
                    name
                }
            };
            // Keep the original location for stale materialization reports.
            let Entry::Vacant(slot) = self.materials.entry(name) else {
                // A duplicate cannot move the initial declaration.
                return Err(DUPLICATE.into());
            };
            slot.insert(line);
        }
        Ok(())
    }
}

impl Table {
    pub fn validate(&self, columns: &[ColumnDef]) -> Vec<String> {
        // boring:reason[24] Return all mismatches for a single header, bounded by its fields and table width.
        let mut errors = Vec::new();
        // A syntactically present purpose can still be a placeholder.
        if !has_intent_text(&self.purpose) {
            // Report this alongside any column drift.
            errors.push(EMPTY_PURPOSE.into());
        }
        // boring:reason[24] Index each actual column once for reference validation and sorted set differences.
        let expected: BTreeSet<_> = columns
            .iter()
            .map(|column| {
                // Use identifier values so quoted case remains significant.
                let name = &column.name;
                &name.value
            })
            .collect();
        // boring:reason[24] One entry per declared name detects repetitions within or across categories.
        let mut declared = BTreeSet::new();
        // Both lists share the same uniqueness constraint.
        for name in self.facts.iter().chain(&self.derived) {
            // boring:reason[25] Only the second and subsequent mentions are duplicates.
            if !declared.insert(name) {
                // Keep checking the remaining names for independent drift.
                errors.push(format!("duplicate classification {name:?}"));
            }
        }
        // Every actual column needs a classification.
        for name in expected.difference(&declared) {
            // Surface newly added or renamed columns.
            errors.push(format!("missing column {name:?}"));
        }
        // Every declaration must also still exist.
        for name in declared.difference(&expected) {
            // Include the old spelling so a rename is visible in both directions.
            errors.push(format!("stale column {name:?}"));
        }
        // boring:reason[24] Reference membership is independent of classification and bounded by the header.
        let mut references = BTreeSet::new();
        // Referenced names can belong to either category.
        for name in &self.references {
            // boring:reason[25] Each reference must be unique and name an actual local column.
            if !references.insert(name) || !expected.contains(name) {
                // Unknown references cannot be verified by the foreign key checker.
                errors.push(format!("unknown or repeated reference {name:?}"));
            }
        }
        errors
        // boring:reason[51] Final reference checks append to the same ordered error list as the set comparisons.
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn header(&mut self, site: &Site<'a, '_>, tokens: &[TokenWithSpan]) -> Document {
        let mut doc = Document::default();
        let mut in_header = true;
        // Continue past the first statement to diagnose misplaced declarations.
        for token in tokens {
            // boring:reason[25] Only whitespace tokens can contain real SQL comments.
            let Token::Whitespace(space) = &token.token else {
                // No later entry can authorize an earlier statement.
                in_header = false;
                continue;
            };
            // boring:reason[25] Ignore text inside nested block comments.
            let Whitespace::SingleLineComment { prefix, comment } = space else {
                // Whitespace and block comments leave header state unchanged.
                continue;
            };
            // boring:reason[25] Only PostgreSQL line comments carry declarations.
            if prefix != LINE_PREFIX {
                // Ignore dialect-specific comment markers.
                continue;
            }
            let text = comment.trim();
            let kind = text.split_whitespace().next().unwrap_or_default();
            // boring:reason[25] Exact markers prevent accidental matches in prose.
            let number = match kind {
                // A table header describes column classifications.
                TABLE => TABLE_RULE,
                // Materializations follow their own rule and exemption policy.
                MATERIAL => MATERIAL_RULE,
                // An ordinary comment is not a declaration.
                _ => continue,
            };
            let span = token.span;
            let start = span.start;
            let line = start.line as usize;
            // boring:reason[25] Only header declarations may populate the lookup maps.
            if !in_header {
                // Report the late marker at its own line.
                self.report(
                    site,
                    line,
                    number,
                    format!("{kind} must precede the first statement."),
                );
            // boring:reason[25] Syntax and duplicate errors belong to the rejected header line.
            } else if let Err(error) = doc.insert(kind, text[kind.len()..].trim(), line) {
                // Accepted entries remain available for the rest of the file.
                self.report(
                    site,
                    line,
                    number,
                    format!("Invalid {kind} declaration: {error}."),
                );
            }
        }
        doc
        // boring:reason[51] The header state and declarations advance together through the last possible late marker.
    }

    pub(super) fn materialization(
        &mut self,
        site: &Site<'a, '_>,
        line: usize,
        doc: &mut Document,
        name: &str,
    ) {
        // Match each stored result to one named maintenance contract.
        if doc.materials.remove(name).is_none() {
            // Only missing contracts need a local decision.
            self.report(
                site,
                line,
                MATERIAL_RULE,
                format!("{name} stores a derived result."),
            );
        }
    }

    // boring:reason[50] Consume the remaining maps to report every unmatched declaration exactly once.
    pub(super) fn unmatched_declarations(&mut self, site: &Site<'a, '_>, doc: Document) {
        // Table definitions consume their entries during the statement walk.
        for entry in doc.tables {
            // Retain the declaration line even if the table disappeared.
            let name = entry.0;
            let declaration = entry.1;
            self.report(
                site,
                declaration.line,
                TABLE_RULE,
                format!("Stale declaration for {name}: no matching CREATE TABLE."),
            );
        }
        // Materialization declarations have an independent namespace.
        for entry in doc.materials {
            // Preserve the spelling of the unmatched result.
            let name = entry.0;
            self.report(
                site,
                entry.1,
                MATERIAL_RULE,
                format!("Stale materialization declaration for {name}."),
            );
        }
    }
}

#[cfg(test)]
mod tests_for_insert;

#[cfg(test)]
mod tests_for_validate;

#[cfg(test)]
mod tests_for_header;

#[cfg(test)]
mod tests_for_materialization;

#[cfg(test)]
mod tests_for_unmatched_declarations;
