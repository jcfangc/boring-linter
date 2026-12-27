use super::test_support_for_review_source::count;
use super::*;
#[test]
fn generator_and_unpacking_do_not_allocate() {
    assert_eq!(
        count(
            "a,b = (i for i in xs)\n[a,b]=xs\nx=[i for i in xs]",
            MATERIALIZATION
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn nested_displays_each_create_a_container(depth in 1..10usize){
        let src="[".repeat(depth)+"x"+&"]".repeat(depth);
        assert_eq!(count(&src,MATERIALIZATION),depth);
    }
}
