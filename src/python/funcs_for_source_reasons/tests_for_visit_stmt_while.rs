use super::test_support_for_review_source::count;
use super::*;
#[test]
fn condition_and_else_are_outside_the_loop() {
    assert_eq!(
        count(
            "while a if b else c:\n    if x: break\nelse:\n    if y: pass",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn nested_while_does_not_duplicate_the_decision(depth in 1..6usize){
        let mut src="if x: break".to_owned();
        for _ in 0..depth{src=format!("while active:\n    {}",src.replace('\n',"\n    "));}
        assert_eq!(count(&src,LOOP_BRANCH),1);
    }
}
