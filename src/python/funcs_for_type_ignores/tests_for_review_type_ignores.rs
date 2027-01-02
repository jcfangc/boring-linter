use super::*;
const INPUT: &str = "app.py";
const CODE: &str = "\u{feff}# type: ignore\r\nx = 1  # pyright: ignore[reportUnknownMemberType]";
#[test]
fn bom_and_crlf_keep_physical_sites() {
    let findings = review_type_ignores(Path::new(INPUT), CODE).unwrap();
    assert!(findings.iter().map(|row| row.line).eq([1, 2]));
}
proptest::proptest! {
    #[test]
    fn quoted_markers_are_never_comments(prefix in "[a-z]{0,32}",tool in "type|pyright") {
        let source=format!("x = '{prefix}# {tool}: ignore[code]'");
        assert!(review_type_ignores(Path::new(INPUT),&source).unwrap().is_empty());
    }
}
