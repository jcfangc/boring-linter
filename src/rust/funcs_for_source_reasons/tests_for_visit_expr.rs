use super::test_support_for_review_source::count;
use super::*;
#[test]
fn unit_and_grouped_value_do_not_count() {
    assert_eq!(count("fn f(){let x=(1);let y=();let z=(1,);}", TUPLE), 1);
}
proptest::proptest! {
    #[test]
    fn nested_tuple_expressions_own_each_site(n in 1..8usize){
        let value="(".repeat(n)+"x"+&",)".repeat(n);
        assert_eq!(count(&format!("fn f(){{let _={value};}}"),TUPLE),n);
    }
}
