use super::test_support_for_review_source::count;
use super::*;
#[test]
fn unit_return_is_ignored() {
    assert_eq!(count("fn f(x:Option<(i32,u8)>)->(){}", TUPLE), 1);
}
proptest::proptest! {
    #[test]
    fn tuple_arity_does_not_multiply_type_findings(n in 0..12usize){
        let types="u32,".repeat(n);
        assert_eq!(count(&format!("type Payload=({types});"),TUPLE),usize::from(n!=0));
    }
}
