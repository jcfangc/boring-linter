use super::test_support_for_review_source::count;
use super::*;
#[test]
fn tuple_struct_pattern_is_not_anonymous() {
    assert_eq!(count("fn f(){let Pair(a,b)=v;let (x,y)=w;}", TUPLE), 1);
}
proptest::proptest! {
    #[test]
    fn count_nested_anonymous_destructuring(n in 1..9usize){
        let pat="(".repeat(n)+"_"+&",)".repeat(n);
        assert_eq!(count(&format!("fn f(){{let {pat}=v;}}"),TUPLE),n);
    }
}
