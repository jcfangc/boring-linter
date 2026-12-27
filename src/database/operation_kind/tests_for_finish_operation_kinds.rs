use super::*;
const PATH: &str = "src/databases/mutation/apples/save.sql";
const READ: &str = "SELECT 1;";
const ROOT: &str = ".";
#[test]
fn complete_read_only_operation_is_reported() {
    let result = crate::database::scan(&[Path::new(PATH)], &[RULE], Some(Path::new(ROOT)), |_| {
        // The complete operation contains a single read and no companion.
        Ok(READ.to_owned())
    })
    .unwrap();
    assert_eq!(result.diagnostics.len(), 1);
    assert_eq!(result.diagnostics[0].path, Path::new(PATH));
}
proptest::proptest! {
    #[test]
    fn repeated_reads_produce_one_finding(count in 1usize..24) {
        let result = crate::database::scan(&[Path::new(PATH)],&[RULE],Some(Path::new(ROOT)),|_|Ok(READ.repeat(count))).unwrap();
        assert_eq!(result.diagnostics.len(),1);
        assert_eq!(result.diagnostics[0].line,1);
    }
}
