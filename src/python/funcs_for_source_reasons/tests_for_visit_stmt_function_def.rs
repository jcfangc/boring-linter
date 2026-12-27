use super::test_support_for_review_source::count;
use super::*;
#[test]
fn default_expression_but_not_function_body_inherits_loop() {
    assert_eq!(
        count(
            "while ok:\n    def nested(x=1 if flag else 2):\n        if x: print(x)",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn function_body_cannot_borrow_outer_loop_state(n in 1..9usize){
        let src=format!("for x in xs:\n    def f():\n{}","        if x: done()\n".repeat(n));
        assert_eq!(count(&src,LOOP_BRANCH),0);
    }
}
