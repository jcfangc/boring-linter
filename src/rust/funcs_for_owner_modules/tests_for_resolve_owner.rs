//! Compare the streaming lookup with an exhaustive ancestor-chain ranking.
use super::test_support_for_crate_modules::*;
const ROOT: usize = 0;
const TARGET: &str = "parse";
const REQUEST: &str = "tests_for_parse";
const BRANCH: &str = "branch";

#[test]
fn later_nearer_owner_overrides_an_earlier_tie() {
    let mut graph = tree();
    append(&mut graph, ROOT, TARGET);
    append(&mut graph, ROOT, TARGET);
    let branch = append(&mut graph, ROOT, BRANCH);
    let request = append(&mut graph, branch, REQUEST);
    assert!(graph.resolve_owner(request, TARGET).is_none());
    let near = append(&mut graph, branch, TARGET);
    assert_eq!(graph.resolve_owner(request, TARGET), Some(near));
    // boring:reason[51] Add the nearer declaration only after observing the ambiguous graph.
}

proptest::proptest! {
    #[test]
    fn matches_explicit_path_ranking(
        edges in proptest::collection::vec((0usize..40, proptest::bool::ANY), 1..36),
        pick in 0usize..50,
    ) {
        let mut graph = tree();
        let mut paths = vec![vec![ROOT]];
        for (choice, matched) in edges {
            let parent = choice % paths.len();
            let id = append(&mut graph, parent, if matched { TARGET } else { BRANCH });
            let mut path = paths[parent].clone();
            path.push(id);
            paths.push(path);
        }
        let request = 1 + pick % (paths.len() - 1);
        let parent = &paths[request][..paths[request].len() - 1];
        let mut matches = Vec::new();
        for (id, path) in paths.iter().enumerate() {
            if path.contains(&request) || graph.modules[id].name != TARGET {
                continue;
            }
            let common = parent.iter().zip(path).take_while(|(a, b)| a == b).count();
            matches.push(((parent.len() - common, path.len() - common), id));
        }
        matches.sort_unstable();
        let expected = matches
            .first()
            .filter(|best| matches.iter().filter(|m| m.0 == best.0).count() == 1)
            .map(|m| m.1);
        assert_eq!(graph.resolve_owner(request, TARGET), expected);
    }
}
