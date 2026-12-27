//! Wrapper calls must still traverse arguments for nested explicit SQLx calls.
use super::{Scan, Visit};
#[test]
fn nested_sqlx_call_is_seen_once() {
    let mut scan = Scan::default();
    scan.visit_expr_call(&syn::parse_quote!(wrapper(sqlx::query("select"))));
    assert_eq!(scan.sites.len(), 1);
    // boring:reason[51] The full wrapper walk must finish before counting the nested call.
}
proptest::proptest! {
    #[test]
    fn wrapper_depth_does_not_duplicate_calls(depth in 1..9usize) {
        let source=format!("{}sqlx::query(value){}","wrapper(".repeat(depth),")".repeat(depth));
        let mut scan=Scan::default();
        scan.visit_expr_call(&syn::parse_str(&source).unwrap());
        assert_eq!(scan.sites.len(),1);
        assert!(scan.sources.used);
    }
}
