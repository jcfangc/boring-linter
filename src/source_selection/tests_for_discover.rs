//! Directory policy applies to all snapshots before command-specific filtering.
use super::discover;
const CONFIG: &str = "boring-linter.json";
const INVALID: &str = r#"{"skip_directories":["/tmp"]}"#;
#[test]
fn invalid_config_fails_before_file_discovery() {
    let root = tempfile::tempdir().unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(root.path().join(CONFIG)).unwrap(),
        INVALID.as_bytes(),
    )
    .unwrap();
    assert!(
        matches!(discover(root.path().into(),&[]),Err(e) if e.to_string().contains("skip_directories"))
    );
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(16))]
    #[test]
    fn prefix_is_component_scoped(name in "[a-z]{1,6}",explicit in proptest::bool::ANY){
        let dir=tempfile::tempdir().unwrap();
        let root=dir.path().canonicalize().unwrap();
        assert!(std::process::Command::new("git").current_dir(&root).args(["init","-q"]).status().unwrap().success());
        let other=format!("{name}-old");
        std::fs::write(root.join(CONFIG),serde_json::json!({"skip_directories":[name]}).to_string()).unwrap();
        let hidden=root.join(&name).join("hidden.rs");
        let visible=root.join(&other).join("visible.py");
        for path in [&hidden,&visible]{
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path,"").unwrap();
        }
        let chosen=[hidden,visible.clone()];
        let selections=if explicit {&chosen[..]}else{&[]};
        let tree=discover(root.clone(),selections).unwrap();
        assert_eq!(tree.sources.len(),1);
        assert!(tree.sources.contains(visible.strip_prefix(root).unwrap()));
    }
}
