use std::num::NonZeroUsize;
use std::path::Path;

use crate::{Diagnostic, Severity};

const LF: char = '\n';
const SPACE: u8 = b' ';
const TAB: u8 = b'\t';
const EMPTY: usize = 0;
const UNIT: usize = 1;
const PLACEHOLDERS: [&str; 4] = ["TODO", "FIXME", "XXX", "TBD"];
const CAUSE: &str = "Candidate logic block has no explanatory comment at its boundary.";
const REMEDY: &str = "If this block has an independent purpose, add a comment explaining that purpose or the invariant it protects.";

// Independent boundaries and thresholds drive both language visitors.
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
    // The first and last fragments may contain code outside this gap.
    gap.split_once(LF)
        .and_then(|head| head.1.rsplit_once(LF))
        .is_some_and(|tail| tail.0.split(LF).any(|line| line.trim().is_empty()))
}

// boring:reason[50] NonZeroUsize is a Copy divisor that rules out zero width by construction.
pub(crate) fn indentation_level(prefix: &str, width: NonZeroUsize) -> Option<usize> {
    let mut spaces = EMPTY;
    let mut tabs = EMPTY;
    // Read the prefix once and stop at the first non-indentation byte.
    for byte in prefix.bytes() {
        // boring:reason[25] Each byte either contributes to one counter or invalidates the prefix.
        match byte {
            // Combine partial spaces before dividing by the configured width.
            SPACE => spaces += UNIT,
            // Each tab contributes a full level.
            TAB => tabs += UNIT,
            // Code before the token disqualifies this boundary.
            _ => return None,
        }
    }
    Some(tabs + spaces / width)
    // boring:reason[51] Both counters must span the complete prefix to determine its depth.
}

pub fn has_intent_text(text: &str) -> bool {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .any(|word| {
            // A placeholder alone cannot explain a decision.
            !PLACEHOLDERS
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
        cause: CAUSE.into(),
        remedy: REMEDY,
        exemption_reason: None,
    }
}
#[cfg(test)]
mod tests_for_has_blank_line;
#[cfg(test)]
mod tests_for_has_intent_text;
#[cfg(test)]
mod tests_for_indentation_level;
#[cfg(test)]
mod tests_for_intent_diagnostic;
