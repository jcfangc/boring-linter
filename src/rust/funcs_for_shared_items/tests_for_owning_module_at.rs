//! Ambiguity at a shallower depth cannot overrule a unique deepest owner.
use super::test_support_for_check_shared_items::*;
use super::*;
const DOC: &str = "mod inner { fn body() {} }";
const INNER: usize = 1;
const TIE: usize = 2;

#[test]
fn inline_body_beats_tied_file_roots() {
    let mut file = source(DOC);
    let item = syn::parse_str::<syn::ItemMod>(DOC).unwrap();
    let braces = item.content.unwrap().0;
    file.modules.push(range(file.path, TIE));
    file.modules.push(ModuleRange {
        depth: INNER,
        body: Some(braces.span.join()),
        ..range(file.path, INNER)
    });
    assert!(file.owning_module_at(at(DOC, "mod")).is_none());
    assert_eq!(file.owning_module_at(at(DOC, "body")).unwrap().id, INNER);
    // boring:reason[51] The document must retain both tied roots until its more specific inline range is installed.
}

proptest::proptest! {
    #[test]
    fn unique_maximum_wins_regardless_of_order(
        depths in proptest::collection::vec(0usize..6, 1..12),
    ) {
        let mut file = source(DOC);
        file.modules = depths
            .iter()
            .enumerate()
            .map(|(i, depth)| ModuleRange {
                depth: *depth,
                ..range(file.path, i)
            })
            .collect();
        let best = depths.iter().max().unwrap();
        let expected = depths.iter().filter(|d| *d == best).count() == 1;
        assert_eq!(
            file.owning_module_at(at(DOC, "inner")).map(|m| m.depth),
            expected.then_some(*best)
        );
    }
}
