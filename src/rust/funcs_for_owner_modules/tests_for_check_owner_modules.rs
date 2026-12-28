//! Fail closed on unreadable Cargo inputs before asking the language server to resolve anything.
use super::*;
const MANIFEST_NAME: &str = "Cargo.toml";
const INVALID: &str = "[package";

#[test]
fn malformed_manifest_reports_cargo_failure() {
    let folder = tempfile::tempdir().unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(folder.path().join(MANIFEST_NAME)).unwrap(),
        INVALID.as_bytes(),
    )
    .unwrap();
    assert!(
        check_owner_modules(folder.path(), &[], true, &[])
            .err()
            .unwrap()
            .to_string()
            .contains("cargo metadata failed")
    );
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn missing_manifest_is_never_an_empty_report(
        selection in "[a-z]{1,8}",
        ownership in proptest::bool::ANY,
    ) {
        let folder = tempfile::tempdir().unwrap();
        assert!(
            check_owner_modules(folder.path(), &[Path::new(&selection)], ownership, &[46]).is_err()
        );
    }
}
