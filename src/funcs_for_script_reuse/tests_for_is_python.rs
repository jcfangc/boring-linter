use super::*;
#[test]
fn no_empty_minor_version() {
    assert!(!is_python("python3."));
    assert!(!is_python("ipython"));
}
proptest::proptest! {
    #[test]
    fn minor_version_must_be_decimal(n in 0..1000u16,tail in "[a-z]+"){
        assert!(is_python(&format!("python3.{n}")));
        assert!(!is_python(&format!("python3.{n}{tail}")));
    }
}
