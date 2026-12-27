//! Absence is different from an inaccessible child path.
use super::*;
#[test]
fn ordinary_file_cannot_be_a_parent() {
    let file = tempfile::NamedTempFile::new().unwrap();
    assert!(metadata(&file.path().join("child")).is_err());
}
proptest::proptest! {
    #[test]
    fn distinguish_missing_and_empty(name in "file[a-z]{1,10}"){
        let dir=tempfile::tempdir().unwrap();
        let path=dir.path().join(name);
        assert!(metadata(&path).unwrap().is_none());
        fs::write(&path,[]).unwrap();
        assert!(metadata(&path).unwrap().unwrap().is_file());
    }
}
