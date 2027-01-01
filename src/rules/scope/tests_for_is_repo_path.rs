//! A path used by Git and by the lock must have exactly one spelling.
use super::*;

#[test]
fn rejects_aliases_and_unrepresentable_names() {
    assert!(!is_repo_path(Path::new("")));
    assert!(!is_repo_path(Path::new("/src")));
    assert!(!is_repo_path(Path::new("src/../tests")));
    assert!(!is_repo_path(Path::new("src/./tests")));
    assert!(!is_repo_path(Path::new("src//tests")));
    assert!(is_repo_path(Path::new("tests/projects")));
    assert!(!is_repo_path(Path::new("src/tests/")));
    assert!(!is_repo_path(Path::new("src/\0")));
    assert!(is_repo_path(&Path::new("中文").join("a b[1]")));
}

proptest::proptest! {
    #[test]
    fn normalized_components_round_trip(parent in "[a-z]{1,12}", leaf in "[a-z.]{1,12}") {
        let path = Path::new(&parent).join(&leaf);
        assert_eq!(is_repo_path(&path), leaf != "." && leaf != "..");
        assert!(!is_repo_path(&Path::new(&parent).join("..").join(&leaf)));
    }
}
