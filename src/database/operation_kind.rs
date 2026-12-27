//! Classify explicitly visible SQL for the database operation directory.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use sqlparser::ast::Statement;

use super::{
    Review, Site,
    operation_path::{OperationKind, operation_kind},
    sql_effect::{Effect, effect},
};

pub(super) use boring_linter::consts::OPERATION_KIND_RULE as RULE;

const NO_EXTENSION: &str = "";
const MISPLACED: &str = "This SQL operation is outside the query or mutation kind directory.";
const MISSING: &str =
    "This mutation operation has visible read SQL but no explicit write in its parsed SQL.";

/// The first read still requiring a decision after local reasons are applied.
struct ReadSite<'a> {
    path: &'a Path,
    line: usize,
}

/// Combine the evidence from companion SQL and Rust files.
#[derive(Default)]
struct Mutation<'a> {
    first_read: Option<ReadSite<'a>>,
    has_write: bool,
    unknown: bool,
}

/// Accumulate complete operations separately from statement-level checks.
pub(super) struct OperationKinds<'a> {
    full_scope: bool,
    mutations: BTreeMap<PathBuf, Mutation<'a>>,
}

impl OperationKinds<'_> {
    pub(super) fn new(full_scope: bool) -> Self {
        Self {
            full_scope,
            // boring:reason[24] Store one summary per mutation stem until all companions have been inspected.
            mutations: BTreeMap::new(),
        }
    }
}

impl<'a> OperationKinds<'a> {
    fn mutation(&mut self, path: &Path) -> Option<&mut Mutation<'a>> {
        // A staged or selected subset may omit a same-stem file containing a write.
        if !self.full_scope || operation_kind(path) != Some(OperationKind::Mutation) {
            // A subset cannot disprove a write.
            return None;
        }
        Some(
            self.mutations
                .entry(path.with_extension(NO_EXTENSION))
                .or_default(),
        )
    }

    pub(super) fn unknown(&mut self, path: &Path) {
        // A parse gap affects only its own mutation.
        if let Some(mutation) = self.mutation(path) {
            // Keep absence of evidence separate from a known read-only operation.
            mutation.unknown = true;
        }
    }

    fn observe(&mut self, site: &Site<'a, '_>, line: usize, effect: &Effect) {
        // Ignore incomplete selections and non-mutation paths.
        let Some(mutation) = self.mutation(site.path) else {
            // No aggregate is needed for this input.
            return;
        };
        // A confirmed write or a parse gap outweighs any number of reads.
        match effect {
            // Only an unexplained read can anchor the final warning.
            Effect::Read => {
                // Inline SQL inherits the source position of its Rust call.
                let line = site.inline.unwrap_or(line);
                // Apply the reason before selecting a witness so later reads remain visible.
                if !site.reasons.contains(line, RULE) {
                    // One location per operation suffices for a missing write.
                    mutation.first_read.get_or_insert(ReadSite {
                        path: site.path,
                        line,
                    });
                }
            }
            // A write satisfies the whole operation.
            Effect::Write(_) => mutation.has_write = true,
            // Unclassified SQL may contain the missing write.
            Effect::Unknown => mutation.unknown = true,
            // Transaction control does not establish data access.
            Effect::Neutral => {}
        }
    }

    // boring:reason[50] Consume the summaries to move their witnesses into the final diagnostic stream.
    fn missing_writes(self) -> impl Iterator<Item = ReadSite<'a>> {
        self.mutations
            .into_values()
            .filter(|mutation| !mutation.has_write && !mutation.unknown)
            .filter_map(|mutation| mutation.first_read)
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn operation_statement(
        &mut self,
        site: &Site<'a, '_>,
        line: usize,
        statement: &Statement,
    ) {
        // Skip the effect walk when rule 70 was not requested.
        if !self.enabled(RULE) {
            // Other SQL rules may still run on this statement.
            return;
        }
        // Ignore migrations and test mirrors.
        let Some(kind) = operation_kind(site.path) else {
            // No operation directory defines an expectation here.
            return;
        };
        let effect = effect(statement);
        // The directory defines whether the evidence is local or operation-wide.
        match kind {
            // Report each explicit write at its source.
            OperationKind::Query => {
                // Unknown SQL cannot prove a write.
                if let Effect::Write(operation) = effect {
                    // Name the actual operation for the reviewer.
                    self.report(
                        site,
                        line,
                        RULE,
                        format!(
                            "This query operation contains an explicit {operation} database write."
                        ),
                    );
                }
            }
            // Auxiliary directories may contain control statements only.
            OperationKind::Other => {
                // Classify only statements with proven data access.
                if matches!(effect, Effect::Read | Effect::Write(_)) {
                    // Either direction requires a dedicated directory.
                    self.report(site, line, RULE, MISPLACED.into());
                }
            }
            // The matching write may be in a companion file.
            OperationKind::Mutation => self.operation_kinds.observe(site, line, &effect),
        }
    }

    pub(super) fn finish_operation_kinds(&mut self) {
        let operations = std::mem::replace(&mut self.operation_kinds, OperationKinds::new(false));
        let reasons = boring_linter::general::LineReasons::default();
        // Report only after all companion files have contributed.
        for read in operations.missing_writes() {
            // The original read already passed its local reason check.
            let site = Site {
                path: read.path,
                inline: None,
                reasons: &reasons,
            };
            self.report(&site, read.line, RULE, MISSING.into());
        }
    }
}

#[cfg(test)]
mod test_support_for_operation_kinds;

#[cfg(test)]
mod tests_for_finish_operation_kinds;

#[cfg(test)]
mod tests_for_missing_writes;

#[cfg(test)]
mod tests_for_mutation;

#[cfg(test)]
mod tests_for_new;

#[cfg(test)]
mod tests_for_observe;

#[cfg(test)]
mod tests_for_operation_statement;

#[cfg(test)]
mod tests_for_unknown;
