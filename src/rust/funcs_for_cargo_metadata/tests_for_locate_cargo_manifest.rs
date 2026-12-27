use super::locate_cargo_manifest;
use std::fs;
const MANIFEST: &str = "Cargo.toml";
const LIB: &str = "lib.rs";
const TEMPLATE: &str = include_str!(
    "../../../tests/projects/check_rust_crate_structure/workspace-crate-role-prefixes/crates/aaa/checkout/Cargo.toml"
);

#[test]
fn missing_manifest_fails() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join(MANIFEST);

    // An explicit missing path must not fall back to a parent package.
    assert!(locate_cargo_manifest(&manifest).is_err());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn location_preserves_package_directory(name in "pkg[a-z]{1,10}") {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap().join(&name);
        fs::create_dir(&root).unwrap();
        let manifest = root.join(MANIFEST);
        fs::write(&manifest, TEMPLATE.replace("aaa-checkout", &name)).unwrap();
        fs::write(root.join(LIB), "").unwrap();
        assert_eq!(locate_cargo_manifest(&manifest).unwrap(),manifest);
    }
}
