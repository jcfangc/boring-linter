//! Generator exp retains embedded literals.
use super::test_support_for_review_literals::check;

#[test]
fn generator_exp_retains_embedded_literals() {
    const SOURCE: &str = "values = (x for x in xs if x>2)";
    const EXPECTED: &[usize] = &[1];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn iteration_binding_does_not_escape(name in "Alias[a-z]{0,8}") {
        check(&format!("from typing import Final as {name}\nvalues = ({name} for {name} in xs)\nx: {name} = 1"), &[]);
    }
}
