//! Lambda rebinding does not escape.
use super::test_support_for_review_literals::check;

#[test]
fn lambda_rebinding_does_not_escape() {
    const SOURCE: &str = "from typing import Final\nf = lambda: (Final := object)\nx: Final = 2";
    const EXPECTED: &[usize] = &[];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn comprehension_targets_stay_local(name in "Alias[a-z]{0,8}") {
        check(&format!("from typing import Final as {name}\ny = [{name} for {name} in items]\nx: {name} = 1"), &[]);
    }
}
