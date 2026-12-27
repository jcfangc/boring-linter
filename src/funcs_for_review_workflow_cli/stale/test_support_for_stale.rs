//! Construct the historical evidence independently from the diagnostic path.
use super::*;
use crate::rules::ExemptionScope;
const REASON: &str = "The nesting isolates a temporary mutation.";

pub(super) fn historical(number: u16, evidence: &BTreeMap<String, String>) -> Exemption {
    let digest = fingerprint(
        evidence
            .iter()
            .flat_map(|entry| [entry.0.as_str(), entry.1.as_str()]),
    );
    let scope = ExemptionScope::Repository;
    let scope_fields = scope.parts();
    Exemption {
        number,
        scope: ExemptionScope::Repository,
        fingerprint: fingerprint([
            &digest,
            scope_fields.kind,
            scope_fields.path.to_str().unwrap(),
        ]),
        inputs: evidence.clone(),
        reason: REASON.into(),
    }
}
