//! Reject unsafe index names before attempting any Git operation.
use super::*;

const CUSTOM_PATH: &str = "alternate.json";

const ROOT: &str = "repo";

#[test]
fn sibling_checkout_cannot_supply_staged_config() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join(ROOT);
    let other = temp.path().join(CUSTOM_PATH);
    assert_eq!(
        read_index(&root, &other).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
}

proptest::proptest! {
    #[test]
    fn reject_traversal_even_within_project_prefix(name in "[a-z]{1,16}") {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let path = root.join(name).join("..").join(CUSTOM_PATH);
        assert_eq!(read_index(root, &path).unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }
}
