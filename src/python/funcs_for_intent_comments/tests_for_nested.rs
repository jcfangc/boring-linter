use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "def run():\n    while ready:\n        # consume event\n        step()\n    else:\n        finish()";
const EXPECTED: &[usize] = &[6];

#[test]
fn loop_fallback_has_its_own_boundary() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn match_arms_are_independent(word in "item_[a-z]{1,9}") {
        let source = format!("def run():\n    # classify {word}\n    match item:\n        case 1:\n            # first {word}\n            return 1\n        case _:\n            return 2");
        verify(&source, &[8]);
    }
}
