//! Probe failures and migration visibility depend on the requested checks.
use super::{DatabaseTestReview, Worktree};
const MANIFEST_NAME: &str = "Cargo.toml";
const BROKEN: &str = "[";
const RUNNER: u16 = 97;
#[test]
fn explicit_sqlx_probe_propagates_metadata_errors() {
    let root = tempfile::tempdir().unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(root.path().join(MANIFEST_NAME)).unwrap(),
        BROKEN.as_bytes(),
    )
    .unwrap();
    let tree = Worktree {
        root: root.path().into(),
        sources: Default::default(),
    };
    assert!(DatabaseTestReview::inspect(&tree, false, &[RUNNER], &[]).is_err());
    assert!(DatabaseTestReview::inspect(&tree, false, &[], &[]).is_ok());
}
proptest::proptest! {
    #[test]
    fn only_exact_migration_boundaries_hide_the_suite(suffix in "[a-z]{0,5}") {
        let root=tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("migrations")).unwrap();
        let tree=Worktree {root:root.path().into(),sources:Default::default()};
        let skip=[format!("migrations{suffix}").into()];
        let result=DatabaseTestReview::inspect(&tree,false,&[63],&skip).unwrap();
        assert_eq!(result.findings.len(),usize::from(!suffix.is_empty()));
    }
}
