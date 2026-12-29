//! theme: file_operations
//! Share reporting across Rust and Python without treating a path as evidence of ownership.

pub mod python;
pub mod rust;

use crate::{Diagnostic, Severity, general::LineReasons};
use std::path::Path;

use crate::consts::{
    DEFAULT, DELETE_ERROR, MIXED_CREATE, OVERWRITE, REOPEN, Risk, TREE, WRITE_ERROR,
};

// One file shares a line index and an ordered report across all file checks.
struct Report<'a> {
    path: &'a Path,
    reasons: LineReasons,
    findings: Vec<Diagnostic<'a>>,
}

impl Report<'_> {
    // boring:reason[50] A risk is a Copy descriptor backed entirely by static catalog strings.
    fn record(&mut self, line: usize, risk: Risk) {
        let review = risk.number == REOPEN.number;
        // Only the path race heuristic accepts a local explanation.
        if review && self.reasons.contains(line, risk.number) {
            // A review can never authorize an independent destructive call.
            return;
        }
        // The same operation can violate several independent rules.
        let severity = if review {
            // A matching predicate alone cannot prove an exploitable race.
            Severity::Review
        // Direct violations cannot be waived through the local comment index.
        } else {
            // Retain hard failures even when another rule is explained.
            Severity::Error
        };
        self.findings.push(Diagnostic {
            path: self.path,
            line,
            rule: risk.code,
            severity,
            cause: risk.cause.into(),
            remedy: crate::rule_requirements::requirements(risk.number),
            exemption_reason: None,
        });
    }
}
#[cfg(test)]
mod tests_for_record;
