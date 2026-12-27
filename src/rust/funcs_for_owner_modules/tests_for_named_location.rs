//! A dedicated test module must identify its immediate production owner.
use super::test_support_for_crate_modules::*;
const ROOT: usize = 0;
const GENERIC: &str = "tests";

#[test]
fn generic_test_buckets_get_a_concrete_repair() {
    let mut graph = tree();
    let id = append(&mut graph, ROOT, GENERIC);
    assert!(
        graph
            .named_location(id)
            .unwrap()
            .contains("tests_for_<target>")
    );
    // boring:reason[51] The fixture adds a single test bucket to its crate.
}

proptest::proptest! {
    #[test]
    fn only_matching_direct_parent_gets_a_free_test_module(
        target in "owner[a-z]{1,8}",
        direct in proptest::bool::ANY,
    ) {
        let mut graph = tree();
        let owner = append(&mut graph, ROOT, &target);
        let id = append(
            &mut graph,
            if direct { owner } else { ROOT },
            &format!("tests_for_{target}"),
        );
        assert_eq!(graph.named_location(id).is_none(), direct);
    }
}
