use super::test_support_for_review_source::count;
use super::*;
#[test]
fn namespace_is_part_of_the_builtin_spelling() {
    assert_eq!(
        count(
            "a=collections.deque()\nb=builtins.deque()\nc=other.list()",
            MATERIALIZATION
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn reject_indirect_module_chains(depth in 1..8usize){
        let src=format!("{}builtins.list(items)","app.".repeat(depth));
        assert_eq!(count(&src,MATERIALIZATION),0);
    }
}
