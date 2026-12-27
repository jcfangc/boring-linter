//! A visible empty migration directory distinguishes suite discovery from a skipped probe.
use super::{Worktree, review};
const MIGRATIONS: &str = "migrations";
const SUITE: u16 = 63;

#[test]
fn empty_directory_still_needs_a_suite_unless_excluded() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join(MIGRATIONS)).unwrap();
    let tree = Worktree {
        root: root.path().to_owned(),
        sources: Default::default(),
    };
    assert_eq!(
        review(&tree, false, &[SUITE], &[]).unwrap().findings.len(),
        1
    );
    assert!(
        review(&tree, false, &[SUITE], &[MIGRATIONS.into()])
            .unwrap()
            .findings
            .is_empty()
    );
}

proptest::proptest! {
    #[test]
    fn unrelated_rules_never_require_a_valid_manifest(id in 1u16..61, restricted in proptest::bool::ANY) {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("Cargo.toml"), "[").unwrap();
        let tree = Worktree { root: root.path().to_owned(), sources: Default::default() };
        let report = review(&tree,restricted,&[id],&[]).unwrap();
        assert!(report.enabled.is_empty() && report.findings.is_empty());
        assert!(!report.sqlx_dependency && !report.sqlx_migrations);
    }
}
