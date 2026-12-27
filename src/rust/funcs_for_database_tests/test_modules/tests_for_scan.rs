//! Reachability follows snapshot membership and the strongest available route.
use super::{Evidence, Module, TestModules, Worktree, scan};
use std::path::Path;
const MISSING: &str = "not_on_disk.rs";
#[test]
fn excluded_sources_are_never_opened() {
    let tree = Worktree {
        root: Default::default(),
        sources: Default::default(),
    };
    let entry = Module {
        file: MISSING.into(),
        directory: Default::default(),
        wiring: Evidence::Direct,
    };
    let mut graph = TestModules::default();
    scan(&tree, &mut [entry].into(), &mut graph).unwrap();
    assert!(graph.files.is_empty());
    // boring:reason[51] Inspect the graph immediately after discovery to ensure it gained no excluded entries.
}
proptest::proptest! {
    #[test]
    fn direct_route_wins_regardless_of_stack_order(routes in proptest::collection::vec(proptest::bool::ANY,1..7)) {
        let root=tempfile::tempdir().unwrap();
        let file="test.rs";
        std::fs::write(root.path().join(file),"#[test] fn covered() {}").unwrap();
        let tree=Worktree {root:root.path().into(),sources:[file.into()].into()};
        let mut pending=routes.iter().map(|enabled|Module{file:file.into(),directory:Default::default(),wiring:if *enabled {Evidence::Direct} else {Evidence::Unverified}}).collect();
        let mut graph=TestModules::default();
        scan(&tree,&mut pending,&mut graph).unwrap();
        assert!(pending.is_empty());
        assert_eq!(graph.problem(Path::new(file)).is_none(),routes.contains(&true));
    }
}
