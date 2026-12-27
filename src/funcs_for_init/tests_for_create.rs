//! Atomic publication must preserve user files and leave no temporary siblings.
use super::*;
const ORIGINAL: &[u8] = b"first";
const DEST: &str = "scripts/cargo_runner.py";
#[test]
fn no_clobber_preserves_the_first_publication() {
    let root = tempfile::tempdir().unwrap();
    create(root.path(), DEST, ORIGINAL).unwrap();
    assert!(create(root.path(), DEST, b"second").is_err());
    assert_eq!(fs::read(root.path().join(DEST)).unwrap(), b"first");
    assert_eq!(
        fs::read_dir(root.path().join("scripts")).unwrap().count(),
        1
    );
}
proptest::proptest! {
    #[test]
    fn publish_exact_bytes(bytes in proptest::collection::vec(proptest::num::u8::ANY,0..128)){
        let root=tempfile::tempdir().unwrap();
        create(root.path(),DEST,&bytes).unwrap();
        assert_eq!(fs::read(root.path().join(DEST)).unwrap(),bytes);
    }
}
