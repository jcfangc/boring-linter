use std::path::Path;

use crate::{Diagnostic, Severity};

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
        remedy: "If the value has a named meaning, use a constant or an enum variant.",
        exemption_reason: None,
    }
}
