//! Duplicate child claims are ambiguous regardless of their order.
use super::{
    LineReasons, Review,
    test_support_for_review::{scope, tree},
};
#[test]
fn test_support_does_not_add_production_obligations() {
    let snapshot = tree();
    let mut review = Review::fixture(&snapshot);
    review
        .child(
            &syn::parse_quote!(
                mod test_support_for_f {
                    fn helper() {}
                }
            ),
            &scope(&LineReasons::default()),
            &mut Default::default(),
        )
        .unwrap();
    assert!(review.findings.is_empty());
    // boring:reason[51] The post-visit result must contain no helper obligations.
}
proptest::proptest! {
    #[test]
    fn duplicate_names_invalidate_all_claims(count in 1..6usize) {
        let snapshot=tree();
        let mut review=Review::fixture(&snapshot);
        let mut tests=Default::default();
        let module=syn::parse_quote!(mod tests_for_f {#[test] fn example(){}});
        for _ in 0..count { review.child(&module,&scope(&LineReasons::default()),&mut tests).unwrap(); }
        assert_eq!(tests["tests_for_f"].unit,count==1);
    }
}
