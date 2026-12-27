//! Ordinary cfg accepts exactly one argument regardless of trailing punctuation.
use super::{Evidence, configuration};
#[test]
fn trailing_comma_does_not_require_an_extra_argument() {
    let attr = syn::parse_quote!(cfg(test,));
    assert_eq!(configuration::<false>(&attr).unwrap(), Evidence::Absent);
    assert_eq!(configuration::<true>(&attr).unwrap(), Evidence::Direct);
}
proptest::proptest! {
    #[test]
    fn arity_is_checked_before_a_result_can_be_used(count in 0..9usize) {
        let input=format!("cfg({})","all(),".repeat(count));
        let meta=syn::parse_str(&input).unwrap();
        assert_eq!(configuration::<true>(&meta).is_ok(),count==1);
    }
}
