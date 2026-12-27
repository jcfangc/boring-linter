use super::test_support_for_review_source::count;
use super::*;
#[test]
fn builtin_tuple_annotations_are_not_multidimensional_indices() {
    assert_eq!(
        count(
            "a: builtins.tuple[int,str]\nb: custom.tuple[int,str]\nc = matrix[x,y]",
            TUPLE
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn type_arguments_do_not_add_extra_tuple_sites(n in 2..10usize){
        let src=format!("x: typing.Tuple[{}]","int,".repeat(n));
        assert_eq!(count(&src,TUPLE),1);
    }
}
