use super::test_support_for_scan::verify;
const FILE: &str = "host.rs";
const RULE: u16 = 58;
const SQL: &str = "fn run(){\n sqlx::query(\"SELECT 1;\\nBEGIN\");\n}";
const EXPECTED: &[usize] = &[2];

#[test]
fn report_on_host_line() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn host_comment_explains_embedded_statement(name in "rel_[a-z]{1,9}") {
        let sql = format!("fn run(){{\n // boring:reason[58] Maintain {name} across writes.\n sqlx::query(\"BEGIN\");\n}}");
        verify(FILE, &sql, RULE, &[]);
    }
}
