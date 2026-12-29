use super::*;
use boring_linter::git_worktree::Worktree;
const REQUEST: &[u16] = &[28, 44, 49, 52, 67, 72, 74, 76, 79, 106, 107];
const CONVENTIONS: &[u16] = &[28, 44, 49, 52, 67, 74, 106, 107];
const MANIFEST: &str = "pyproject.toml";
const PY: &str = "script.py";
const CONTENT: &str = "[project]";
#[test]
fn explicit_sqlx_workflows_still_need_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let tree = Worktree {
        root: dir.path().to_owned(),
        sources: Default::default(),
    };
    let database = DatabaseSources::default();
    let tests = rust::DatabaseTestReview::default();
    assert_eq!(
        enabled(&tree, &[], REQUEST, true, false, &database, &tests),
        CONVENTIONS
    );
    assert!(enabled(&tree, &[], &[], true, false, &database, &tests).is_empty());
    std::io::Write::write_all(
        &mut std::fs::File::create_new(dir.path().join(MANIFEST)).unwrap(),
        CONTENT.as_bytes(),
    )
    .unwrap();
    assert_eq!(
        enabled(&tree, &[Path::new(PY)], &[], false, true, &database, &tests),
        [28, 44, 49, 52, 74, 106, 107]
    );
}
proptest::proptest! {
    #[test]
    fn dependency_and_migration_evidence_are_independent(dependency in proptest::bool::ANY, migrations in proptest::bool::ANY, selected in proptest::sample::select(vec![72u16,76,79])) {
        let tree = Worktree {root:Default::default(), sources:Default::default()};
        let mut tests = rust::DatabaseTestReview::default();
        tests.sqlx_dependency = dependency;
        tests.sqlx_migrations = migrations;
        let actual = enabled(&tree,&[],&[selected],false,true,&DatabaseSources::default(),&tests);
        let applies = if selected == 79 {migrations} else {dependency};
        assert!(actual.into_iter().eq(applies.then_some(selected)));
    }
}
