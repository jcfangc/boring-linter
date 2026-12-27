//! Match the declared relation signature to visible, explicit SQL relations.

mod relations;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use boring_linter::general::LineReasons;
use sqlparser::ast::Statement;

use super::{
    Review, Site,
    operation_path::{OperationKind, operation_kind, relation_directory},
};
use relations::Relations;

pub(super) use boring_linter::consts::RELATION_SIGNATURE_RULE as RULE;

const SEPARATOR: &str = "__";
const AMBIGUOUS: &str = "___";
const LIST: &str = ", ";
const READ: &str = "read";
const WRITE: &str = "write";
const NO_EXTENSION: &str = "";

/// Couple an actionable source position to its directory mismatch.
struct Mismatch<'a> {
    site: EvidenceSite<'a>,
    cause: String,
}

// Unexplained evidence sorts first, then source location breaks ties.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct EvidenceSite<'a> {
    explained: bool,
    path: &'a Path,
    line: usize,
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

/// Merge companion sources before deciding whether the directory describes their union.
struct Operation<'a> {
    kind: OperationKind,
    directory: &'a str,
    names: BTreeMap<String, EvidenceSite<'a>>,
    unrepresentable: BTreeMap<String, EvidenceSite<'a>>,
    incomplete: bool,
}

impl<'a> Operation<'a> {
    // boring:reason[50] OperationKind is a Copy discriminant retained by the operation.
    fn new(kind: OperationKind, directory: &'a str) -> Self {
        Self {
            kind,
            directory,
            // boring:reason[24] Keep one site per distinct relation for sorted signature comparison.
            names: BTreeMap::new(),
            // boring:reason[24] Keep one witness per ambiguous identifier for a separate diagnostic.
            unrepresentable: BTreeMap::new(),
            incomplete: false,
        }
    }

    // boring:reason[50] Move owned keys into the maps and copy the small site into each entry.
    fn observe(&mut self, result: Relations, evidence: EvidenceSite<'a>) {
        // A later use of the same relation may still need review.
        for name in result.names {
            // Prefer an unexplained use regardless of visitation order.
            self.names
                .entry(name)
                .and_modify(|known| *known = (*known).min(evidence))
                .or_insert(evidence);
        }
        // Ambiguous names have the same statement-local reason policy.
        for name in result.unrepresentable {
            // Preserve the first outstanding use in source order.
            self.unrepresentable
                .entry(name)
                .and_modify(|known| *known = (*known).min(evidence))
                .or_insert(evidence);
        }
        self.incomplete |= result.incomplete;
    }

    fn diagnostic(&self, full_scope: bool) -> Option<Mismatch<'a>> {
        // Describe only the direction checked in this directory.
        let kind = match self.kind {
            // Sources count for queries.
            OperationKind::Query => READ,
            // Targets count for mutations.
            OperationKind::Mutation => WRITE,
            // Auxiliary SQL has no signature contract.
            OperationKind::Other => return None,
        };
        // If a name itself contains a reserved separator, there is no unique
        // directory encoding. Ask for a decision without inventing escaping.
        if let Some(site) = self
            .unrepresentable
            .values()
            .copied()
            .min()
            .filter(|site| !site.explained)
        {
            // boring:reason[24] Join borrowed labels once for the outstanding ambiguous identifiers.
            let names = self
                .unrepresentable
                .iter()
                .filter_map(|entry| {
                    // Only name identifiers that still need a decision.
                    let site = entry.1;
                    (!site.explained).then_some(entry.0.as_str())
                })
                .collect::<Vec<_>>()
                .join(LIST);
            return Some(Mismatch {
                site,
                cause: format!(
                    "The {kind} relation name(s) {names} cannot be represented unambiguously with the directory separators '.' and '__'."
                ),
            });
        }
        // A statement without visible relations cannot establish a mismatch.
        if self.names.is_empty() {
            // Avoid inferring the target from the directory alone.
            return None;
        }
        // The operation map already owns unique names in signature order.
        let expected = self.names.keys().map(String::as_str);
        // Adjacent underscores can belong to either a relation name or the
        // separator. For a partial scan, only assert absence when no bounded
        // occurrence of that explicit name exists.
        // boring:reason[24] Reuse the missing subset for location selection and the partial report.
        let missing: Vec<_> = expected
            .clone()
            .filter(|name| !contains_relation(self.directory, name))
            .collect();
        // An explained ambiguous name still prevents an exact comparison.
        if full_scope && !self.incomplete && self.unrepresentable.is_empty() {
            // boring:reason[24] Join the sorted keys once for comparison and display.
            let signature = expected.collect::<Vec<_>>().join(SEPARATOR);
            // Exact equality also validates order and uniqueness.
            if self.directory == signature {
                // All visible sources agree with the declared signature.
                return None;
            }
            let site = self
                .missing_site(&missing)
                .or_else(|| self.names.values().copied().min())?;
            return Some(Mismatch {
                site,
                cause: format!(
                    "Directory {:?} differs from the visible {kind} relation signature {:?}.",
                    self.directory, signature
                ),
            });
        }
        // A restricted/incomplete scan can detect omitted observed relations
        // and noncanonical ordering, but cannot establish surplus entries.
        if !missing.is_empty() {
            // Anchor a partial mismatch to an observed missing relation.
            let site = self.missing_site(&missing)?;
            return Some(Mismatch {
                site,
                cause: format!(
                    "Directory {:?} omits visible {kind} relation(s) {}.",
                    self.directory,
                    missing.join(LIST)
                ),
            });
        }
        // A nonempty first component and strict growth rule out all empty components.
        let ordered = self.directory.contains(AMBIGUOUS)
            || !self.directory.is_empty()
                && !self.directory.starts_with(SEPARATOR)
                && self
                    .directory
                    .split(SEPARATOR)
                    .is_sorted_by(|left, right| left < right);
        // A partial scan can still disprove canonical ordering.
        if !ordered {
            // Point to evidence from this operation even when no names are missing.
            return Some(Mismatch {
                site: self.names.values().copied().min()?,
                cause: format!(
                    "Directory {:?} has empty, repeated or unsorted relation names.",
                    self.directory
                ),
            });
        }
        None
    }

    fn missing_site(&self, missing: &[&str]) -> Option<EvidenceSite<'a>> {
        missing
            .iter()
            .filter_map(|name| self.names.get(*name).copied())
            .min()
    }
}

