use super::*;
const QUERY: &str = "src/databases/query/apples/read.sql";
const WRITE: &str = "DELETE FROM apples;";
#[test]
fn explicit_writes_are_visible_in_partial_scans() {
    let result =
        crate::database::scan(&[Path::new(QUERY)], &[RULE], None, |_| Ok(WRITE.to_owned()))
            .unwrap();
    assert_eq!(result.diagnostics.len(), 1);
    assert!(result.diagnostics[0].cause.contains("DELETE"));
}
proptest::proptest! {
    #[test]
    fn neutral_prelude_does_not_move_the_write_to_line_one(lines in 1usize..12) {
        let sql = format!("{}{WRITE}","BEGIN;\n".repeat(lines));
        let result = crate::database::scan(&[Path::new(QUERY)],&[RULE],None,|_|Ok(sql.clone())).unwrap();
        assert_eq!(result.diagnostics[0].line,lines+1);
    }
}
