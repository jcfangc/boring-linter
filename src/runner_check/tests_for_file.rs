//! Existing nonstandard files must not enter the write plan.
use super::*;
const EXAMPLE: Artifact = Artifact {
    name: ".cargo/config.toml",
    bytes: b"",
};
#[test]
fn regular_parent_file_blocks_installation() {
    const PARENT: &str = ".cargo";
    let root = tempfile::tempdir().unwrap();
    fs::File::create_new(root.path().join(PARENT)).unwrap();
    let mut plan = Plan::default();
    plan.file(root.path(), &EXAMPLE).unwrap();
    assert!(plan.missing.is_empty());
    assert_eq!(plan.conflicts.len(), 1);
    // boring:reason[51] Inspect the single mutation immediately after recording the invalid parent.
}
proptest::proptest! {
    #[test]
    fn arbitrary_custom_runner_is_a_conflict(name in "[a-z]{1,15}"){
        let root=tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join(".cargo")).unwrap();
        fs::write(root.path().join(".cargo/config.toml"),format!("[target.'cfg(unix)']\nrunner='{name}'")).unwrap();
        let mut plan=Plan::default();
        plan.file(root.path(),&EXAMPLE).unwrap();
        assert!(plan.missing.is_empty());
        assert_eq!(plan.conflicts.len(),1);
    }
}
