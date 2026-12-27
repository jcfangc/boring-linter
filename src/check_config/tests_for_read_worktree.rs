//! Loading bytes and interpreting a missing default are separate decisions.
use super::*;

const CUSTOM_PATH: &str = "policy.json";

#[test]
fn directories_are_not_missing_files() {
    let project = tempfile::tempdir().unwrap();
    assert_eq!(
        read_worktree(project.path()).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    assert!(
        read_worktree(&project.path().join(CUSTOM_PATH))
            .unwrap()
            .is_none()
    );
}

proptest::proptest! {
    #[test]
    fn preserve_raw_bytes_for_the_json_parser(bytes in proptest::collection::vec(proptest::num::u8::ANY, 0..256)) {
        let project = tempfile::tempdir().unwrap();
        let path = project.path().join(CUSTOM_PATH);
        fs::write(&path, &bytes).unwrap();
        assert_eq!(read_worktree(&path).unwrap(), Some(bytes));
    }
}
