//! Iterable and all filters are visited.
use super::test_support_for_review_literals::check;

#[test]
fn iterable_and_all_filters_are_visited() {
    const SOURCE: &str = "x = [v for v in range(5) if v>1 if v<4]";
    const EXPECTED: &[usize] = &[1, 1, 1];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn nested_generators_each_visit_their_iterable(n in 0..10000u16) {
        check(&format!("x = [i for i in range({n}) for j in range({n})]"), &[1,1]);
    }
}
