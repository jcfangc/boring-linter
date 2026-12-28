use super::read_cargo_package;
use std::fs;
const MANIFEST: &str = "Cargo.toml";
const LIB: &str = "lib.rs";
const TEMPLATE: &str = include_str!(
    "../../../tests/projects/check_rust_crate_structure/workspace-crate-role-prefixes/crates/aaa/checkout/Cargo.toml"
);
const INPUT: &str = "[workspace]\nmembers=[]";
#[test]
fn virtual_manifest_is_not_a_package() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join(MANIFEST);
    std::io::Write::write_all(
        &mut fs::File::create_new(&manifest).unwrap(),
        INPUT.as_bytes(),
    )
    .unwrap();
    assert!(read_cargo_package(&manifest).is_err());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn package_identity_comes_from_manifest(name in "pkg[a-z]{1,10}") {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap().join(&name);
        fs::create_dir(&root).unwrap();
        let manifest = root.join(MANIFEST);
        fs::write(&manifest, TEMPLATE.replace("aaa-checkout", &name)).unwrap();
        fs::write(root.join(LIB), "").unwrap();
        let package=read_cargo_package(&manifest).unwrap(); assert_eq!(package.name,name);
    }
}
