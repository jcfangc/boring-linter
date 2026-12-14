use std::collections::BTreeMap;
use std::path::Path;

use crate::{Diagnostic, Severity};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SourceReview {
    Loops,
    Tuples,
}

pub(crate) const MATERIALIZATION: &str = "MATERIALIZATION_REVIEW";
pub(crate) const LOOP_BRANCH: &str = "LOOP_BRANCH_REVIEW";
pub(crate) const TUPLE: &str = "ANONYMOUS_TUPLE";

pub(crate) fn finding<'a>(path: &'a Path, line: usize, rule: &'static str) -> Diagnostic<'a> {
    let (cause, remedy) = match rule {
        MATERIALIZATION => (
            "This expression can materialize data.",
            "Prefer streaming or explain why buffering is needed and what bounds it.",
        ),
        LOOP_BRANCH => (
            "This branch is inside a loop body.",
            "Move loop-invariant branches out of the loop or explain why this branch is needed per iteration.",
        ),
        _ => (
            "This source uses an anonymous tuple.",
            "Use a named type or explain the required tuple contract.",
        ),
    };
    Diagnostic {
        rule,
        path,
        line,
        severity: Severity::Review,
        cause: cause.into(),
        remedy,
        exemption_reason: None,
    }
}

pub(crate) fn apply_reasons<'a>(
    source: &str,
    comments: impl IntoIterator<Item = (usize, &'a str)>,
    findings: &mut Vec<Diagnostic<'_>>,
) {
    let lines: Vec<_> = source.lines().collect();
    let mut reasons = BTreeMap::new();
    for (line, comment) in comments {
        let Some(source_line) = lines.get(line - 1) else {
            continue;
        };
        if !source_line.trim_start().starts_with(comment) {
            continue;
        }
        if let Some((number, reason)) = comment
            .strip_prefix("//")
            .or_else(|| comment.strip_prefix('#'))
            .unwrap_or("")
            .trim_start()
            .strip_prefix("boring:reason[")
            .and_then(|value| value.split_once(']'))
            && reason.starts_with(char::is_whitespace)
            && reason.chars().any(|c| {
                c.is_alphanumeric()
                    && !matches!(c, '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}')
            })
        {
            reasons.insert(line, (number, indentation(source_line)));
        }
    }
    findings.retain(|finding| {
        let number = match finding.rule {
            MATERIALIZATION => "24",
            LOOP_BRANCH => "25",
            TUPLE => "26",
            _ => return true,
        };
        let indent = indentation(lines[finding.line - 1]);
        !(1..finding.line)
            .rev()
            .map_while(|line| reasons.get(&line))
            .any(|&(candidate, comment_indent)| candidate == number && comment_indent == indent)
    });
}

fn indentation(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}
