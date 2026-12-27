//! Child modules are indexed separately by the Cargo traversal.
use super::{Functions, Visit};
#[test]
fn external_module_does_not_add_a_parent_claim() {
    let mut scan = Functions::default();
    scan.visit_item_mod(&syn::parse_quote!(
        mod child;
    ));
    assert!(scan.declarations.is_empty());
    // boring:reason[51] The empty result verifies the module did not mutate the parent namespace.
}
proptest::proptest! {
    #[test]
    fn inline_siblings_do_not_change_the_existing_claim(count in 1..10usize) {
        let mut scan=Functions::default();
        scan.visit_item_fn(&syn::parse_quote!(fn parent() {}));
        let children=(0..count).map(|i|format!("fn child_{i}() {{}}")).collect::<String>();
        scan.visit_item_mod(&syn::parse_str(&format!("mod child {{ {children} }}")).unwrap());
        assert_eq!(scan.declarations.len(),1);
        assert_eq!(scan.declarations[0].name,"parent");
    }
}
