//! Match the declared relation signature to visible, explicit SQL relations.

mod relations;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use boring_linter::general::LineReasons;
use sqlparser::ast::Statement;

use super::{
    Review, Site,
    operation_path::{OperationKind, operation_kind, relation_directory},
};
use relations::Relations;

pub(super) const RULE: u16 = 71;

#[derive(Clone, Copy)]
struct EvidenceSite<'a> {
    path: &'a Path,
    line: usize,
    explained: bool,
}

impl<'a> EvidenceSite<'a> {
    fn new(site: &Site<'a, '_>, line: usize) -> Self {
        let line = site.inline.unwrap_or(line);
        Self {
            path: site.path,
            line,
            explained: site.reasons.contains(line, RULE),
        }
    }
}

struct Operation<'a> {
    kind: OperationKind,
    directory: &'a str,
    names: BTreeMap<String, EvidenceSite<'a>>,
    unrepresentable: BTreeMap<String, EvidenceSite<'a>>,
    incomplete: bool,
}

impl<'a> Operation<'a> {
    fn new(kind: OperationKind, directory: &'a str) -> Self {
        Self {
            kind,
            directory,
            names: BTreeMap::new(),
            unrepresentable: BTreeMap::new(),
            incomplete: false,
        }
    }

    fn observe(&mut self, result: Relations, evidence: EvidenceSite<'a>) {
        for name in result.names {
            self.names.entry(name).or_insert(evidence);
        }
        for name in result.unrepresentable {
            self.unrepresentable.entry(name).or_insert(evidence);
        }
        self.incomplete |= result.incomplete;
    }

    fn diagnostic(&self, full_scope: bool) -> Option<(EvidenceSite<'a>, String)> {
        let kind = match self.kind {
            OperationKind::Query => "read",
            OperationKind::Mutation => "write",
            OperationKind::Other => return None,
        };
        // If a name itself contains a reserved separator, there is no unique
        // directory encoding. Ask for a decision without inventing escaping.
        if !self.unrepresentable.is_empty() {
            let names = self
                .unrepresentable
                .keys()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            return Some((
                earliest(self.unrepresentable.values().copied())?,
                format!(
                    "The {kind} relation name(s) {names} cannot be represented unambiguously with the directory separators '.' and '__'."
                ),
            ));
        }
        if self.names.is_empty() {
            return None;
        }
        let declared: BTreeSet<_> = self.directory.split("__").collect();
        let expected: BTreeSet<_> = self.names.keys().map(String::as_str).collect();
        // Adjacent underscores can belong to either a relation name or the
        // separator. For a partial scan, only assert absence when no bounded
        // occurrence of that explicit name exists.
        let missing: Vec<_> = expected
            .iter()
            .copied()
            .filter(|name| !contains_relation(self.directory, name))
            .collect();
        let canonical = declared.iter().copied().collect::<Vec<_>>().join("__");
        let ordered =
            self.directory.contains("___") || canonical == self.directory && !declared.contains("");
        if full_scope && !self.incomplete {
            let signature = expected.iter().copied().collect::<Vec<_>>().join("__");
            if self.directory == signature {
                return None;
            }
            let site = self
                .missing_site(&missing)
                .or_else(|| earliest(self.names.values().copied()))?;
            return Some((
                site,
                format!(
                    "Directory {:?} differs from the visible {kind} relation signature {:?}.",
                    self.directory, signature
                ),
            ));
        }
        // A restricted/incomplete scan can detect omitted observed relations
        // and noncanonical ordering, but cannot establish surplus entries.
        if !missing.is_empty() {
            let site = self.missing_site(&missing)?;
            return Some((
                site,
                format!(
                    "Directory {:?} omits visible {kind} relation(s) {}.",
                    self.directory,
                    missing.join(", ")
                ),
            ));
        }
        if !ordered {
            return Some((
                earliest(self.names.values().copied())?,
                format!(
                    "Directory {:?} has empty, repeated or unsorted relation names.",
                    self.directory
                ),
            ));
        }
        None
    }

    fn missing_site(&self, missing: &[&str]) -> Option<EvidenceSite<'a>> {
        earliest(
            missing
                .iter()
                .filter_map(|name| self.names.get(*name).copied()),
        )
    }
}

fn contains_relation(directory: &str, name: &str) -> bool {
    directory.match_indices(name).any(|(start, matched)| {
        let before = &directory[..start];
        let after = &directory[start + matched.len()..];
        (before.is_empty() || before.ends_with("__"))
            && (after.is_empty() || after.starts_with("__"))
    })
}

fn earliest<'a>(sites: impl Iterator<Item = EvidenceSite<'a>>) -> Option<EvidenceSite<'a>> {
    sites.min_by_key(|site| (site.path, site.line))
}

pub(super) struct RelationSignatures<'a> {
    active: bool,
    full_scope: bool,
    operations: BTreeMap<PathBuf, Operation<'a>>,
}

impl<'a> RelationSignatures<'a> {
    pub(super) fn new(active: bool, full_scope: bool) -> Self {
        Self {
            active,
            full_scope,
            operations: BTreeMap::new(),
        }
    }

    fn operation(&mut self, path: &'a Path) -> Option<&mut Operation<'a>> {
        if !self.active {
            return None;
        }
        let kind = operation_kind(path)?;
        if kind == OperationKind::Other {
            return None;
        }
        let directory = relation_directory(path)?;
        Some(
            self.operations
                .entry(path.with_extension(""))
                .or_insert_with(|| Operation::new(kind, directory)),
        )
    }

    pub(super) fn unknown(&mut self, path: &'a Path) {
        if let Some(operation) = self.operation(path) {
            operation.incomplete = true;
        }
    }

    pub(super) fn observe(&mut self, site: &Site<'a, '_>, line: usize, statement: &Statement) {
        let Some(operation) = self.operation(site.path) else {
            return;
        };
        let result = relations::collect(operation.kind, statement);
        operation.observe(result, EvidenceSite::new(site, line));
    }

    fn diagnostics(self) -> impl Iterator<Item = (EvidenceSite<'a>, String)> {
        let full_scope = self.full_scope;
        self.operations
            .into_values()
            .filter_map(move |operation| operation.diagnostic(full_scope))
            .filter(|(site, _)| !site.explained)
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn finish_relation_signatures(&mut self) {
        let operations = std::mem::replace(
            &mut self.relation_signatures,
            RelationSignatures::new(false, false),
        );
        let reasons = LineReasons::default();
        for (evidence, cause) in operations.diagnostics() {
            let site = Site {
                path: evidence.path,
                inline: None,
                reasons: &reasons,
            };
            self.report(&site, evidence.line, RULE, cause);
        }
    }
}
