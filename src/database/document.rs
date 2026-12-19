//! Only declarations in PostgreSQL line comments before the first statement are authoritative.
use boring_linter::general::has_intent_text;
use serde::Deserialize;
use sqlparser::ast::ColumnDef;
use sqlparser::tokenizer::{Token, TokenWithSpan, Whitespace};
use std::collections::{BTreeMap, BTreeSet};

use super::{Review, Site};

#[derive(Default)]
pub(super) struct Document {
    pub tables: BTreeMap<String, (usize, Table)>,
    materials: BTreeMap<String, usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Table {
    name: String,
    purpose: String,
    facts: Vec<String>,
    pub derived: Vec<String>,
    pub references: Vec<String>,
}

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
        if !json.starts_with('{') {
            return Err("expected a JSON object with named fields".into());
        }
        let duplicate = if kind == "boring:table" {
            let table: Table = serde_json::from_str(json).map_err(|e| e.to_string())?;
            let name = table.name.clone();
            self.tables.insert(name, (line, table)).is_some()
        } else {
            let material: Materialization =
                serde_json::from_str(json).map_err(|e| e.to_string())?;
            let name = match material {
                Materialization::Final { name, condition } if has_intent_text(&condition) => name,
                Materialization::Mutable {
                    name,
                    why,
                    maintain,
                    invalidate,
                    rebuild,
                } if [&why, &maintain, &invalidate, &rebuild]
                    .into_iter()
                    .all(|s| has_intent_text(s)) =>
                {
                    name
                }
                _ => return Err("empty materialization explanation".into()),
            };
            self.materials.insert(name, line).is_some()
        };
        if duplicate {
            return Err("duplicate declaration for the same object".into());
        }
        Ok(())
    }
}

impl Table {
    pub fn validate(&self, columns: &[ColumnDef]) -> Vec<String> {
        let mut errors = Vec::new();
        if !has_intent_text(&self.purpose) {
            errors.push("missing table purpose".into());
        }
        let expected: BTreeSet<_> = columns.iter().map(|col| &col.name.value).collect();
        let mut declared = BTreeSet::new();
        for name in self.facts.iter().chain(&self.derived) {
            if !declared.insert(name) {
                errors.push(format!("duplicate classification {name:?}"));
            }
        }
        for name in expected.difference(&declared) {
            errors.push(format!("missing column {name:?}"));
        }
        for name in declared.difference(&expected) {
            errors.push(format!("stale column {name:?}"));
        }
        let mut references = BTreeSet::new();
        for name in &self.references {
            if !references.insert(name) || !expected.contains(name) {
                errors.push(format!("unknown or repeated reference {name:?}"));
            }
        }
        errors
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn header(&mut self, site: &Site<'a, '_>, tokens: &[TokenWithSpan]) -> Document {
        let mut doc = Document::default();
        let mut in_header = true;
        for token in tokens {
            let Token::Whitespace(space) = &token.token else {
                in_header = false;
                continue;
            };
            let Whitespace::SingleLineComment { prefix, comment } = space else {
                continue;
            };
            if prefix != "--" {
                continue;
            }
            let text = comment.trim();
            let (kind, json) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
            let number = match kind {
                "boring:table" => 53,
                "boring:materialization" => 59,
                _ => continue,
            };
            let line = token.span.start.line as usize;
            if !in_header {
                self.report(
                    site,
                    line,
                    number,
                    format!("{kind} must precede the first statement."),
                );
            } else if let Err(e) = doc.insert(kind, json.trim(), line) {
                self.report(
                    site,
                    line,
                    number,
                    format!("Invalid {kind} declaration: {e}."),
                );
            }
        }
        doc
    }

    pub(super) fn materialization(
        &mut self,
        site: &Site<'a, '_>,
        line: usize,
        doc: &mut Document,
        name: &str,
    ) {
        if doc.materials.remove(name).is_none() {
            self.report(site, line, 59, format!("{name} stores a derived result."));
        }
    }

    pub(super) fn unmatched_declarations(&mut self, site: &Site<'a, '_>, doc: Document) {
        for (name, (line, _)) in doc.tables {
            self.report(
                site,
                line,
                53,
                format!("Stale declaration for {name}: no matching CREATE TABLE."),
            );
        }
        for (name, line) in doc.materials {
            self.report(
                site,
                line,
                59,
                format!("Stale materialization declaration for {name}."),
            );
        }
    }
}
