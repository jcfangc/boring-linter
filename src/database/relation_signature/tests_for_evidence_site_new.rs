use super::{test_support_for_operation::*, *};
const SOURCE: &str = "// boring:reason[71] Legacy view supplies the display labels.\ncall()";
#[test]
fn inline_line_selects_the_reason() {
    let example = Example::default();
    let reasons = LineReasons::new(SOURCE, std::iter::once(example.first_line));
    let site = Site {
        path: Path::new(example.rust_path),
        inline: Some(example.second_line),
        reasons: &reasons,
    };
    assert!(EvidenceSite::new(&site, example.first_line).explained);
}

proptest::proptest! {
    #[test]
    fn standalone_preserves_sql_location(line in 1usize..10000) {
        let example = Example::default();
        let site = Site {
            path: Path::new(example.sql_path),
            inline: None,
            reasons: &LineReasons::default(),
        };
        let evidence = EvidenceSite::new(&site, line);
        assert_eq!(evidence.line, line);
        assert_eq!(evidence.path, site.path);
        assert!(!evidence.explained);
    }
}
