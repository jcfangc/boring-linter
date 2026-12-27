use super::test_support_for_review_source::count;
use super::*;
#[test]
fn async_body_counts_ternary() {
    assert_eq!(
        count(
            "async def f():\n    async for x in it:\n        y=1 if x else 0",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn async_else_is_outside_the_iteration(n in 1..9usize){
        let src=format!("async def f():\n    async for x in it:\n        pass\n    else:\n{}","        if x: done()\n".repeat(n));
        assert_eq!(count(&src,LOOP_BRANCH),0);
    }
}
