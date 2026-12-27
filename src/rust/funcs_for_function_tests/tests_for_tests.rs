//! A property macro and an ordinary unit declaration provide independent evidence.
use super::{Review, test_support_for_review::tree};
const PROP: &str = "proptest! { #[test] fn prop(n in 0..5) {} }";
#[test]
fn macro_does_not_also_satisfy_the_unit_requirement() {
    let file = syn::parse_file(PROP).unwrap();
    let result = Review::fixture(&tree()).tests(&file.items);
    assert!(result.property && !result.unit);
}
proptest::proptest! {
    #[test]
    fn gates_apply_independently(unit in proptest::bool::ANY,property in proptest::bool::ANY) {
        let input=format!("#[cfg({unit})] #[test] fn example() {{}} #[cfg({property})] {PROP}");
        let file=syn::parse_file(&input).unwrap();
        let found=Review::fixture(&tree()).tests(&file.items);
        assert_eq!(found.unit,unit);
        assert_eq!(found.property,property);
    }
}
