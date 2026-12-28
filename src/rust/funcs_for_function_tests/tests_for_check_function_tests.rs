//! The workspace entry point respects source membership and explicit rule subsets.
use super::{Worktree, check_function_tests};
const PACKAGE: &str = "[package]\nname='fixture'\nversion='0.1.0'\n[lib]\npath='lib.rs'";
const MANIFEST: &str = "Cargo.toml";
const SOURCE: &str = "lib.rs";
const FUNCTION: &str = "fn f() {}";
const RULE: u16 = 94;
#[test]
fn target_outside_snapshot_does_not_generate_obligations() {
    let root = tempfile::tempdir().unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(root.path().join(MANIFEST)).unwrap(),
        PACKAGE.as_bytes(),
    )
    .unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(root.path().join(SOURCE)).unwrap(),
        FUNCTION.as_bytes(),
    )
    .unwrap();
    let snapshot = Worktree {
        root: root.path().into(),
        sources: Default::default(),
    };
    assert!(check_function_tests(&snapshot, &[RULE]).unwrap().is_empty());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(12))]
    #[test]
    fn selected_rule_reports_each_uncovered_function(count in 1..8usize,rule in 94u16..=95) {
        let root=tempfile::tempdir().unwrap();
        std::fs::write(root.path().join(MANIFEST),PACKAGE).unwrap();
        let source=(0..count).map(|i|format!("fn f{i}() {{}}\n")).collect::<String>();
        std::fs::write(root.path().join(SOURCE),source).unwrap();
        let snapshot=Worktree{root:root.path().into(),sources:[SOURCE.into()].into()};
        let rows=check_function_tests(&snapshot,&[rule]).unwrap();
        assert!(rows.iter().map(|r|r.line).eq(1..=count));
        assert!(rows.iter().all(|r|r.rule==if rule==94 {"RUST_FUNCTION_UNIT_TEST"} else {"RUST_FUNCTION_PROPERTY_TEST"}));
    }
}
