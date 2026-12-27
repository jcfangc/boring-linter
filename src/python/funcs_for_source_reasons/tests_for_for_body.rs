use super::test_support_for_review_source::count;
use super::*;
#[test]
fn iterator_and_else_are_outside_the_body() {
    assert_eq!(
        count(
            "for x in (a if b else c):\n    if x: break\nelse:\n    if d: done()",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn nested_else_belongs_to_outer_loop_only(outer in proptest::bool::ANY){
        let inner="for i in xs:\n    pass\nelse:\n    if i: f()";
        let src=if outer{format!("while active:\n    {}",inner.replace('\n',"\n    "))}else{inner.into()};
        assert_eq!(count(&src,LOOP_BRANCH),usize::from(outer));
    }
}
