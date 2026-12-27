//! Separate named declarations from aliases and inherent implementations.
use super::test_support_for_check_shared_items::*;
const DECLS: &str = "struct A; enum B {} type Alias=A; impl A {} impl Trait for (B) {}";

#[test]
fn only_trait_impls_are_error_candidates() {
    let items = source(DECLS).items;
    assert_eq!(items.types.len(), 2);
    assert_eq!(items.manual_errors.len(), 1);
    assert_eq!(items.manual_errors[0].target, "B");
    assert_eq!(items.ignored_ranges.len(), 2);
}

proptest::proptest! {
    #[test]
    fn preserves_declaration_order(n in 1usize..12) {
        let document: String = (0..n)
            .map(|i| format!("mod m{i} {{const K{i}:u8=0;}}"))
            .collect();
        let items = source(&document).items;
        assert!(
            items
                .constants
                .iter()
                .enumerate()
                .all(|(i, id)| *id == format!("K{i}").as_str())
        );
        assert_eq!(items.constants.len(), n);
    }
}
