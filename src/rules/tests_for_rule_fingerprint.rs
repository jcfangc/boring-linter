//! Confirmation covers the selected kind and exact path spelling.
use super::*;

#[test]
fn repository_uses_an_empty_path_field() {
    let rule = RULES.first().unwrap();
    assert_eq!(
        rule.fingerprint(&ExemptionScope::Repository),
        fingerprint([rule.digest, "repository", ""])
    );
}

proptest::proptest! {
    #[test]
    fn file_and_directory_encode_their_own_scope(name in "[a-z_.][a-z0-9_.]{1,20}", index in 0..RULES.len()) {
        let rule = &RULES[index];
        assert_eq!(rule.fingerprint(&ExemptionScope::File(name.clone().into())), fingerprint([rule.digest, "file", &name]));
        assert_eq!(rule.fingerprint(&ExemptionScope::Directory(name.clone().into())), fingerprint([rule.digest, "directory", &name]));
    }
}
