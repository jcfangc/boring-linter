//! Only literal doc values with visible text satisfy a declaration boundary.
use super::has_docs;
#[test]
fn computed_or_placeholder_docs_are_not_local_evidence() {
    let item: syn::ItemStruct = syn::parse_quote!(
        #[doc = include_str!("intro.md")]
        #[doc = "TODO"]
        struct Data;
    );
    assert!(!has_docs(&item.attrs));
}
proptest::proptest! {
    #[test]
    fn unrelated_attributes_do_not_supply_docs(word in "purpose[a-z]{0,8}",doc in proptest::bool::ANY){
        let name=if doc{"doc"}else{"other"};
        let item:syn::ItemStruct=syn::parse_str(&format!("#[{name} = \"{word}\"] struct Code;")).unwrap();
        proptest::prop_assert_eq!(has_docs(&item.attrs),doc);
    }
}
