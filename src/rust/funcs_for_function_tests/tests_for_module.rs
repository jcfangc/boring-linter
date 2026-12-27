//! Resolution depends on the full set of sibling modules, independent of source order.
use super::{
    LineReasons, Review,
    test_support_for_review::{scope, tree},
};
const WRONG: &str = "fn f() {} mod tests_for_g {#[test] fn example(){}}";
#[test]
fn unrelated_test_cannot_cover_a_function() {
    let file = syn::parse_file(WRONG).unwrap();
    let snapshot = tree();
    let mut review = Review::fixture(&snapshot);
    review
        .module(&file.items, &scope(&LineReasons::default()))
        .unwrap();
    assert_eq!(review.findings.len(), 2);
    // boring:reason[51] The review contains both obligations after visiting all siblings.
}
proptest::proptest! {
    #[test]
    fn function_order_is_irrelevant(first in proptest::bool::ANY,enabled in proptest::bool::ANY) {
        let module=format!("#[cfg({enabled})] mod tests_for_f {{#[test] fn example(){{}}}}");
        let input=if first {format!("fn f() {{}} {module}")} else {format!("{module} fn f() {{}}")};
        let file=syn::parse_file(&input).unwrap();
        let snapshot=tree();
        let mut review=Review::fixture(&snapshot);
        review.module(&file.items,&scope(&LineReasons::default())).unwrap();
        assert_eq!(review.findings.len(),if enabled {1}else{2});
    }
}
