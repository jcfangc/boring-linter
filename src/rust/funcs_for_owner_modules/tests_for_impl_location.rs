//! Only unique local Self definitions justify implementation moves.
use super::test_support_for_crate_modules::*;
use super::*;
const ROOT: usize = 0;
const LINE: usize = 1;
const NAME: &str = "item";
const ORIGINAL: u64 = 0;
const FOREIGN: u64 = 4;

#[test]
fn unresolved_alternative_blocks_a_move() {
    let mut graph = tree();
    let owner = append(&mut graph, ROOT, NAME);
    graph.definitions.insert(
        definition(ORIGINAL),
        TypeOwner {
            module: owner,
            name: NAME.into(),
        },
    );
    let implementation = Implementation {
        line: LINE,
        // boring:reason[24] Two candidates test ambiguity between a local and an external owner.
        resolved: vec![definition(ORIGINAL), definition(FOREIGN)],
    };
    assert!(graph.impl_location(ROOT, &implementation).is_none());
    // boring:reason[51] Register the local definition before checking its unresolved alternative.
}

proptest::proptest! {
    #[test]
    fn repeating_the_same_resolution_does_not_change_ownership(
        repeats in 1usize..10,
        inside in proptest::bool::ANY,
    ) {
        let mut graph = tree();
        let owner = append(&mut graph, ROOT, NAME);
        graph.definitions.insert(
            definition(ORIGINAL),
            TypeOwner {
                module: owner,
                name: NAME.into(),
            },
        );
        let site = append(
            &mut graph,
            if inside { owner } else { ROOT },
            "implementation",
        );
        let implementation = Implementation {
            line: LINE,
            resolved: (0..repeats).map(|_| definition(ORIGINAL)).collect(),
        };
        assert_eq!(graph.impl_location(site, &implementation).is_none(), inside);
    }
}
