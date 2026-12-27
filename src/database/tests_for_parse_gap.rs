use super::test_support_for_scan::verify;
const PATH: &str = "orders.sql";
const GAP: u16 = 60;
const SECOND: &[usize] = &[2];

#[test]
fn failed_statement_cannot_prove_a_header_is_stale() {
    const BROKEN: &str = r#"-- boring:table {"name":"t","purpose":"Store receipts","facts":["id"],"derived":[],"references":[]}
CREATE TABLE t (id int ???);"#;
    const TABLE: u16 = 53;
    let path = std::path::Path::new(PATH);
    let result = super::scan(&[path], &[TABLE, GAP], None, |_| Ok(BROKEN.to_owned())).unwrap();
    let rows = result.diagnostics;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].rule, crate::rules::by_number(GAP).unwrap().code);
    assert_eq!(rows[0].line, 2);
}

proptest::proptest! {
    #[test]
    fn unknown_statement_breaks_adjacency(name in "tbl_[a-z]{1,10}") {
        let sql = format!("TABLE {name};\nBROKEN SQL;\nDELETE FROM {name}");
        let path = std::path::Path::new(PATH);
        let result = super::scan(&[path], &[58, GAP], None, |_| Ok(sql.clone())).unwrap();
        assert_eq!(result.diagnostics.len(), 1);
        verify(PATH, &sql, GAP, SECOND);
    }
}
