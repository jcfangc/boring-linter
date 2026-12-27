//! Typed macros skip the entire result type before finding the SQL argument.
use super::Scan;
#[test]
fn generic_type_commas_are_not_argument_boundaries() {
    let mut scan = Scan::default();
    scan.query_macro(&syn::parse_quote!(
        sqlx::query_as!(Row<A,B>,"SELECT 1","bind")
    ));
    let sources = scan.sources;
    assert_eq!(sources.literals[0].1, "SELECT 1");
    // boring:reason[51] Macro extraction finishes before inspecting its sole literal.
}
proptest::proptest! {
    #[test]
    fn unchecked_policy_survives_unknown_sql(checked in proptest::bool::ANY, name in "query|query_scalar|query_file") {
        let suffix=if checked {""}else{"_unchecked"};
        let mut scan=Scan::default();
        scan.query_macro(&syn::parse_str(&format!("sqlx::{name}{suffix}!(UNKNOWN)")).unwrap());
        assert!(scan.sources.opaque);
        assert_eq!(scan.sites.len(),usize::from(!checked));
    }
}
