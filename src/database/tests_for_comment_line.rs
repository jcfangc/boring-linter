use super::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const RULE: u16 = 58;
const SQL: &str = "/* -- boring:reason[58] Request spans both updates. */\nBEGIN";
const EXPECTED: &[usize] = &[2];

#[test]
fn block_comment_cannot_authorize() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn line_comment_authorizes_only_next_statement(name in "rel_[a-z]{1,9}") {
        let sql = format!("-- boring:reason[58] Guard {name} across changes.\nBEGIN;\nBEGIN");
        verify(FILE, &sql, RULE, &[3]);
    }
}
