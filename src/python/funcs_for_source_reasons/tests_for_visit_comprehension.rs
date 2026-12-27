use super::test_support_for_review_source::count;
use super::*;
#[test]
fn lazy_generator_can_contain_eager_sources_and_filters() {
    assert_eq!(
        count("g=(x for x in list(xs) if set(x))", MATERIALIZATION),
        2
    );
}
proptest::proptest! {
    #[test]
    fn each_filter_visits_calls_once(n in 1..10usize){
        let src=format!("g=(x for x in xs{})"," if list(x)".repeat(n));
        assert_eq!(count(&src,MATERIALIZATION),n);
    }
}
