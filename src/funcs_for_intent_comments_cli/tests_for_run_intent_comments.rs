//! Brace-only checks skip Python files before opening them.
use super::{Format, Worktree, default_boundaries, run_intent_comments};
const FIRST: &str = "a.py";
const SECOND: &str = "b.rs";
#[test]
fn default_checks_include_python() {
    let dir = tempfile::tempdir().unwrap();
    let tree = Worktree {
        root: dir.path().into(),
        sources: [FIRST.into(), SECOND.into()].into(),
    };
    let error = run_intent_comments(
        &tree,
        Format::Json,
        &default_boundaries(true),
        &default_boundaries(false),
    )
    .unwrap_err();
    assert!(error.to_string().starts_with(FIRST));
}
proptest::proptest! {
    #[test]
    fn only_python_boundaries_select_python(blank in proptest::bool::ANY,indent in proptest::bool::ANY,keywords in proptest::bool::ANY){
        let dir=tempfile::tempdir().unwrap();
        let tree=Worktree{root:dir.path().into(),sources:[FIRST.into(),SECOND.into()].into()};
        let mut settings=default_boundaries(false);
        settings.blank_line=blank;
        settings.indentation=indent;
        if !keywords {settings.keywords.clear();}
        let error=run_intent_comments(&tree,Format::Json,&default_boundaries(true),&settings).unwrap_err();
        assert!(error.to_string().starts_with(if blank||indent||keywords {FIRST}else{SECOND}));
    }
}
