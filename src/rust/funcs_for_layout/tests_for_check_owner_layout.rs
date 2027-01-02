//! Keep the catalog group independent of owner and test selection.
use super::*;
const CART: &str = "type_cart.rs";
const HOST: &str = "lib.rs";
const MIXED: &str = "struct Cart; mod impls_for_cart {} #[cfg(test)] mod tests_for_cart {}";
const SINGLE_ROW: usize = 1;
#[test]
fn mixed_owners_contribute_only_the_selected_policy() {
    let rows = check_owner_layout(Path::new(CART), MIXED).unwrap();
    assert_eq!(rows.len(), SINGLE_ROW);
    assert_eq!(rows[0].rule, "RUST_IMPL_MODULE");
}
proptest::proptest! {
    #[test]
    fn filenames_do_not_grant_implementation_ownership(name in "[a-z]{1,10}"){
        let source=format!("mod impls_for_{name} {{}} #[cfg(test)] mod tests_for_{name} {{}}");
        let rows=check_owner_layout(Path::new(HOST),&source).unwrap();
        proptest::prop_assert_eq!(rows.len(),0);
    }
}
