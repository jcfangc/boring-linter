//! theme: nesting
//! Present one finding per source line in the same order for both languages.
use crate::{Diagnostic, Severity};
use std::path::Path;

const CODE: &str = "NESTING_DEPTH";
const REMEDY: &str =
    "Review whether the nested branch or loop can become a separately named function.";

pub(crate) fn nesting_diagnostics(
    path: &Path,
    // boring:reason[50] Consume the visitor's line buffer to sort and deduplicate in place.
    mut lines: Vec<usize>,
    limit: usize,
) -> Vec<Diagnostic<'_>> {
    lines.sort_unstable();
    lines.dedup();
    // boring:reason[24] The CLI merges full reports, bounded here by distinct offending source lines.
    lines
        .into_iter()
        .map(|line| Diagnostic {
            rule: CODE,
            path,
            line,
            severity: Severity::Review,
            cause: format!("Control flow exceeds the configured depth of {limit}."),
            remedy: REMEDY,
            exemption_reason: None,
        })
        .collect()
}
#[cfg(test)]
mod tests_for_nesting_diagnostics;
