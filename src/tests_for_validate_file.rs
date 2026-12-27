//! Reject directories and missing targets before passing paths to probes.
use super::*;
#[test]
fn existing_directory_is_not_a_file() {
    let dir = tempfile::tempdir().unwrap();
    assert!(validate_file(dir.path()).is_err());
}
proptest::proptest! {
    #[test]
    fn file_presence_changes_validation(bytes in proptest::collection::vec(proptest::num::u8::ANY,0..128)){
        let file=tempfile::NamedTempFile::new().unwrap();
        let path=file.path().to_owned();
        fs::write(&path,bytes).unwrap();
        validate_file(&path).unwrap();
        file.close().unwrap();
        assert_eq!(validate_file(&path).unwrap_err().kind(),io::ErrorKind::NotFound);
    }
}
