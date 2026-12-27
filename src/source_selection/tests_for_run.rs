//! File errors identify the selected source and rejected paths are never opened.
use super::{Format, Worktree, run};
use std::io;
const FILE: &str = "unreadable.rs";
#[test]
fn missing_source_has_a_relative_diagnostic() {
    let root = tempfile::tempdir().unwrap();
    let tree = Worktree {
        root: root.path().into(),
        sources: [FILE.into()].into(),
    };
    let error = run(&tree, Format::Json, |_| true, |_, _| Ok(Default::default())).unwrap_err();
    assert!(error.to_string().contains(FILE));
}
proptest::proptest! {
    #[test]
    fn rejected_and_sql_paths_are_not_read(name in "[a-z]{1,10}") {
        let root=tempfile::tempdir().unwrap();
        let accepted=format!("z{name}.py");
        std::fs::write(root.path().join(&accepted),"included").unwrap();
        let tree=Worktree{root:root.path().into(),sources:["a.sql".into(),"b.rs".into(),accepted.clone().into()].into()};
        let error=run(&tree,Format::Json,|p|!p.ends_with("b.rs"),|_,text|Err(io::Error::other(text.to_owned()))).unwrap_err();
        assert_eq!(error.to_string(),format!("{accepted}: included"));
    }
}
