use super::test_support_for_review_source::count;
use super::*;
#[test]
fn local_function_owns_its_decisions() {
    assert_eq!(
        count("fn f(){loop{fn g(){if b{}} if b{break;}}}", LOOP_BRANCH),
        1
    );
}
proptest::proptest! {
    #[test]
    fn nested_items_do_not_erase_enclosing_state(n in 0..8usize){
        let locals=(0..n).map(|i|format!("fn local_{i}(){{if b{{}}}}")).collect::<String>();
        assert_eq!(count(&format!("fn f(){{loop{{{locals} if y{{}}}}}}"),LOOP_BRANCH),1);
    }
}
