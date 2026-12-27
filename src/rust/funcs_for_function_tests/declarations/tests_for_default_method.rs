//! A trait method must supply its own default body.
use super::default_method;
#[test]
fn associated_constant_is_not_a_default_method() {
    assert!(
        default_method(&syn::parse_quote!(
            const SIZE: usize;
        ))
        .is_none()
    );
}
proptest::proptest! {
    #[test]
    fn only_braced_bodies_create_a_claim(has_body in proptest::bool::ANY,n in 0..30usize) {
        let tail=if has_body {"{}"} else {";"};
        let method=syn::parse_str(&format!("fn method_{n}(&self) {tail}")).unwrap();
        assert_eq!(default_method(&method).is_some(),has_body);
    }
}
