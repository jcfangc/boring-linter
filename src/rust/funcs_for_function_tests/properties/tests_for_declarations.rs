//! Inspect every named declaration even after a valid first property.
use super::declarations;
use syn::parse::Parser;
const BROKEN: &str = "#[test] fn first(value in 0..10) {} fn unfinished";
#[test]
fn malformed_suffix_does_not_pass() {
    assert!(declarations.parse_str(BROKEN).is_err());
}
proptest::proptest! {
    #[test]
    fn at_least_one_enabled_property_is_required(enabled in proptest::collection::vec(proptest::bool::ANY,0..8)) {
        let input=enabled.iter().enumerate().map(|(i,flag)|format!("#[cfg({flag})] #[test] fn property_{i}(n in 0..10) {{}}")).collect::<String>();
        assert_eq!(declarations.parse_str(&input).unwrap(),enabled.contains(&true));
    }
}
