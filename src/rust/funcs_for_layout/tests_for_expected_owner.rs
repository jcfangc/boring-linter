use super::*;
#[test]
fn extension_is_checked_before_stripping_prefix() {
    assert_eq!(expected_owner(Path::new("type_cart.md")), None);
    assert_eq!(expected_owner(Path::new("pkg/type_cart.rs")), Some("cart"));
}
proptest::proptest! {
    #[test]
    fn remove_only_one_owner_prefix(name in "type_[a-z]{1,8}") {
        let path = format!("pkg/type_{name}.rs");
        assert_eq!(expected_owner(Path::new(&path)), Some(name.as_str()));
    }
}
