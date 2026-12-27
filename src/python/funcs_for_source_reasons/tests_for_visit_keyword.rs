use super::test_support_for_review_source::count;
use super::*;
#[test]
fn unpacked_keyword_values_are_visited() {
    assert_eq!(
        count("call(arg=list(xs), **dict(items))", MATERIALIZATION),
        2
    );
}
proptest::proptest! {
    #[test]
    fn named_keyword_order_does_not_drop_values(n in 1..9usize){
        let args=(0..n).map(|i|format!("v{i}=dict(),")).collect::<String>();
        assert_eq!(count(&format!("call({args})"),MATERIALIZATION),n);
    }
}
