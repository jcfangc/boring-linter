use super::*;
const RESTRICTED: bool = true;
#[test]
fn explicit_annotation_target_does_not_require_git() {
    let dir = tempfile::tempdir().unwrap();
    assert!(
        discover(dir.path(), RESTRICTED, &[31], &Default::default())
            .unwrap()
            .is_none()
    );
}
proptest::proptest! {
    #[test]
    fn explicit_reuse_checks_require_repository_context(restrict in proptest::bool::ANY, number in 32u16..=33){
        let dir=tempfile::tempdir().unwrap();
        assert!(discover(dir.path(),restrict,&[number],&Default::default()).is_err());
    }
}
