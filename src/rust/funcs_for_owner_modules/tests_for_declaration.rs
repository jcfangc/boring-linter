//! Named type aliases and functions are owners. Imports and constants are not.
use super::*;

#[test]
fn ignores_non_owner_declarations() {
    assert!(
        declaration(&syn::parse_quote!(
            use module::Thing;
        ))
        .is_none()
    );
    assert!(
        declaration(&syn::parse_quote!(
            const X: u8 = 0;
        ))
        .is_none()
    );
    assert_eq!(
        declaration(&syn::parse_quote!(
            type Owner = String;
        ))
        .unwrap(),
        "Owner"
    );
}

proptest::proptest! {
    #[test]
    fn returns_the_signature_name(name in "run_[a-z]{1,16}") {
        let item = syn::parse_str(&format!("fn {name}(){{}}")).unwrap();
        assert_eq!(declaration(&item).unwrap(), name.as_str());
    }
}
