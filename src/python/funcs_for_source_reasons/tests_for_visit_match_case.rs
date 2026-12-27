use super::test_support_for_review_source::count;
use super::*;
#[test]
fn guard_and_body_are_independent() {
    assert_eq!(
        count(
            "match item:\n    case x if list(x): y = dict()",
            MATERIALIZATION
        ),
        2
    );
}
proptest::proptest! {
    #[test]
    fn guarded_cases_keep_their_bodies(n in 1..8usize){
        let arms=(0..n).map(|i|format!("    case {i}: f([])\n")).collect::<String>();
        assert_eq!(count(&format!("match item:\n{arms}"),MATERIALIZATION),n);
    }
}
