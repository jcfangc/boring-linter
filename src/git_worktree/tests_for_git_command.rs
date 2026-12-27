use super::*;

#[test]
fn clears_global_modes_but_preserves_index_override() {
    const CURRENT: &str = ".";
    let command = git_command(Path::new(CURRENT));
    assert!(command.get_envs().all(|entry| entry.0 != "GIT_INDEX_FILE"));
    assert!(
        command
            .get_envs()
            .any(|entry| entry.0 == "GIT_GLOB_PATHSPECS" && entry.1.is_none())
    );
}

proptest::proptest! {
    #[test]
    fn working_directory_is_not_a_shell_argument(name in "[a-z ]{1,12}") {
        let dir = Path::new(&name);
        assert_eq!(git_command(dir).get_current_dir(),Some(dir));
    }
}
