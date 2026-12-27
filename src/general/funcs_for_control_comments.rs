//! theme: control_comments
//! Associate genuine standalone comments with control-flow sites.

use super::funcs_for_comment_intent::{explanation, python_explanation};
use crate::general::has_intent_text;
use crate::{Diagnostic, Severity};
use std::collections::BTreeMap;
use std::path::Path;

const FIRST: usize = 1;
const PYTHON: char = '#';
const RUST: &str = "//";
const INNER: &str = "//!";
const SHEBANG: &str = "#!";
const DIRECTIVES: [&str; 4] = ["noqa", "fmt: off", "fmt: on", "type: ignore"];
const RULE: &str = "CONTROL_FLOW_INTENT_COMMENT";
const REMEDY: &str = "Add a standalone comment above this decision or loop explaining the invariant or consequence. A fallback can also start with a comment inside its block.";

/// Preserve the specific decision when multiple controls occupy a single line.
struct Missing {
    line: usize,
    kind: &'static str,
}

/// Each comment supplies evidence at most once, but consumed lines remain adjacent.
pub(crate) struct ControlComments<'a> {
    lines: Vec<&'a str>,
    comments: BTreeMap<usize, Option<&'a str>>,
    missing: Vec<Missing>,
}

fn explains_decision(token: &str, first: &str, line: usize) -> bool {
    // Keep interpreter directives out of explanations even in embedded scripts.
    if token.starts_with(SHEBANG) || token.starts_with(INNER) {
        // Inner module documentation is also outside the decision scope.
        return false;
    }
    // Use the same Python metadata policy at declarations and branches.
    if let Some(body) = token.strip_prefix(PYTHON) {
        // Preserve the source position for encoding cookies.
        return python_explanation(first, line, body);
    }
    let body = token.strip_prefix(RUST).unwrap_or_default().trim();
    !DIRECTIVES.contains(&body) && has_intent_text(explanation(body))
}

impl<'a> ControlComments<'a> {
    // boring:reason[26] Language lexers expose comment positions paired with their source slices.
    // boring:reason[50] Consume the single-pass comment iterator to build the line index.
    pub(crate) fn new(source: &'a str, comments: impl Iterator<Item = (usize, &'a str)>) -> Self {
        // boring:reason[24] Index one borrowed slice per line for random lookups during AST traversal.
        let lines: Vec<_> = source.lines().collect();
        let first = lines.first().copied().unwrap_or_default();
        // boring:reason[24] Keep one entry per standalone comment to track consumption across decisions.
        let comments = comments
            .filter_map(|entry| {
                // A suffix check rejects tokens that do not end the physical line.
                let line = entry.0;
                let token = entry.1;
                let prefix = lines.get(line.checked_sub(FIRST)?)?.strip_suffix(token)?;
                let credit = explains_decision(token, first, line).then_some(prefix);
                // boring:reason[26] BTreeMap collection requires a line key paired with its remaining credit.
                prefix.trim().is_empty().then_some((line, credit))
            })
            .collect();
        Self {
            lines,
            comments,
            // boring:reason[24] Defer diagnostic allocation until traversal finishes, at most one per site.
            missing: Vec::new(),
        }
    }

    pub(crate) fn inspect(
        &mut self,
        line: usize,
        kind: &'static str,
        // boring:reason[50] Optional opening line is a Copy coordinate used only for fallback lookup.
        alternative_open: Option<usize>,
    ) {
        let code = self.lines[line - FIRST];
        let indent = &code[..code.len() - code.trim_start().len()];
        // Stop at the first non-comment, including a blank line.
        let previous = (FIRST..line)
            .rev()
            .take_while(|number| self.comments.contains_key(number))
            .find(|number| self.comments.get(number).copied().flatten() == Some(indent));
        // A compact expression may have several sites and a matching stack of comments.
        if let Some(previous) = previous {
            // Leave a marker to keep older credits reachable.
            self.comments.insert(previous, None);
            return;
        }
        // Rust commonly joins the closing brace and the alternative on one line.
        if let Some(open) = alternative_open
            && self
                .comments
                .get(&(open + FIRST))
                .copied()
                .flatten()
                .is_some_and(|prefix| prefix.starts_with(indent) && prefix.len() > indent.len())
        {
            // An explanation inside the fallback cannot also justify a nested branch.
            self.comments.insert(open + FIRST, None);
            return;
        }
        self.missing.push(Missing { line, kind });
    }

    // boring:reason[50] Move the pending sites out of the completed scan exactly once.
    pub(crate) fn diagnostics<'p>(self, path: &'p Path) -> Vec<Diagnostic<'p>> {
        // boring:reason[24] The check API returns one diagnostic for every unmatched decision.
        self.missing
            .into_iter()
            .map(|Missing { line, kind }| Diagnostic {
                path,
                line,
                rule: RULE,
                severity: Severity::Review,
                cause: format!("The {kind} has no adjacent explanation of its purpose."),
                remedy: REMEDY,
                exemption_reason: None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests_for_diagnostics;

#[cfg(test)]
mod tests_for_explains_decision;

#[cfg(test)]
mod tests_for_inspect;

#[cfg(test)]
mod tests_for_new;
