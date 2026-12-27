//! A module path must resolve to exactly one source in the current snapshot.
use super::{Review, Worktree, test_support_for_review::tree};
use std::path::Path;
const BASE: &str = "src/tools";
#[test]
fn untracked_module_has_no_route() {
    assert!(
        Review::fixture(&tree())
            .child_file(Path::new(BASE))
            .is_none()
    );
}
proptest::proptest! {
    #[test]
    fn only_one_layout_can_win(flat in proptest::bool::ANY,legacy in proptest::bool::ANY) {
        let sources=[flat.then(||"src/tools.rs".into()),legacy.then(||"src/tools/mod.rs".into())].into_iter().flatten().collect();
        let snapshot=Worktree{sources,..tree()};
        let path=Review::fixture(&snapshot).child_file(Path::new(BASE));
        assert_eq!(path.is_some(),flat ^ legacy);
        if let Some(path)=path { assert!(snapshot.sources.contains(&path)); }
    }
}
