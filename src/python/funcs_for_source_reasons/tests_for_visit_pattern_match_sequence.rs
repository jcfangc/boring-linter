use super::test_support_for_review_source::count;
use super::*;
#[test]
fn bracket_pattern_is_not_a_tuple() {
    assert_eq!(
        count(
            "match xs:\n    case [a,b]: pass\n    case (a,b): pass",
            TUPLE
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn nested_tuple_inside_list_keeps_its_location(depth in 1..7usize){
        let pat="[".repeat(depth)+"(a,b)"+&"]".repeat(depth);
        assert_eq!(count(&format!("match x:\n    case {pat}: pass"),TUPLE),1);
    }
}
