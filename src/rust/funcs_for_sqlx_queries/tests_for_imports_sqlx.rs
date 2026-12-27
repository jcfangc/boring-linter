//! Import roots are distinct from similarly named nested components.
use super::imports_sqlx;
#[test]
fn group_can_contain_an_explicit_renamed_root() {
    let item: syn::ItemUse = syn::parse_quote!(
        use {other::Item, sqlx as db};
    );
    assert!(imports_sqlx(&item.tree));
}
proptest::proptest! {
    #[test]
    fn nested_name_is_not_a_crate(root in "sqlx|other|crate") {
        let item:syn::ItemUse=syn::parse_str(&format!("use {root}::{{sqlx,Row}};")).unwrap();
        assert_eq!(imports_sqlx(&item.tree),root=="sqlx");
    }
}
