use super::test_support_for_review_source::count;
use super::*;
#[test]
fn let_else_counts_in_a_loop() {
    assert_eq!(
        count("fn f(){loop{let Some(x)=v else{break};}}", LOOP_BRANCH),
        1
    );
}
proptest::proptest! {
    #[test]
    fn ordinary_bindings_do_not_branch(n in 0..12usize){
        let locals="let _=x;".repeat(n);
        assert_eq!(count(&format!("fn f(){{loop{{{locals}}}}}"),LOOP_BRANCH),0);
    }
}
