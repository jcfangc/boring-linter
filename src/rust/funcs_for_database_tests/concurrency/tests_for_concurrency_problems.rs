//! Resolve collisions in a temporary copy of the orders package.
use super::{DatabaseTestReview, Worktree};
use std::path::Path;
const CASE: &str = "tests/projects/check_rule_92/orders";
const LIB: &str = "src/lib.rs";
const MANIFEST: &str = "Cargo.toml";
const SRC: &str = "src";
const FIRST: &str = "src/databases/mutation/orders/confirm.rs";
const SECOND: &str = "databases/mutation/orders/confirm.sql";
#[test]
fn distinct_roots_must_not_share_a_test() {
    let root = tempfile::tempdir().unwrap();
    let case = Path::new(env!("CARGO_MANIFEST_DIR")).join(CASE);
    std::fs::create_dir(root.path().join(SRC)).unwrap();
    std::io::copy(
        &mut std::fs::File::open(case.join(MANIFEST)).unwrap(),
        &mut std::fs::File::create_new(root.path().join(MANIFEST)).unwrap(),
    )
    .unwrap();
    std::io::copy(
        &mut std::fs::File::open(case.join(LIB)).unwrap(),
        &mut std::fs::File::create_new(root.path().join(LIB)).unwrap(),
    )
    .unwrap();
    let tree = Worktree {
        root: root.path().into(),
        sources: [FIRST.into(), SECOND.into()].into(),
    };
    let errors = DatabaseTestReview::concurrency_problems(&tree, &tree.sources).unwrap();
    assert_eq!(errors.len(), 2);
    assert!(
        errors
            .values()
            .all(|message| message.contains("Multiple sources"))
    );
}
proptest::proptest! {
    #[test]
    fn sql_only_projects_do_not_require_cargo_targets(name in "[a-z]+") {
        let root=tempfile::tempdir().unwrap();
        let tree=Worktree {root:root.path().into(),sources:[format!("databases/mutation/{name}/set.sql").into()].into()};
        assert!(DatabaseTestReview::concurrency_problems(&tree,&tree.sources).unwrap().is_empty());
    }
}
