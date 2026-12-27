//! theme: literals
//! Give both language visitors the same explanation for literals outside a named declaration.

use std::path::Path;

use crate::{Diagnostic, Severity};

const REMEDY: &str = "If the value has a named meaning, use a constant or an enum variant.";

pub(crate) fn literal_diagnostic<'a>(
    path: &'a Path,
    rule: &'static str,
    line: usize,
    kind: &str,
) -> Diagnostic<'a> {
    Diagnostic {
        rule,
        path,
        line,
        severity: Severity::Review,
        cause: format!("This {kind} literal is written directly in the logic."),
        remedy: REMEDY,
        exemption_reason: None,
    }
}
#[cfg(test)]
mod tests_for_literal_diagnostic;
