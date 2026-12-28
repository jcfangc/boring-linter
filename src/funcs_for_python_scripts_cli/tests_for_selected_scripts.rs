//! Explicit scripts need not be tracked, but project pruning still applies to normalized aliases.
use super::selected_scripts;
const FILE: &str = "external.py";
const BODY: &str = "pass";
#[test]
fn script_outside_git_still_runs_validation() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(FILE);
    std::io::Write::write_all(
        &mut std::fs::File::create_new(&path).unwrap(),
        BODY.as_bytes(),
    )
    .unwrap();
    assert_eq!(
        selected_scripts([path.clone()].into(), None).unwrap(),
        [path]
    );
}
proptest::proptest! {
    #[test]
    fn pruning_precedes_attempts_to_open_excluded_files(name in "[a-z]{1,10}", depth in 0..4usize){
        let root=tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("boring-linter.json"),serde_json::json!({"skip_directories":[name]}).to_string()).unwrap();
        let hidden=root.path().join(format!("{}{name}/bad.py","child/../".repeat(depth)));
        let kept=root.path().join(format!("{name}-old.py"));
        std::fs::write(&kept,BODY).unwrap();
        assert_eq!(selected_scripts(vec![hidden,kept.clone()],Some(root.path())).unwrap(),[kept]);
    }
}
