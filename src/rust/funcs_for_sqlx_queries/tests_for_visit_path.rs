//! Only a crate-rooted path or a nested generic argument can establish SQLx use.
use super::{Scan, Visit};
#[test]
fn unrelated_parent_does_not_count() {
    let mut scan = Scan::default();
    scan.visit_path(&syn::parse_quote!(other::sqlx::Row));
    let sources = scan.sources;
    assert!(!sources.used);
    // boring:reason[51] Inspect usage only after walking all path components.
}
proptest::proptest! {
    #[test]
    fn generic_argument_paths_are_traversed(root in "sqlx|other") {
        let mut scan=Scan::default();
        scan.visit_path(&syn::parse_str(&format!("Option<{root}::Row>")).unwrap());
        assert_eq!(scan.sources.used,root=="sqlx");
    }
}
