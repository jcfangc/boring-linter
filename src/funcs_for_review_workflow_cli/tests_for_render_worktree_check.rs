//! A filtered check still validates the complete worktree lock.
use super::{Format, render_worktree_check, test_support_for_exemption::entry};
const LOCK: &str = "boring.lock";
#[test]
fn nonfile_lock_stops_worktree_output() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join(LOCK)).unwrap();
    assert!(
        render_worktree_check(
            Format::Json,
            Default::default(),
            temp.path(),
            &[],
            &Default::default()
        )
        .is_err()
    );
}
proptest::proptest! {
    #[test]
    fn repeated_unselected_approval_is_an_error(number in 2..100u16){
        let temp=tempfile::tempdir().unwrap();
        let content=serde_json::to_vec(&[entry(number),entry(number)]).unwrap();
        std::fs::write(temp.path().join(LOCK),content).unwrap();
        let result=render_worktree_check(Format::Json,Default::default(),temp.path(),&[1],&Default::default());
        proptest::prop_assert!(result.is_err());
    }
}
