//! Index path occurrences in nested generics and field types.
use super::test_support_for_check_shared_items::*;
const FIELDS: &str = "struct Request{a: Box<types::Name>, b: Name}";

#[test]
fn preserves_field_and_generic_occurrences() {
    let items = source(FIELDS).items;
    assert_eq!(items.identifiers["Name"].len(), 2);
    assert_eq!(items.identifiers["types"].len(), 1);
}

proptest::proptest! {
    #[test]
    fn repeated_segments_preserve_positions(n in 1usize..16) {
        let text = format!("fn f(){{ {} }}", "let _ = thing::VALUE;".repeat(n));
        let items = source(&text).items;
        let spans = &items.identifiers["VALUE"];
        assert_eq!(spans.len(), n);
        assert!(
            spans
                .iter()
                .map(|span| span.byte_range().start)
                .eq(text.match_indices("VALUE").map(|p| p.0))
        );
    }
}
