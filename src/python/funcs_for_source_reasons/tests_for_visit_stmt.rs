use super::test_support_for_review_source::count;
use super::*;
#[test]
fn match_is_one_decision_inside_a_loop() {
    assert_eq!(
        count(
            "for x in xs:\n    match x:\n        case 0: pass\n        case _: pass",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn sibling_decisions_all_count(n in 1..10usize){
        let src=format!("while active:\n{}","    if stop: break\n".repeat(n));
        assert_eq!(count(&src,LOOP_BRANCH),n);
    }
}
