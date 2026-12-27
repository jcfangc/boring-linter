//! Compare both operation paths and their exact diagnostic lines.
use std::path::Path;
const FIRST: &str = "src/databases/mutation/t/a.sql";
const SECOND: &str = "src/databases/mutation/t/b.sql";
const RULE: u16 = 91;
const PARSE: u16 = 60;

pub(super) fn verify(first: &str, second: &str, left: &[usize], right: &[usize]) {
    let paths = [Path::new(FIRST), Path::new(SECOND)];
    let sql = [first, second];
    let result = crate::database::scan(&paths, &[RULE, PARSE], None, |index| {
        // Feed each operation through the production parser.
        Ok(sql[index].to_owned())
    })
    .unwrap();
    let rule = crate::rules::by_number(RULE).unwrap();
    let rows = &result.diagnostics;
    assert!(rows.iter().all(|row| row.rule == rule.code));
    assert_eq!(rows.len(), left.len() + right.len(), "{first} | {second}");
    // Keep repeated sites visible even if they share a line.
    for pair in paths.iter().zip([left, right]) {
        // Compare the two sources independently of their discovery order.
        let path = *pair.0;
        assert!(
            rows.iter()
                .filter(|row| row.path == path)
                .map(|row| row.line)
                .eq(pair.1.iter().copied()),
            "{first} | {second}"
        );
    }
}
