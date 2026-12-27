use super::*;
#[test]
fn rejects_reentry_after_escape() {
    assert!(normalize(Path::new("a/../../a")).is_none());
    assert!(normalize(Path::new("/scripts/a")).is_none());
}
proptest::proptest! {
    #[test]
    fn cancelling_local_components_preserves_suffix(depth in 0..20usize,name in "[a-z]{1,10}"){
        let path=PathBuf::from("a/".repeat(depth)+"../".repeat(depth).as_str()+&name);
        assert_eq!(normalize(&path), Some(PathBuf::from(name)));
    }
}
