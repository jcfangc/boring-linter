use super::test_support_for_review_source::count;
use super::*;
#[test]
fn closure_does_not_inherit_outer_loop() {
    assert_eq!(
        count(
            "fn f(){loop{let _=||{if b{}}; if stop{break;}}}",
            LOOP_BRANCH
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn a_loop_inside_a_closure_has_its_own_context(n in 0..8usize){
        let body="if x{break;}".repeat(n);
        assert_eq!(count(&format!("fn f(){{loop{{let _=||{{loop{{{body}}}}};}}}}"),LOOP_BRANCH),n);
    }
}
