//! Build already verified records to isolate matching from fingerprint validation.
use super::*;
use crate::rules::ExemptionScope;

pub(super) const NUMBER: u16 = 22;
const CODE: &str = "RUST_MAGIC_LITERAL";
const LINE: usize = 1;
const REMEDY: &str = "Name the literal.";

// boring:reason[50] The record takes ownership of the supplied scope and its path.
pub(super) fn record(number: u16, scope: ExemptionScope, reason: &str) -> Exemption {
    Exemption {
        number,
        scope,
        fingerprint: String::default(),
        inputs: Default::default(),
        reason: reason.into(),
    }
}

pub(super) fn finding(path: &Path) -> Diagnostic<'_> {
    Diagnostic {
        rule: CODE,
        path,
        line: LINE,
        severity: Severity::Review,
        cause: String::default(),
        remedy: REMEDY,
        exemption_reason: None,
    }
}
