//! Fingerprint inputs preserve the distinction between files and directories.
use super::*;

#[test]
fn repository_has_no_path() {
    let parts = ExemptionScope::Repository.parts();
    assert_eq!(parts.kind, "repository");
    assert_eq!(parts.path, Path::new(""));
}

proptest::proptest! {
    #[test]
    fn lock_fields_agree_with_scope_parts(name in "[a-z0-9 _.-]{1,40}", file in proptest::bool::ANY) {
        let scope = if file { ExemptionScope::File(name.into()) } else { ExemptionScope::Directory(name.into()) };
        let parts = scope.parts();
        let json = serde_json::to_value(&scope).unwrap();
        assert_eq!(json["kind"], parts.kind);
        assert_eq!(json["path"], parts.path.to_str().unwrap());
    }
}
