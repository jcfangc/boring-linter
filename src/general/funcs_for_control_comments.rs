//! Associate genuine standalone comments with control-flow sites.

use crate::general::has_intent_text;
use crate::{Diagnostic, Severity};
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) struct ControlComments<'a> {
    lines: Vec<&'a str>,
    comments: BTreeMap<usize, Option<&'a str>>,
    missing: Vec<(usize, &'static str)>,
}

fn explains_decision(token: &str) -> bool {
    let body = token
        .strip_prefix("//")
        .or_else(|| token.strip_prefix('#'))
        .unwrap_or_default()
        .trim();
    let explanation = body.strip_prefix("boring:reason[").map_or(body, |reason| {
        reason.split_once(']').map_or("", |(_, text)| text)
    });
    // Interpreter directives and placeholders occupy lines but supply no intent.
    !token.starts_with("#!")
        && !token.starts_with("//!")
        && !matches!(body, "noqa" | "fmt: off" | "fmt: on" | "type: ignore")
        && has_intent_text(explanation)
}

impl<'a> ControlComments<'a> {
    pub(crate) fn new(source: &'a str, comments: impl Iterator<Item = (usize, &'a str)>) -> Self {
        let lines: Vec<_> = source.lines().collect();
        // A trailing comment and comment-shaped string contents cannot document a new decision.
        let comments = comments
            .filter_map(|(line, token)| {
                let prefix = lines.get(line - 1)?.strip_suffix(token)?;
                prefix
                    .trim()
                    .is_empty()
                    .then_some((line, explains_decision(token).then_some(prefix)))
            })
            .collect();
        Self {
            lines,
            comments,
            missing: Vec::new(),
        }
    }

    pub(crate) fn inspect(
        &mut self,
        line: usize,
        kind: &'static str,
        alternative_open: Option<usize>,
    ) {
        let code = self.lines[line - 1];
        let indent = &code[..code.len() - code.trim_start().len()];
        // Each site consumes its own explanation, even when expressions share a line.
        let previous = (1..line)
            .rev()
            .map_while(|number| self.comments.get(&number).map(|prefix| (number, *prefix)))
            .find_map(|(number, prefix)| (prefix == Some(indent)).then_some(number));
        // A compact expression may have several sites and a matching stack of comments.
        if let Some(previous) = previous {
            self.comments.insert(previous, None);
            return;
        }
        // Rust commonly joins the closing brace and the alternative on one line.
        if let Some(open) = alternative_open
            && self
                .comments
                .get(&(open + 1))
                .copied()
                .flatten()
                .is_some_and(|prefix| prefix.starts_with(indent) && prefix.len() > indent.len())
        {
            self.comments.insert(open + 1, None);
            return;
        }
        self.missing.push((line, kind));
    }

    pub(crate) fn diagnostics<'p>(self, path: &'p Path) -> Vec<Diagnostic<'p>> {
        self.missing
            .into_iter()
            .map(|(line, kind)| Diagnostic {
                path,
                line,
                rule: "CONTROL_FLOW_INTENT_COMMENT",
                severity: Severity::Review,
                cause: format!("The {kind} has no adjacent explanation of its purpose."),
                remedy: "Add a standalone comment above this decision or loop explaining the invariant or consequence. A fallback can also start with a comment inside its block.",
                exemption_reason: None,
            })
            .collect()
    }
}
