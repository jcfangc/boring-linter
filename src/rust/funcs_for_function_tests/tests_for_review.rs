//! Test evidence is useful only for a unique, reachable production function.
use super::{
    Evidence, LineReasons, Review,
    declarations::functions,
    test_support_for_review::{scope, tree},
};
const COMMENT_LINE: usize = 1;
const FUNCTION: &str = "fn f() {}";
#[test]
fn unit_reason_leaves_the_property_obligation_open() {
    let source = concat!(
        "// boring:reason[94] Covered by integration tests.\n",
        "fn f() {}"
    );
    let reasons = LineReasons::new(source, std::iter::once(COMMENT_LINE));
    let file = syn::parse_file(source).unwrap();
    let snapshot = tree();
    let mut review = Review::fixture(&snapshot);
    review.review(
        &scope(&reasons),
        functions(&file.items).first().unwrap(),
        &Evidence::default(),
    );
    assert_eq!(review.findings.len(), 1);
    assert_eq!(review.findings[0].rule, "RUST_FUNCTION_PROPERTY_TEST");
    // boring:reason[51] Both the count and rule code come from the same completed review.
}
proptest::proptest! {
    #[test]
    fn coverage_requires_both_visibility_and_uniqueness(unique in proptest::bool::ANY,wired in proptest::bool::ANY,unit in proptest::bool::ANY,property in proptest::bool::ANY) {
        let file=syn::parse_file(FUNCTION).unwrap();
        let mut f=functions(&file.items).pop().unwrap();
        f.unique=unique;
        f.wired=wired;
        let snapshot=tree();
        let mut review=Review::fixture(&snapshot);
        review.review(&scope(&LineReasons::default()),&f,&Evidence{unit,property});
        let accepted=if wired && unique {usize::from(unit)+usize::from(property)}else{0};
        assert_eq!(review.findings.len(),2-accepted);
    }
}
