//! Span containment uses a half-open interval in protocol coordinates.
use super::test_support_for_check_shared_items::*;
use super::*;
const DOC: &str = "const NAME:u8=2;";

#[test]
fn excludes_the_delimiter_after_a_name() {
    let items = source(DOC).items;
    let span = items.constants.first().unwrap().span();
    assert!(contains(DOC, span, at(DOC, "NAME")));
    assert!(!contains(DOC, span, at(DOC, ":")));
}

proptest::proptest! {
    #[test]
    fn accepts_exactly_the_identifier_columns(size in 1usize..20, col in 0u64..35) {
        let text = format!("const {}:u8=0;", "N".repeat(size));
        let span = source(&text).items.constants[0].span();
        assert_eq!(
            contains(
                &text,
                span,
                Position {
                    line: 0,
                    character: col
                }
            ),
            (6..6 + size as u64).contains(&col)
        );
    }
}
