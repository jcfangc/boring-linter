//! Formatted fields exclude static fragments.
use super::test_support_for_review_literals::check;

#[test]
fn formatted_fields_exclude_static_fragments() {
    const SOURCE: &str = "value = f'left {x+1} right {y+2}'";
    const EXPECTED: &[usize] = &[1, 1];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn nested_width_expressions_are_visited(n in 0..10000u16) {
        check(&format!("value = f'{{x:{{width+{n}}}}}'"), &[1]);
    }
}
