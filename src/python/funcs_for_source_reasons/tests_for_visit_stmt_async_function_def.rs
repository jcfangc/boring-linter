use super::test_support_for_review_source::count;
use super::*;
#[test]
fn async_def_starts_its_own_scope() {
    assert_eq!(
        count(
            "while ok:\n    async def nested():\n        if x: pass\n    if stop: break",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn async_defaults_are_definition_time_expressions(n in 1..8usize){
        let args=(0..n).map(|i|format!("arg{i}=list(),")).collect::<String>();
        assert_eq!(count(&format!("async def f({args}): pass"),MATERIALIZATION),n);
    }
}
