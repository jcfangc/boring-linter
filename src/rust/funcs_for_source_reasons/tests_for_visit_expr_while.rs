use super::test_support_for_review_source::count;
use super::*;
#[test]
fn top_level_condition_is_outside_while() {
    assert_eq!(
        count("fn f(){while (if b {true}else{false}){}}", LOOP_BRANCH),
        0
    );
}
proptest::proptest! {
    #[test]
    fn outer_loop_still_owns_inner_condition(outer in proptest::bool::ANY){
        let inner="while (if b {true}else{false}) {break;}";
        let body=if outer{format!("loop{{{inner}}}")}else{inner.into()};
        assert_eq!(count(&format!("fn f(){{{body}}}"),LOOP_BRANCH),usize::from(outer));
    }
}
