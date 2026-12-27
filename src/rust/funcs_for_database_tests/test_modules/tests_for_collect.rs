//! A Cargo target needs the built-in harness, an enabled test and an included source.
use super::{CargoPackage, CargoTarget, TestModules, Worktree};
use std::path::Path;
const TARGET: &str = "suite.rs";
#[test]
fn a_synthetic_root_has_no_executable_targets() {
    let tree = Worktree {
        root: Default::default(),
        sources: [TARGET.into()].into(),
    };
    let graph = TestModules::collect(&tree, None).unwrap();
    assert!(graph.problem(Path::new(TARGET)).is_some());
}
proptest::proptest! {
    #[test]
    fn cargo_and_snapshot_must_both_enable_the_suite(included in proptest::bool::ANY,enabled in proptest::bool::ANY,builtin in proptest::bool::ANY) {
        let root=tempfile::tempdir().unwrap();
        let manifest_path=root.path().join("Cargo.toml");
        std::fs::write(&manifest_path,format!("[[test]]\nname='suite'\nharness={builtin}")).unwrap();
        let src_path=root.path().join(TARGET);
        std::fs::write(&src_path,"#[test] fn covers() {}").unwrap();
        let target=CargoTarget{name:"suite".into(),src_path,kind:vec!["test".into()],test:enabled,required_features:vec![]};
        let package=CargoPackage{name:"p".into(),manifest_path,targets:vec![target],dependencies:vec![]};
        let tree=Worktree {root:root.path().into(),sources:included.then(||TARGET.into()).into_iter().collect()};
        let graph=TestModules::collect(&tree,Some(&package)).unwrap();
        assert_eq!(graph.problem(Path::new(TARGET)).is_none(),included && enabled && builtin);
    }
}
