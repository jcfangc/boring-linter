//! Associated data is not a callable method.
use super::impl_method;
#[test]
fn associated_types_have_no_function_body() {
    assert!(
        impl_method(&syn::parse_quote!(
            type Item = usize;
        ))
        .is_none()
    );
}
proptest::proptest! {
    #[test]
    fn distinguishes_methods_from_constants(n in 0..100u16) {
        let method=syn::parse_str(&format!("fn method_{n}() {{}}")).unwrap();
        let constant=syn::parse_str(&format!("const VALUE: u16 = {n};")).unwrap();
        assert_eq!(impl_method(&method).unwrap().sig.ident.to_string(),format!("method_{n}"));
        assert!(impl_method(&constant).is_none());
    }
}
