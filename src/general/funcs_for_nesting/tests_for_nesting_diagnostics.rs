use super::*;
const FILE: &str = "cases.rs";
const LIMIT: usize = 3;
#[test]
fn report_each_line_once_in_source_order() {
    // boring:reason[24] Simulate an out-of-order visitor with one duplicate site.
    let lines = vec![7, 2, 7];
    let rows = nesting_diagnostics(Path::new(FILE), lines, LIMIT);
    assert!(rows.iter().map(|row| row.line).eq([2, 7]));
    assert!(rows.iter().all(|row| row.rule == "NESTING_DEPTH"
        && row.path == Path::new(FILE)
        && row.cause.ends_with("3.")));
}
proptest::proptest! {
    #[test]
    fn repeating_a_site_cannot_multiply_reports(line in 1usize..1000, count in 1usize..32) {
        let rows = nesting_diagnostics(Path::new(FILE), vec![line;count], LIMIT);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].line, line);
    }
}
