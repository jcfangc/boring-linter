use super::test_support_for_review_source::count;
use super::*;
#[test]
fn lambda_body_is_deferred_but_defaults_are_eager() {
    assert_eq!(
        count(
            "for x in xs:\n    f=lambda v=x if flag else y: x if v else y",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn restore_context_after_lambda(n in 0..9usize){
        let src=format!("for x in xs:\n{}    if x: break","    f=lambda: x if y else z\n".repeat(n));
        assert_eq!(count(&src,LOOP_BRANCH),1);
    }
}
