use super::*;

#[test]
fn preserves_whitespace() {
    assert_eq!(git_path(b" a\nb\t.py").unwrap(), Path::new(" a\nb\t.py"));
}

proptest::proptest! {
    #[test]
    fn unicode_has_exact_round_trip(name in "[a-z苹果]{1,20}") {
        assert_eq!(git_path(name.as_bytes()).unwrap(),Path::new(&name));
    }
}
