//! A use declaration can establish usage without identifying a concrete query.
use super::{Scan, Visit};
#[test]
fn alias_does_not_invent_an_executable_call() {
    let mut scan = Scan::default();
    scan.visit_item_use(&syn::parse_quote!(
        use sqlx::query as run;
    ));
    let sources = scan.sources;
    assert!(sources.used && sources.literals.is_empty());
    // boring:reason[51] Inspect both outputs immediately after visiting the import.
}
proptest::proptest! {
    #[test]
    fn usage_is_monotone_across_imports(mask in proptest::collection::vec(proptest::bool::ANY,0..8)) {
        let mut scan=Scan::default();
        for hit in &mask {
            let item=if *hit {syn::parse_quote!(use sqlx::Row;)}else{syn::parse_quote!(use other::Row;)};
            scan.visit_item_use(&item);
        }
        assert_eq!(scan.sources.used,mask.contains(&true));
    }
}
