//! Layout checks reject irrelevant paths before touching the filesystem.
use super::{Format, Worktree, run_rust_layout};
const HELPER: &str = "a.py";
const OWNER: &str = "type_item.rs";
#[test]
fn a_python_helper_is_not_a_rust_source() {
    let root = tempfile::tempdir().unwrap();
    let tree = Worktree {
        root: root.path().into(),
        sources: [HELPER.into(), OWNER.into()].into(),
    };
    assert!(
        run_rust_layout(&tree, Format::Json)
            .unwrap_err()
            .to_string()
            .starts_with(OWNER)
    );
}
proptest::proptest! {
    #[test]
    fn first_bad_type_owner_is_identified(name in "[a-z]{1,10}"){
        let root=tempfile::tempdir().unwrap();
        let owner=format!("type_{name}.rs");
        std::fs::write(root.path().join(&owner),"struct {").unwrap();
        let tree=Worktree{root:root.path().into(),sources:["a/type_unused.py".into(),owner.clone().into()].into()};
        let error=run_rust_layout(&tree,Format::Json).unwrap_err();
        assert!(error.to_string().starts_with(&owner));
    }
}
