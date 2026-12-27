//! A missing lock is different from an unreadable lock.
use super::{read_exemptions, test_support_for_exemption::entry};
const LOCK: &str = "boring.lock";
#[test]
fn reject_directories_even_when_empty() {
    let root = tempfile::tempdir().unwrap();
    assert!(read_exemptions(root.path()).unwrap().is_empty());
    std::fs::create_dir(root.path().join(LOCK)).unwrap();
    assert!(read_exemptions(root.path()).is_err());
}
proptest::proptest! {
    #[test]
    fn regular_files_preserve_visible_reasons(reason in "审批[a-z]{1,12}"){
        let root=tempfile::tempdir().unwrap();
        let mut row=entry(1);
        row.reason=reason.clone();
        std::fs::write(root.path().join(LOCK),serde_json::to_vec(&[row]).unwrap()).unwrap();
        let saved=read_exemptions(root.path()).unwrap();
        proptest::prop_assert_eq!(&saved[0].reason,&reason);
    }
}
