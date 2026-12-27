//! Single-language checks must not read an earlier file from the other language.
use super::{Format, SourceCommand, Worktree};
const WRONG: &str = "a.py";
const SELECTED: &str = "z.rs";
#[test]
fn rust_results_open_only_rust_sources() {
    let dir = tempfile::tempdir().unwrap();
    let tree = Worktree {
        root: dir.path().into(),
        sources: [WRONG.into(), SELECTED.into()].into(),
    };
    let error = SourceCommand::RustResults
        .run(&tree, Format::Json)
        .unwrap_err();
    assert!(error.to_string().starts_with(SELECTED));
}
proptest::proptest! {
    #[test]
    fn string_commands_report_the_selected_missing_source(python in proptest::bool::ANY,n in 1..12usize){
        let dir=tempfile::tempdir().unwrap();
        let ext=if python {"py"}else{"rs"};
        let selected=format!("z{n}.{ext}");
        let other=if python {"a.rs"}else{"a.py"};
        let tree=Worktree{root:dir.path().into(),sources:[other.into(),selected.clone().into()].into()};
        let command=if python {SourceCommand::PythonStrings(n.try_into().unwrap())}else{SourceCommand::RustStrings(n.try_into().unwrap())};
        assert!(command.run(&tree,Format::Json).unwrap_err().to_string().starts_with(&selected));
    }
}
