use std::num::NonZeroUsize;
use std::path::Path;

use crate::{Diagnostic, Severity};

#[derive(Clone)]
pub struct IntentBoundaries {
    pub blank_line: bool,
    pub brace: bool,
    pub indentation: bool,
    pub keywords: Vec<String>,
    pub brace_depth: NonZeroUsize,
    pub indent_depth: NonZeroUsize,
    pub indent_width: NonZeroUsize,
}

pub(crate) fn has_blank_line(gap: &str) -> bool {
    gap.split_once('\n')
        .and_then(|(_, rest)| rest.rsplit_once('\n'))
        .is_some_and(|(whole_lines, _)| whole_lines.split('\n').any(|line| line.trim().is_empty()))
}

pub(crate) fn indentation_level(prefix: &str, width: NonZeroUsize) -> Option<usize> {
    let mut spaces = 0;
    let mut tabs = 0;
    for byte in prefix.bytes() {
        match byte {
            b' ' => spaces += 1,
            b'\t' => tabs += 1,
            _ => return None,
        }
    }
    Some(tabs + spaces / width)
}

pub(crate) fn has_intent_text(text: &str) -> bool {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .any(|word| {
            !["TODO", "FIXME", "XXX", "TBD"]
                .iter()
                .any(|marker| word.eq_ignore_ascii_case(marker))
        })
}

pub(crate) fn intent_diagnostic<'a>(
    path: &'a Path,
    line: usize,
    rule: &'static str,
) -> Diagnostic<'a> {
    Diagnostic {
        rule,
        path,
        line,
        severity: Severity::Review,
        cause: "Candidate logic block has no explanatory comment at its boundary.".into(),
        remedy: "If this block has an independent purpose, add a comment explaining that purpose or the invariant it protects.",
        exemption_reason: None,
    }
}
