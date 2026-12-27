//! Build independent lock rows without obtaining a current approval from the catalog.
use super::{Exemption, ExemptionScope};

const REASON: &str = "A project-level choice";
const DIGIT: &str = "a";
const LENGTH: usize = 64;

pub(super) fn entry(number: u16) -> Exemption {
    Exemption {
        number,
        scope: ExemptionScope::Repository,
        reason: REASON.into(),
        fingerprint: DIGIT.repeat(LENGTH),
        inputs: Default::default(),
    }
}
