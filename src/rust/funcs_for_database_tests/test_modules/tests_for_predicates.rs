//! Parsing a list preserves order and supports the legal trailing delimiter.
use super::{Evidence, predicates};
use syn::parse::Parser;
const LIST: &str = "test, not(test), feature = \"storage\",";
#[test]
fn unknown_flags_do_not_consume_adjacent_predicates() {
    let args = predicates::<true>.parse_str(LIST).unwrap();
    assert!(
        args.into_iter()
            .eq([Evidence::Direct, Evidence::Absent, Evidence::Unverified])
    );
}
proptest::proptest! {
    #[test]
    fn list_length_matches_operand_count(count in 0..20usize) {
        let input="all(),".repeat(count);
        let args=predicates::<false>.parse_str(&input).unwrap();
        assert_eq!(args.len(),count);
        assert!(args.iter().all(|value| *value==Evidence::Direct));
    }
}
