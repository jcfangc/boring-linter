use super::test_support_for_review_source::count;
use super::*;
#[test]
fn decorator_default_and_body_are_visited() {
    assert_eq!(
        count(
            "@wrap([])\ndef f(a=set()):\n    return dict()",
            MATERIALIZATION
        ),
        3
    );
}
proptest::proptest! {
    #[test]
    fn decorators_do_not_hide_return_annotations(n in 0..8usize){
        let src=format!("{}def f() -> tuple[int, str]: pass","@fancy\n".repeat(n));
        assert_eq!(count(&src,TUPLE),1);
    }
}
