//! Prefix handling and universal newlines must agree with the parser.
use super::{Cow, normalize};

#[test]
fn strips_only_the_initial_bom_and_preserves_blank_lines() {
    assert_eq!(normalize("\u{feff}α\r\n\rβ\n\u{feff}"), "α\n\nβ\n\u{feff}");
    assert!(matches!(normalize("\u{feff}α\n"), Cow::Borrowed(_)));
}

proptest::proptest! {
    #[test]
    fn mixed_endings_preserve_each_nonempty_line(body in "[a-z]{1,8}", endings in proptest::collection::vec(0..3usize,0..30)){
        let raw=endings.iter().map(|&i|format!("{}{}", body, ["\r","\n","\r\n"][i])).collect::<String>();
        proptest::prop_assert_eq!(normalize(&raw), format!("{body}\n").repeat(endings.len()));
    }
}
