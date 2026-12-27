//! Explicit query macros establish usage even when their SQL is not known.
use super::{Scan, Visit};
#[test]
fn unknown_expression_still_marks_sqlx_usage() {
    let mut scan = Scan::default();
    scan.visit_macro(&syn::parse_quote!(sqlx::query!(SQL)));
    let sources = scan.sources;
    assert!(sources.used && sources.opaque);
    // boring:reason[51] Both flags are produced during the same traversal.
}
proptest::proptest! {
    #[test]
    fn unrelated_crates_do_not_supply_sql(root in "sqlx|other|driver") {
        let mut scan=Scan::default();
        scan.visit_macro(&syn::parse_str(&format!("{root}::query!(\"select\")")).unwrap());
        assert_eq!(scan.sources.used,root=="sqlx");
        assert_eq!(scan.sources.literals.len(),usize::from(root=="sqlx"));
    }
}
