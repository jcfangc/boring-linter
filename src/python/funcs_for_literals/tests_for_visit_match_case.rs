//! Pattern guard and body keep source order.
use super::test_support_for_review_literals::check;

#[test]
fn pattern_guard_and_body_keep_source_order() {
    const SOURCE: &str = "match data:\n    case 1 if valid(2):\n        emit(3)";
    const EXPECTED: &[usize] = &[2, 2, 3];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn unguarded_cases_visit_the_body(n in 0..10000u16) {
        check(&format!("match data:\n    case _:\n        emit({n})"), &[3]);
    }
}