fn contains_relation(directory: &str, name: &str) -> bool {
    // boring:reason[26] match_indices returns each byte offset paired with the matched UTF-8 slice.
    directory.match_indices(name).any(|(start, matched)| {
        // Both boundaries must be complete separators or string edges.
        let before = &directory[..start];
        let after = &directory[start + matched.len()..];
        (before.is_empty() || before.ends_with(SEPARATOR))
            && (after.is_empty() || after.starts_with(SEPARATOR))
    })
}

/// Retain the scan scope alongside all operation groups until reporting.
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
            // boring:reason[24] Group at most one entry per operation stem across both languages.
            operations: BTreeMap::new(),
        }
    }

    fn operation(&mut self, path: &'a Path) -> Option<&mut Operation<'a>> {
        // Skip path classification when the rule was not selected.
        if !self.active {
            // Do not retain groups for an inactive rule.
            return None;
        }
        // Limit checks to paths declaring an operation direction.
        let kind = operation_kind(path)?;
        // Auxiliary directories impose no naming contract.
        if kind == OperationKind::Other {
            // Only query and mutation groups contribute evidence.
            return None;
        }
        let directory = relation_directory(path)?;
        Some(
            self.operations
                .entry(path.with_extension(NO_EXTENSION))
                .or_insert_with(|| Operation::new(kind, directory)),
        )
    }

    pub(super) fn unknown(&mut self, path: &'a Path) {
        // Unknown SQL affects only the corresponding operation.
        if let Some(operation) = self.operation(path) {
            // Keep positive evidence but stop inferring surplus names.
            operation.incomplete = true;
        }
    }

    pub(super) fn observe(&mut self, site: &Site<'a, '_>, line: usize, statement: &Statement) {
        // Discard statements outside production operations.
        let Some(operation) = self.operation(site.path) else {
            // Avoid walking the SQL AST for unrelated files.
            return;
        };
        let result = relations::collect(operation.kind, statement);
        operation.observe(result, EvidenceSite::new(site, line));
    }

    // boring:reason[50] Consume the groups so each operation is reported exactly once.
    fn diagnostics(self) -> impl Iterator<Item = Mismatch<'a>> {
        let full_scope = self.full_scope;
        self.operations
            .into_values()
            .filter_map(move |operation| operation.diagnostic(full_scope))
            .filter(|Mismatch { site, .. }| !site.explained)
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn finish_relation_signatures(&mut self) {
        let operations = std::mem::replace(
            &mut self.relation_signatures,
            RelationSignatures::new(false, false),
        );
        let reasons = LineReasons::default();
        // Emit the chosen witness after both SQL and Rust files have contributed.
        for Mismatch {
            site: evidence,
            cause,
        } in operations.diagnostics()
        {
            // The statement reason was already checked at observation time.
            let site = Site {
                path: evidence.path,
                inline: None,
                reasons: &reasons,
            };
            self.report(&site, evidence.line, RULE, cause);
        }
    }
}
#[cfg(test)]
mod test_support_for_operation;
#[cfg(test)]
mod tests_for_contains_relation;
#[cfg(test)]
mod tests_for_diagnostic;
#[cfg(test)]
mod tests_for_diagnostics;
#[cfg(test)]
mod tests_for_evidence_site_new;
#[cfg(test)]
mod tests_for_finish_relation_signatures;
#[cfg(test)]
mod tests_for_missing_site;
#[cfg(test)]
mod tests_for_operation;
#[cfg(test)]
mod tests_for_operation_new;
#[cfg(test)]
mod tests_for_operation_observe;
#[cfg(test)]
mod tests_for_relation_signatures_new;
#[cfg(test)]
mod tests_for_relation_signatures_observe;
#[cfg(test)]
mod tests_for_unknown;

#[cfg(test)]
pub(super) fn verify_read_signature(sql: &str, expected: &[&str]) {
    relations::test_support_for_collect::verify(OperationKind::Query, sql, expected);
}
