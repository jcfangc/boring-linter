//! Theme names must match their module and include a substantive explanation.
use super::*;
const SUFFIX: &str = "routing";

#[test]
fn a_field_cannot_replace_an_explanation() {
    assert!(
        check_grouping_docs(&[syn::parse_quote!(#![doc="theme: routing"])], SUFFIX, true).is_err()
    );
    assert_eq!(check_grouping_docs(&[], SUFFIX, false), Ok(false));
}

proptest::proptest! {
    #[test]
    fn only_one_exact_theme_is_accepted(
        theme in "group[a-z]{1,8}",
        count in 1usize..5,
        matches in proptest::bool::ANY,
    ) {
        let field = format!("theme: {theme}");
        let mut attrs = vec![syn::parse_quote!(#![doc="These functions route incoming requests."])];
        attrs.extend((0..count).map(|_| -> syn::Attribute { syn::parse_quote!(#![doc=#field]) }));
        let suffix = if matches { theme.as_str() } else { "other" };
        assert_eq!(
            check_grouping_docs(&attrs, suffix, true).is_ok(),
            matches && count == 1
        );
    }
}
