//! Installation order must not expose a runner path before its script exists.
use super::*;
#[test]
fn inspect_empty_root_is_read_only_and_script_first() {
    let dir = tempfile::tempdir().unwrap();
    let plan = Plan::inspect(dir.path()).unwrap();
    assert!(plan.conflicts.is_empty());
    assert!(
        plan.missing
            .iter()
            .map(|item| item.name)
            .eq(["scripts/cargo_runner.py", ".cargo/config.toml"])
    );
    assert!(fs::read_dir(dir.path()).unwrap().next().is_none());
}
proptest::proptest! {
    #[test]
    fn legacy_config_prevents_a_second_configuration(contents in "[a-z]{0,30}"){
        let dir=tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".cargo")).unwrap();
        let file=dir.path().join(".cargo/config");
        fs::write(&file,&contents).unwrap();
        let plan=Plan::inspect(dir.path()).unwrap();
        assert_eq!(plan.conflicts.len(),1);
        assert_eq!(plan.missing.len(),1);
        assert_eq!(plan.missing[0].name,"scripts/cargo_runner.py");
        assert_eq!(fs::read_to_string(file).unwrap(),contents);
    }
}
