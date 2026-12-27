//! Decisive facts dominate unresolved features in mixed predicates.
use super::{Evidence, predicate};
use syn::parse::Parser;
const ANY: &str = "any(feature = \"x\", test)";
const ALL: &str = "all(feature = \"x\", test)";
#[test]
fn unknowns_survive_only_if_they_can_change_the_result() {
    assert_eq!(predicate::<true>.parse_str(ANY).unwrap(), Evidence::Direct);
    assert_eq!(
        predicate::<false>.parse_str(ANY).unwrap(),
        Evidence::Unverified
    );
    assert_eq!(
        predicate::<true>.parse_str(ALL).unwrap(),
        Evidence::Unverified
    );
    assert_eq!(predicate::<false>.parse_str(ALL).unwrap(), Evidence::Absent);
}
proptest::proptest! {
    #[test]
    fn nested_negation_reverses_both_build_modes(depth in 0..15usize) {
        let input=format!("{}test{}","not(".repeat(depth),")".repeat(depth));
        assert_eq!(predicate::<true>.parse_str(&input).unwrap()==Evidence::Direct,depth%2==0);
        assert_eq!(predicate::<false>.parse_str(&input).unwrap()==Evidence::Absent,depth%2==0);
    }
}
