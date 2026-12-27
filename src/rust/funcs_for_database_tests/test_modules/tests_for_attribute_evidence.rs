//! Malformed configuration and module overrides cannot establish a runnable test.
use super::{Evidence, attribute_evidence};
#[test]
fn unsupported_module_route_is_not_accepted() {
    let attr = syn::parse_quote!(#[path="elsewhere.rs"]);
    assert_eq!(attribute_evidence(&attr), Evidence::Absent);
}
proptest::proptest! {
    #[test]
    fn malformed_cfg_never_proves_presence(n in 2..8usize) {
        use syn::parse::Parser;
        let text=format!("#[cfg({})]","test,".repeat(n));
        let attrs=syn::Attribute::parse_outer.parse_str(&text).unwrap();
        assert_eq!(attribute_evidence(&attrs[0]),Evidence::Absent);
    }
}
