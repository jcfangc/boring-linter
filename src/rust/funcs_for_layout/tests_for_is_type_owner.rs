use super::*;
#[test]
fn exact_rust_suffix_and_prefix() {
    assert!(is_type_owner(Path::new("pkg/type_cart.rs")));
    assert!(!is_type_owner(Path::new("type_cart.rs.bak")));
}
proptest::proptest! {
    #[test]
    fn directory_prefix_does_not_qualify_a_file(name in "item_[a-z]{1,12}") {
        assert!(!is_type_owner(Path::new(&format!("type_module/{name}.rs"))));
    }
}
