//! Automatic discovery must preserve a full scan regardless of user-provided paths.
use super::*;

const PUBLISHED_FILENAME: &str = "boring-linter.json";
const PARTIAL: &str = r#"{"files":["one.rs"]}"#;
const FILE: &str = "one.rs";

#[test]
fn selectors_require_explicit_configuration() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let path = root.join(PUBLISHED_FILENAME);
    assert!(load(root, None, false).unwrap().files.is_none());
    assert!(load(root, Some(&path), false).is_err());
    std::io::Write::write_all(
        &mut fs::File::create_new(&path).unwrap(),
        PARTIAL.as_bytes(),
    )
    .unwrap();
    assert!(load(root, None, false).is_err());
    let explicit = load(root, Some(&path), false).unwrap();
    assert_eq!(explicit.files.unwrap(), [root.join(FILE)]);
}

proptest::proptest! {
    #[test]
    fn one_invalid_directory_rejects_the_entire_policy(name in "[a-z]{1,16}", bad in proptest::sample::select(&[".", "..", "", "\0"])) {
        let project = tempfile::tempdir().unwrap();
        let root = project.path();
        let path = root.join(PUBLISHED_FILENAME);
        let valid = serde_json::json!({"skip_directories": [&name]});
        fs::write(&path, valid.to_string()).unwrap();
        assert_eq!(load(root, None, false).unwrap().skip_directories, [Path::new(&name)]);
        let invalid = serde_json::json!({"skip_directories": [&name, &format!("{name}/{bad}/leaf")]});
        fs::write(&path, invalid.to_string()).unwrap();
        assert!(load(root, None, false).is_err());
    }
}
