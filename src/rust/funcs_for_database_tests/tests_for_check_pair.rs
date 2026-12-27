//! Structural errors take precedence over uncertain Cargo wiring.
use super::{Pair, TestProblem, Worktree, check_pair};
use std::path::Path;
const RESERVED_PATH: &str = "member/tests/migrations/tests_for_all_migrations.rs";
const OWNER: &str = "member/migrations/all_migrations.sql";
const MIGRATION_RULE: u16 = 62;

#[test]
fn a_reserved_name_never_reaches_the_graph() {
    let tree = Worktree {
        root: Default::default(),
        sources: Default::default(),
    };
    let pair = Pair {
        // boring:reason[24] One owned path represents the single claimant required to isolate the reserved-name failure.
        owners: vec![OWNER.into()],
        present: true,
    };
    let mut graph = None;
    let problem = check_pair(
        &tree,
        None,
        &mut graph,
        MIGRATION_RULE,
        Path::new(RESERVED_PATH),
        &pair,
    )
    .unwrap();
    assert!(matches!(problem,Some(TestProblem::Required(message)) if message.contains("reserved")));
    assert!(graph.is_none());
    // boring:reason[51] The cache must be observed after the call to distinguish early rejection from failed discovery.
}

proptest::proptest! {
    #[test]
    fn only_a_complete_unique_pair_reads_the_graph(count in 0..6usize, present in proptest::bool::ANY) {
        let tree = Worktree { root: Default::default(), sources: Default::default() };
        let pair = Pair { owners: (0..count).map(|n|format!("{n}.rs").into()).collect(), present };
        let mut graph = None;
        let problem = check_pair(&tree,None,&mut graph,61,Path::new("tests_for_x.rs"),&pair).unwrap();
        assert_eq!(graph.is_some(),count==1 && present);
        assert!(matches!(problem,Some(TestProblem::Required(_))));
    }
}
