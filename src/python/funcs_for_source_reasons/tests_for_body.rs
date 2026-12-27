use super::test_support_for_review_source::count;
use super::*;
#[test]
fn loop_state_does_not_leak_to_the_next_statement() {
    assert_eq!(
        count(
            "for i in xs:\n    if i: break\nif done: finish()",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn top_level_branches_after_a_loop_stay_outside(n in 0..10usize){
        let source=format!("while x:\n    pass\n{}", "if y: done()\n".repeat(n));
        assert_eq!(count(&source,LOOP_BRANCH),0);
    }
}
