//! Package boundaries and missing sides survive collection.
use super::{Worktree, collect};
use std::path::Path;
const ROOT: &str = "";
const ORPHAN: &str = "tests/databases/query/a/tests_for_find.rs";
#[test]
fn orphan_is_visible_without_an_implementation() {
    let tree = Worktree {
        root: Default::default(),
        sources: [ORPHAN.into()].into(),
    };
    let pairs = collect(&tree, Path::new(ROOT), false, false);
    let pair = pairs.values().next().unwrap();
    assert!(pair.present && pair.owners.is_empty());
}
proptest::proptest! {
    #[test]
    fn nested_src_package_owns_its_operations(name in "[a-z]+", separate in proptest::bool::ANY, migrations in proptest::bool::ANY) {
        let source = format!("src/databases/query/{name}/find.rs");
        let tree=Worktree {root:Default::default(), sources:[source.into()].into()};
        let pairs=collect(&tree,Path::new(ROOT),separate,migrations);
        assert_eq!(pairs.len(),usize::from(!separate)+usize::from(migrations));
        assert!(pairs.values().all(|pair| !pair.present && pair.owners.len()==1));
    }
}
