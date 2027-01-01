use super::*;
#[test]
fn discovery_requires_a_repository() {
    let dir = tempfile::tempdir().unwrap();
    assert!(script_calls(dir.path(), &Default::default(), true).is_err());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn step_directory_overrides_both_defaults(name in "[a-z]{1,8}"){
        let dir=tempfile::tempdir().unwrap();
        let root=dir.path();
        fs::create_dir_all(root.join(".github/workflows")).unwrap();
        fs::create_dir(root.join(&name)).unwrap();
        let script=PathBuf::from(&name).join("a.py");
        fs::write(root.join(&script),"").unwrap();
        fs::write(root.join(".github/workflows/check.yml"),format!("defaults:\n  run: {{working-directory: first}}\njobs:\n  job:\n    defaults:\n      run: {{working-directory: second}}\n    steps:\n      - run: python a.py\n        working-directory: '{name}'\n")).unwrap();
        assert!(Command::new("git").args(["init","-q"]).current_dir(root).status().unwrap().success());
        assert!(Command::new("git").args(["add","-f","."]).current_dir(root).status().unwrap().success());
        let calls=script_calls(root,&Default::default(),true).unwrap();
        assert_eq!(calls.ci.into_iter().collect::<Vec<_>>(),[script]);
        assert!(calls.hook.is_empty());
    }
}
