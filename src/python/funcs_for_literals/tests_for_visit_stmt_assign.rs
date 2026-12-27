//! Every chained target must be constant.
use super::test_support_for_review_literals::check;

#[test]
fn every_chained_target_must_be_constant() {
    const SOURCE: &str = "A = B = 1\nA = b = 2";
    const EXPECTED: &[usize] = &[2];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn local_uppercase_is_not_a_declaration(n in 0..10000u16) {
        check(&format!("LIMIT = {n}\ndef f():\n    LIMIT = {n}"), &[3]);
    }
}
