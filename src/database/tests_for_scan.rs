use super::scan;
use std::path::Path;
const RULE: u16 = 58;
const INPUT: &str = "run.sql";
const IGNORED: &str = "README.md";
const START: &str = "BEGIN";
#[test]
fn skipped_inputs_preserve_the_snapshot_index() {
    let paths = [Path::new(IGNORED), Path::new(INPUT)];
    let report = scan(&paths, &[RULE], None, |index| {
        // The reader addresses the entire snapshot.
        assert_eq!(index, 1);
        Ok(START.to_owned())
    })
    .unwrap();
    assert_eq!(report.diagnostics.len(), 1);
    assert_eq!(report.diagnostics[0].path, paths[1]);
}
proptest::proptest! {
    #[test]
    fn read_failures_retain_source_context(name in "sql_[a-z]{1,10}") {
        let path = format!("{name}.sql");
        let report = scan(&[Path::new(&path)], &[RULE], None, |_| Err(std::io::Error::other("unreadable")));
        let message = report.err().unwrap().to_string();
        assert!(message.contains(&path) && message.contains("unreadable"));
    }
}
