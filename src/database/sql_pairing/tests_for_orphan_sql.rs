use std::path::Path;
const RULE: u16 = 73;
const FILE: &str = "src/databases/query/t/read.sql";
const SQL: &str = "SELECT * FROM t";
#[test]
fn partial_input_does_not_prove_absence() {
    let report =
        crate::database::scan(&[Path::new(FILE)], &[RULE], None, |_| Ok(SQL.to_owned())).unwrap();
    assert!(report.diagnostics.is_empty());
}
proptest::proptest! {
    #[test]
    fn wrong_directory_cannot_cover_orphan(dir in "other_[a-z]{1,7}") {
        let other = format!("{dir}/read.rs");
        let paths = [Path::new(FILE),Path::new(&other)];
        let result = crate::database::scan(&paths,&[RULE],Some(Path::new(".")),|idx| Ok(if idx==0 {SQL.into()} else {String::new()})).unwrap();
        let rows = result.diagnostics;
        assert_eq!(rows.len(),1);
        assert_eq!(rows[0].path,paths[0]);
        assert_eq!(rows[0].line,1);
    }
}
