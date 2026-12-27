//! Language defaults agree on indentation but differ on declarations and braces.
use super::default_boundaries;
#[test]
fn rust_and_python_have_distinct_declaration_markers() {
    assert_eq!(
        default_boundaries(true).keywords,
        ["struct", "enum", "trait"]
    );
    assert_eq!(default_boundaries(false).keywords, ["class"]);
}
proptest::proptest! {
    #[test]
    fn customization_is_local_to_the_returned_settings(rust in proptest::bool::ANY,name in "[A-Z]{1,8}"){
        let mut settings=default_boundaries(rust);
        settings.keywords.push(name.clone());
        let fresh=default_boundaries(rust);
        assert!(!fresh.keywords.contains(&name));
        assert_eq!(fresh.brace,rust);
        assert!(fresh.blank_line && fresh.indentation);
        assert_eq!(fresh.indent_depth.get(),2);
        assert_eq!(fresh.indent_width.get(),4);
    }
}
