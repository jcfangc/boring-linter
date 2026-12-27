//! Type parameters and parent modules do not become part of the local stem.
use super::owner_name;
#[test]
fn references_do_not_invent_an_owner() {
    assert!(owner_name(&syn::parse_quote!(&State)).is_empty());
}
proptest::proptest! {
    #[test]
    fn final_type_name_determines_the_owner(n in 0..200usize) {
        let ty=syn::parse_str(&format!("pkg::sub::Buffer{n}<T>")).unwrap();
        assert_eq!(owner_name(&ty),format!("buffer{n}_"));
    }
}
