//! A conditional ignore can remove test evidence without removing production code.
use super::{Evidence, conditional_attributes};
use syn::parse::Parser;
const OPTIONAL: &str = "feature = \"slow\", ignore";
#[test]
fn unknown_ignore_guard_is_not_direct_test_evidence() {
    assert_eq!(
        conditional_attributes::<true>.parse_str(OPTIONAL).unwrap(),
        Evidence::Unverified
    );
    assert_eq!(
        conditional_attributes::<false>.parse_str(OPTIONAL).unwrap(),
        Evidence::Direct
    );
}
proptest::proptest! {
    #[test]
    fn nested_ignore_needs_both_guards(a in proptest::bool::ANY,b in proptest::bool::ANY) {
        let input=format!("{a}, allow(dead_code), cfg_attr({b}, ignore)");
        assert_eq!(conditional_attributes::<true>.parse_str(&input).unwrap()==Evidence::Absent,a&&b);
    }
}
