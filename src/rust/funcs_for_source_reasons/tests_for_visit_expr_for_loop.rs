use super::test_support_for_review_source::count;
use super::*;
#[test]
fn iterable_is_outside_the_body() {
    assert_eq!(
        count(
            "fn f(){for x in if b {xs}else{ys}{if x {break;}}}",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn restore_after_for(n in 0..9usize){
        let decisions="if x {continue;}".repeat(n);
        assert_eq!(count(&format!("fn f(){{for x in xs{{{decisions}}} if y{{}}}}"),LOOP_BRANCH),n);
    }
}
