//! File evidence needs exactly one literal path.
use super::included_file;
#[test]
fn computed_path_is_not_guessed() {
    assert!(included_file(&syn::parse_quote!(include_str!(concat!("q", ".sql")))).is_none());
}
proptest::proptest! {
    #[test]
    fn a_trailing_comma_is_not_an_extra_path(n in 0..6usize) {
        let expression=syn::parse_str(&format!("include_str!({})","\"a.sql\",".repeat(n))).unwrap();
        assert_eq!(included_file(&expression).as_deref(),(n==1).then_some("a.sql"));
    }
}
