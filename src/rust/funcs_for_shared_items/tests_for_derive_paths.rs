//! A malformed derive does not erase its well-formed neighbors.
use super::*;
const DECL: &str =
    "#[derive(Clone)] #[derive(1)] #[doc=\"test\"] #[derive(lib::Error,Debug,)] struct S;";

#[test]
fn collects_stacked_derive_attributes() {
    let decl = syn::parse_str::<syn::ItemStruct>(DECL).unwrap();
    let paths = derive_paths(&decl.attrs);
    assert_eq!(paths.len(), 3);
    assert!(paths[0].is_ident("Clone"));
    assert_eq!(paths[1].segments.last().unwrap().ident, "Error");
}

proptest::proptest! {
    #[test]
    fn ignores_non_derive_attributes(n in 0usize..10, attr in "other_[a-z]{1,8}") {
        let decl = syn::parse_str::<syn::ItemStruct>(&format!(
            "{} #[{attr}(Fake)] struct S;",
            "#[derive(Debug)] ".repeat(n)
        ))
        .unwrap();
        assert_eq!(derive_paths(&decl.attrs).len(), n);
    }
}
