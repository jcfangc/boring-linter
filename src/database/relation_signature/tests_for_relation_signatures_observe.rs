use super::{test_support_for_operation::*, *};
#[test]
fn sql_read_registers_real_source() {
    let example = Example::default();
    let mut groups = RelationSignatures::new(true, true);
    let site = Site {
        path: Path::new(example.sql_path),
        inline: None,
        reasons: &LineReasons::default(),
    };
    groups.observe(&site, example.first_line, &statement());
    assert!(
        groups
            .operation(site.path)
            .unwrap()
            .names
            .contains_key(example.observed)
    );
    // boring:reason[51] The final lookup borrows the registry mutably after registering the statement.
}

proptest::proptest! {
    #[test]
    fn inline_sql_reports_rust_location(line in 2usize..5000) {
        let example = Example::default();
        let mut groups = RelationSignatures::new(true, true);
        let site = Site {
            path: Path::new(example.rust_path),
            inline: Some(line),
            reasons: &LineReasons::default(),
        };
        groups.observe(&site, example.first_line, &statement());
        let evidence = groups.diagnostics().next().unwrap().site;
        assert_eq!(evidence.line, line);
        assert_eq!(evidence.path, site.path);
    }
}
