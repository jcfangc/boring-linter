use super::test_support_for_review_source::count;
use super::*;
#[test]
fn tuple_loop_target_is_anonymous() {
    assert_eq!(count("for a,b in xs: pass", TUPLE), 1);
}
proptest::proptest! {
    #[test]
    fn binding_lists_do_not_become_tuple_targets(n in 1..8usize){
        let names=(0..n).map(|i|format!("v{i}")).collect::<Vec<_>>().join(",");
        assert_eq!(count(&format!("for [{names}] in xs: pass"),TUPLE),0);
    }
}
