//! Reasons need visible text and digests need the canonical lower-case spelling.
use super::{Exemption, test_support_for_exemption::entry, validate};
const RULE: u16 = 1;
const INVISIBLE: &str = " \u{3164}\u{ffa0}\u{200b}";
#[test]
fn reject_blank_letters() {
    let row = Exemption {
        reason: INVISIBLE.into(),
        ..entry(RULE)
    };
    assert!(validate(&row).is_err());
}
proptest::proptest! {
    #[test]
    fn require_lowercase_sha256_shape(size in 0..90usize,upper in proptest::bool::ANY){
        let digit=if upper {"A"}else{"a"};
        let row=Exemption{fingerprint:digit.repeat(size),..entry(RULE)};
        proptest::prop_assert_eq!(validate(&row).is_ok(),size==64 && !upper);
    }
}
