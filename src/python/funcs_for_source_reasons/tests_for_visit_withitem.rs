use super::test_support_for_review_source::count;
use super::*;
#[test]
fn context_target_can_destructure() {
    assert_eq!(count("with resource() as (x,y): pass", TUPLE), 1);
}
proptest::proptest! {
    #[test]
    fn each_manager_visits_its_expression(n in 1..9usize){
        let managers=vec!["resource([])";n].join(",");
        assert_eq!(count(&format!("with {managers}: pass"),MATERIALIZATION),n);
    }
}
