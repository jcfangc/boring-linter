use super::*;
const TARGET: &str = "a.py";
const TAB_CHANGE: &str = "cd\ttmp\npython a.py";
#[test]
fn tab_separated_cd_invalidates_root_lookup() {
    let mut calls = Calls::default();
    calls.ci.insert(PathBuf::from(TARGET));
    collect_calls(TAB_CHANGE, &PathBuf::default(), &calls.ci, &mut |p| {
        // Record only commands with a known working directory.
        calls.hook.insert(p);
    });
    assert!(calls.hook.is_empty());
    // boring:reason[51] Populate both sides before testing their disjointness.
}
proptest::proptest! {
    #[test]
    fn directory_stack_changes_prevent_false_reuse(dir in "[a-z]+"){
        let mut calls=Calls::default();
        calls.ci.insert(PathBuf::from(TARGET));
        collect_calls(&format!("pushd {dir}\npython a.py\npopd"),&PathBuf::default(),&calls.ci,&mut |p| {calls.hook.insert(p);});
        assert!(calls.hook.is_empty());
    }
}
