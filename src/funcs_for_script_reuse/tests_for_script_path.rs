use super::*;
#[test]
fn env_chdir_confounds_relative_lookup() {
    assert!(script_path(&shell_words::split("exec env -C tmp python a.py").unwrap()).is_none());
}
proptest::proptest! {
    #[test]
    fn wrapped_quoted_path_preserves_spaces(name in "[a-z]+ [a-z]+"){
        let words=shell_words::split(&format!("A=B exec /usr/bin/env -u LANG python3 -B '{name}'")).unwrap();
        assert_eq!(script_path(&words),Some(name.as_str()));
    }
}
