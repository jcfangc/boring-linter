//! theme: source_reasons
//! Define the review vocabulary and associate numbered reasons with the corresponding source sites.

use std::path::Path;

use super::LineReasons;
use crate::{Diagnostic, Severity};

// Choose one family of visitors per syntax pass.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SourceReview {
    Loops,
    Tuples,
    BorrowParameters,
}

pub(crate) use crate::consts::{BORROW_PARAMETER, LOOP_BRANCH, MATERIALIZATION, TUPLE};

// Each source rule carries both its message and the number accepted in comments.
struct Policy {
    number: u16,
    cause: &'static str,
    remedy: &'static str,
}
const BORROW: Policy = Policy {
    number: 50,
    cause: "This parameter is declared by value.",
    remedy: "Prefer a reference unless the parameter type implements Copy. Review the type and explain intentional by-value passing with boring:reason[50].",
};
const MATERIALIZE: Policy = Policy {
    number: 24,
    cause: "This expression can materialize data.",
    remedy: "Use lazy iteration by default. Explain why materialization is necessary (such as global sorting, deduplication, or repeated buffer reuse), how the buffer is used, and what limits memory growth with boring:reason[24].",
};
const BRANCH: Policy = Policy {
    number: 25,
    cause: "This branch is inside a loop body.",
    remedy: "Move loop-invariant branches out of the loop or explain why this branch is needed per iteration.",
};
const ANONYMOUS: Policy = Policy {
    number: 26,
    cause: "This source uses an anonymous tuple.",
    remedy: "Use a named type or explain the required tuple contract.",
};
fn policy(rule: &str) -> Option<&'static Policy> {
    // Never let a new diagnostic inherit another rule's local approval.
    match rule {
        // Ownership can be intentional even without a reference.
        BORROW_PARAMETER => Some(&BORROW),
        // Materializing a stream requires bounded storage.
        MATERIALIZATION => Some(&MATERIALIZE),
        // Per-iteration conditions are independent of allocation decisions.
        LOOP_BRANCH => Some(&BRANCH),
        // External tuple contracts may preclude a named type.
        TUPLE => Some(&ANONYMOUS),
        // Keep unrecognized findings visible.
        _ => None,
    }
}

pub(crate) fn finding<'a>(path: &'a Path, line: usize, rule: &'static str) -> Diagnostic<'a> {
    let policy = policy(rule).expect(UNKNOWN);
    Diagnostic {
        rule,
        path,
        line,
        severity: Severity::Review,
        cause: policy.cause.into(),
        remedy: policy.remedy,
        exemption_reason: None,
    }
}
const UNKNOWN: &str = "unregistered source review rule";

pub(crate) fn apply_reasons(
    source: &str,
    // boring:reason[50] Consume the lexer positions once to build the index for this file.
    comments: impl Iterator<Item = usize>,
    findings: &mut Vec<Diagnostic<'_>>,
) {
    // Avoid lexing a second time for files with no candidate sites.
    if findings.is_empty() {
        // The empty report cannot contain an approval.
        return;
    }
    let reasons = LineReasons::new(source, comments);
    findings.retain(|item| {
        // Keep unrelated rules even when they share the same line.
        policy(item.rule).is_none_or(|policy| !reasons.contains(item.line, policy.number))
    });
}

#[cfg(test)]
mod tests_for_apply_reasons;
#[cfg(test)]
mod tests_for_finding;
#[cfg(test)]
mod tests_for_policy;
