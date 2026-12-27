//! Context target shadows a qualifier.
use super::test_support_for_review_literals::check;

#[test]
fn context_target_shadows_a_qualifier() {
    const SOURCE: &str = "from typing import Final\nwith resource(1) as Final:\n    x: Final = 2";
    const EXPECTED: &[usize] = &[2, 3];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn contexts_without_targets_still_execute(n in 0..10000u16) {
        check(&format!("with open({n}): pass"), &[1]);
    }
}
