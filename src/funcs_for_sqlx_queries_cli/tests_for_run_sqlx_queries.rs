//! Invalid configuration must stop discovery even for the standalone command.
use super::{Format, SqlxQueryArgs, run_sqlx_queries};
const CONFIG: &str = "boring-linter.json";
const INVALID: &str = r#"{"skip_directories":["../outside"]}"#;
#[test]
fn directory_escape_is_rejected_before_git_discovery() {
    let root = tempfile::tempdir().unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(root.path().join(CONFIG)).unwrap(),
        INVALID.as_bytes(),
    )
    .unwrap();
    let args = SqlxQueryArgs {
        files: Default::default(),
        format: Format::Json,
    };
    let error = run_sqlx_queries(root.path().into(), &args).unwrap_err();
    assert!(error.to_string().contains("skip_directories"));
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(12))]
    #[test]
    fn invalid_in_scope_files_keep_their_repo_relative_path(name in "[a-z]{1,8}") {
        let root=tempfile::tempdir().unwrap();
        assert!(std::process::Command::new("git").current_dir(root.path()).args(["init","-q"]).status().unwrap().success());
        let path=format!("{name}.rs");
        std::fs::write(root.path().join(&path),"fn broken(sqlx::").unwrap();
        let args=SqlxQueryArgs{files:Default::default(),format:Format::Json};
        let error=run_sqlx_queries(root.path().into(),&args).unwrap_err();
        assert!(error.to_string().contains(&path));
    }
}
