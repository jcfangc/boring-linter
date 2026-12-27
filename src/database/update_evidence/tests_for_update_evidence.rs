use super::*;
use std::path::Path;
const PATH: &str = "src/databases/mutation/t/change.sql";
const SQL: &str = "UPDATE t SET a=$1,b=b+1";
#[test]
fn calculation_selection_excludes_parameter_diagnostics() {
    let report = crate::database::scan(&[Path::new(PATH)], &[UNGUARDED_RULE], None, |_| {
        // Supply both kinds of assignments to test independent selection.
        Ok(SQL.to_owned())
    })
    .unwrap();
    assert_eq!(report.diagnostics.len(), 1);
    assert!(report.diagnostics[0].cause.contains("recalculates b"));
}
proptest::proptest! {
    #[test]
    fn both_groups_keep_update_line(blank in 0usize..24) {
        let sql = format!("{}{SQL}", "\n".repeat(blank));
        let report = crate::database::scan(&[Path::new(PATH)], &[OVERWRITE_RULE, UNGUARDED_RULE], None, |_| Ok(sql.clone())).unwrap();
        assert_eq!(report.diagnostics.len(), 2);
        assert!(report.diagnostics.iter().all(|d| d.line == blank+1));
    }
}
