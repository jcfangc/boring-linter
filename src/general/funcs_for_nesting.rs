use std::path::Path;

use crate::{Diagnostic, Severity};

pub(crate) fn nesting_diagnostic(path: &Path, line: usize, limit: usize) -> Diagnostic<'_> {
    Diagnostic {
        rule: "NESTING_DEPTH",
        path,
        line,
        severity: Severity::Review,
        cause: format!("Control flow exceeds the configured depth of {limit}."),
        remedy: "Review whether the nested branch or loop can become a separately named function.",
        exemption_reason: None,
    }
}
