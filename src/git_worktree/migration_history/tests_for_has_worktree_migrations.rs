//! The current filesystem decides whether a nested owner is a crate.
use super::{Path, has_worktree_migrations};
#[test]
fn an_empty_selection_is_inactive() {
    let temp = tempfile::tempdir().unwrap();
    assert!(!has_worktree_migrations(temp.path(), &[]).unwrap());
}
proptest::proptest! {
    #[test]
    fn only_a_regular_manifest_counts(name in "crate_[a-z]{1,8}",file in proptest::bool::ANY){
        let temp=tempfile::tempdir().unwrap();
        let root=temp.path();
        let owner=root.join(&name);
        std::fs::create_dir(&owner).unwrap();
        let manifest=owner.join("Cargo.toml");
        if file {std::fs::write(manifest, "").unwrap();}else{std::fs::create_dir(manifest).unwrap();}
        let migration=format!("{name}/migrations/a.sql");
        proptest::prop_assert_eq!(has_worktree_migrations(root,&[Path::new(&migration)]).unwrap(),file);
    }
}
