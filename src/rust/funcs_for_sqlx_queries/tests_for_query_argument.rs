//! The SQL position is determined by the macro family, not by commas inside a type.
use super::query_argument;
use syn::parse::Parser;
const MISSING: &str = "Output<T>";
#[test]
fn a_result_type_alone_is_not_a_query() {
    let parser = |input: syn::parse::ParseStream<'_>| query_argument(input, true);
    assert!(parser.parse_str(MISSING).is_err());
}
proptest::proptest! {
    #[test]
    fn trailing_binds_do_not_change_the_sql(typed in proptest::bool::ANY,count in 0..10usize) {
        let prefix=if typed {"Output<K,V>,"}else{""};
        let args=format!("{prefix}query_text{}",", bound".repeat(count));
        let parser=|input:syn::parse::ParseStream<'_>|query_argument(input,typed);
        assert!(matches!(parser.parse_str(&args).unwrap(),syn::Expr::Path(p) if p.path.is_ident("query_text")));
    }
}
