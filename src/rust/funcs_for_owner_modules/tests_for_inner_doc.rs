//! Only literal inner doc fields describe the grouping module.
use super::*;

#[test]
fn ignores_outer_and_macro_docs() {
    assert!(inner_doc(&syn::parse_quote!(#[doc="outer"])).is_none());
    assert!(inner_doc(&syn::parse_quote!(#![doc=include_str!("about.md")])).is_none());
}

proptest::proptest! {
    #[test]
    fn preserves_unicode_and_spacing(text in ".{0,40}") {
        let attr: syn::Attribute = syn::parse_quote!(#![doc=#text]);
        assert_eq!(inner_doc(&attr), Some(text));
    }
}
