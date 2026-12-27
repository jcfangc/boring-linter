//! The original extern crate identifier controls usage, independent of renaming.
use super::{Scan, Visit};
#[test]
fn alias_named_sqlx_does_not_establish_origin() {
    let mut scan = Scan::default();
    scan.visit_item_extern_crate(&syn::parse_quote!(
        extern crate other as sqlx;
    ));
    let sources = scan.sources;
    assert!(!sources.used);
    // boring:reason[51] The final usage flag is the output of visiting the declaration.
}
proptest::proptest! {
    #[test]
    fn original_crate_survives_later_unrelated_imports(n in 0..100usize) {
        let mut scan=Scan::default();
        scan.visit_item_extern_crate(&syn::parse_str(&format!("extern crate sqlx as db{n};")).unwrap());
        scan.visit_item_extern_crate(&syn::parse_quote!(extern crate other;));
        assert!(scan.sources.used);
    }
}
