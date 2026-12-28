use super::workspace_packages;
use std::fs;
const MANIFEST: &str = "Cargo.toml";
const LIB: &str = "lib.rs";
const TEMPLATE: &str = include_str!(
    "../../../tests/projects/check_rust_crate_structure/workspace-crate-role-prefixes/crates/aaa/checkout/Cargo.toml"
);
const INPUT: &str = "[workspace]\nmembers=[]";
#[test]
fn empty_workspace_has_no_members() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join(MANIFEST);
    std::io::Write::write_all(
        &mut fs::File::create_new(&manifest).unwrap(),
        INPUT.as_bytes(),
    )
    .unwrap();
    assert!(workspace_packages(&manifest).unwrap().is_empty());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn single_package_is_its_own_workspace(name in "pkg[a-z]{1,10}") {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap().join(&name);
        fs::create_dir(&root).unwrap();
        let manifest = root.join(MANIFEST);
        fs::write(&manifest, TEMPLATE.replace("aaa-checkout", &name)).unwrap();
        fs::write(root.join(LIB), "").unwrap();
        let packages=workspace_packages(&manifest).unwrap(); assert_eq!(packages.len(),1); assert_eq!(packages[0].name,name);
    }
}
