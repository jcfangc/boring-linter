//! Traversal starts with the current module and terminates at the crate.
use super::test_support_for_crate_modules::*;
const ROOT: usize = 0;

#[test]
fn root_has_no_parent() {
    assert!(tree().ancestors(ROOT).eq([ROOT]));
}

proptest::proptest! {
    #[test]
    fn sibling_branches_never_appear(depth in 0usize..50) {
        let mut graph = tree();
        let mut chain = vec![ROOT];
        let mut parent = ROOT;
        for _ in 0..depth {
            append(&mut graph, parent, "sibling");
            parent = append(&mut graph, parent, "inside");
            chain.push(parent);
        }
        assert!(graph.ancestors(parent).eq(chain.into_iter().rev()));
    }
}
