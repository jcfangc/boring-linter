//! Lambda defaults include keyword only values.
use super::test_support_for_review_literals::check;

#[test]
fn lambda_defaults_include_keyword_only_values() {
    const SOURCE: &str = "f = lambda x=1, *, y=2: x+y";
    const EXPECTED: &[usize] = &[1, 1];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn positional_only_defaults_are_visited_once(n in 0..10000u16) {
        check(&format!("f = lambda x={n}, /: x"), &[1]);
    }
}
