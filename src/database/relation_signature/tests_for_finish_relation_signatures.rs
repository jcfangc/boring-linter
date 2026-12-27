use super::{test_support_for_operation::*, *};
#[test]
fn scan_reports_directory_and_missing_source() {
    let example = Example::default();
    let report = crate::database::scan(&[Path::new(example.sql_path)], &[RULE], None, |_| {
        // Supply the mismatched query directly so the scan exercises final reporting without disk I/O.
        Ok(example.statement.to_owned())
    })
    .unwrap();
    assert_eq!(report.diagnostics.len(), 1);
    assert!(report.diagnostics[0].cause.contains(example.declared));
    assert!(report.diagnostics[0].cause.contains(example.observed));
}

proptest::proptest! {
    #[test]
    fn final_report_preserves_statement_position(blank in 0usize..24) {
        let example = Example::default();
        let source = format!("{}{}", "\n".repeat(blank),example.statement);
        let report =
            crate::database::scan(&[Path::new(example.sql_path)], &[RULE], None, |_| Ok(source.clone())).unwrap();
        assert_eq!(report.diagnostics.len(), 1);
        assert_eq!(report.diagnostics[0].line, blank + 1);
    }
}
