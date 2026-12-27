use super::test_support_for_scan::verify;
const FILE: &str = "host.rs";
const RULE: u16 = 58;
const SQL: &str = "fn run(){sqlx::query(\"TABLE t\");sqlx::query(\"DELETE FROM t\");}";
const EXPECTED: &[usize] = &[];

#[test]
fn two_literals_do_not_imply_adjacency() {
    verify(FILE, SQL, RULE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn literal_internal_order_is_preserved(name in "rel_[a-z]{1,9}") {
        let sql = format!("fn run(){{\n sqlx::query(\"TABLE {name}; DELETE FROM {name}\");\n}}");
        verify(FILE, &sql, RULE, &[2]);
    }
}
