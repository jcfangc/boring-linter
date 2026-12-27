//! Combining independent attributes always preserves the weakest evidence.
use super::{Evidence, condition};
#[test]
fn unconditional_declarations_are_visible() {
    assert_eq!(condition(&[]), Evidence::Direct);
}
proptest::proptest! {
    #[test]
    fn order_does_not_change_eligibility(flags in proptest::collection::vec(0u8..3,0..12)) {
        let attrs=flags.iter().map(|flag| match flag {
            0=>syn::parse_quote!(#[ignore]),
            1=>syn::parse_quote!(#[cfg(unix)]),
            _=>syn::parse_quote!(#[allow(dead_code)]),
        }).collect::<Vec<_>>();
        let expected=if flags.contains(&0) {Evidence::Absent} else if flags.contains(&1) {Evidence::Unverified} else {Evidence::Direct};
        assert_eq!(condition(&attrs),expected);
        assert_eq!(condition(&attrs.into_iter().rev().collect::<Vec<_>>()),expected);
    }
}
