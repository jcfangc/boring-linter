use super::can_check_owner_modules;
use std::path::Path;
const SOURCE: &str = "src/lib.rs";
const FILE: &str = "Cargo.toml";
const CONTENT: &str = "[workspace]";
#[test]
fn require_both_manifest_and_selected_rust_source() {
    let dir = tempfile::tempdir().unwrap();
    let paths = [Path::new(SOURCE)];
    assert!(!can_check_owner_modules(dir.path(), &paths));
    std::io::Write::write_all(
        &mut std::fs::File::create_new(dir.path().join(FILE)).unwrap(),
        CONTENT.as_bytes(),
    )
    .unwrap();
    assert!(!can_check_owner_modules(dir.path(), &[]));
    assert!(can_check_owner_modules(dir.path(), &paths));
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(16))]
    #[test]
    fn suffix_must_be_exact(name in "[a-z]{1,8}", suffix in "rs|rsx|rs.bak|RS|py") {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(FILE), CONTENT).unwrap();
        let source = format!("src/{name}.{suffix}");
        assert_eq!(can_check_owner_modules(dir.path(), &[Path::new(&source)]), suffix=="rs");
    }
}
