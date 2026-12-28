use super::check_workspace_roles;
use std::fs;
use std::path::Path;

const CURRENT: &str = ".";
const PACKAGE: &str = "crates/aaa/billing";
const MANIFEST: &str = "Cargo.toml";
const SOURCE: &str = "lib.rs";
const EMPTY: &str = "";
const MEMBER: &str = include_str!(
    "../../../tests/projects/check_rust_crate_structure/workspace-crate-role-prefixes/crates/bbb/billing/Cargo.toml"
);
const WORKSPACE: &str = "[workspace]\nmembers=['crates/*/*']\nresolver='3'";
#[test]
fn relative_root_keeps_members() {
    let dir = tempfile::tempdir_in(CURRENT).unwrap();
    let cwd = std::env::current_dir().unwrap();
    let root = dir.path().strip_prefix(&cwd).unwrap();
    std::io::Write::write_all(
        &mut fs::File::create_new(root.join(MANIFEST)).unwrap(),
        WORKSPACE.as_bytes(),
    )
    .unwrap();
    let member = root.join(PACKAGE);
    fs::create_dir_all(&member).unwrap();
    std::io::Write::write_all(
        &mut fs::File::create_new(member.join(MANIFEST)).unwrap(),
        MEMBER.as_bytes(),
    )
    .unwrap();
    std::io::Write::write_all(
        &mut fs::File::create_new(member.join(SOURCE)).unwrap(),
        EMPTY.as_bytes(),
    )
    .unwrap();
    let reports = check_workspace_roles(root).unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].path, Path::new(PACKAGE).join(MANIFEST));
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn group_name_controls_package_prefix(group in "grp[a-z]{1,6}", suffix in "[a-z]{1,8}") {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join(MANIFEST), WORKSPACE).unwrap();
        let member = root.join("crates").join(&group).join(&suffix);
        fs::create_dir_all(&member).unwrap();
        fs::write(member.join(SOURCE), EMPTY).unwrap();
        let manifest = member.join(MANIFEST);
        fs::write(&manifest, MEMBER.replace("billing-bbb", &format!("{group}-{suffix}"))).unwrap();
        assert!(check_workspace_roles(root).unwrap().is_empty());
        fs::write(&manifest, MEMBER.replace("billing-bbb", &format!("wrong-{group}-{suffix}"))).unwrap();
        let reports = check_workspace_roles(root).unwrap();
        assert_eq!(reports.len(), 1);
    }
}
