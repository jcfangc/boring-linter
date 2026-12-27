use super::*;
#[test]
fn custom_scalar_spelling_is_not_copy_evidence() {
    assert!(!takes_ownership(&syn::parse_quote!(::core::primitive::u32)));
    assert!(takes_ownership(&syn::parse_quote!(app::primitive::u32)));
    assert!(takes_ownership(&syn::parse_quote!(<T as Trait>::u32)));
    assert!(!takes_ownership(&syn::parse_quote!((
        &String,
        fn(),
        *mut Item
    ))));
}
proptest::proptest! {
    #[test]
    fn any_owned_tuple_member_requires_review(n in 0..8usize,owned in proptest::bool::ANY){
        let last=if owned{"String"}else{"&str"};
        let ty=format!("({}{last},)","usize,".repeat(n));
        assert_eq!(takes_ownership(&syn::parse_str(&ty).unwrap()),owned);
    }
}
