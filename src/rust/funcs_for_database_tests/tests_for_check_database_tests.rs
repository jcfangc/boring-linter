//! The public entry point checks databases without a required configuration file.
use super::{Worktree, check_database_tests};
const FILE: &str = "databases/query/a/find.sql";
#[test]
fn sql_only_source_also_requires_a_test() {
    let root = tempfile::tempdir().unwrap();
    let tree = Worktree {
        root: root.path().into(),
        sources: [FILE.into()].into(),
    };
    let result = check_database_tests(&tree, false, &[]).unwrap();
    assert_eq!(result.findings.len(), 1);
    assert_eq!(result.findings[0].rule, "DATABASE_OPERATION_TEST");
}
proptest::proptest! {
    #[test]
    fn unrelated_paths_do_not_create_claims(name in "[a-z]+",restricted in proptest::bool::ANY) {
        let root=tempfile::tempdir().unwrap();
        let tree=Worktree {root:root.path().into(),sources:[format!("src/{name}.rs").into()].into()};
        let result=check_database_tests(&tree,restricted,&[]).unwrap();
        assert!(result.findings.is_empty());
        assert!(result.enabled.is_empty());
    }
}
