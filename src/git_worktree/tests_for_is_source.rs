use super::*;

#[test]
fn only_supported_languages() {
    assert!(is_source(Path::new("main.rs")));
    assert!(is_source(Path::new("main.py")));
    assert!(is_source(Path::new("read.SQL")));
    assert!(!is_source(Path::new("main.RS")));
}

proptest::proptest! {
    #[test]
    fn suffix_is_not_a_substring(tail in "[a-z]{1,10}") {
        assert!(!is_source(Path::new(&format!("main.rs.{tail}.bak"))));
    }
}
