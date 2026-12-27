use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE stock s SET qty=(SELECT s.qty FROM feed s)"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &[];

#[test]
fn inner_alias_can_rebind() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn nested_local_read_stays_local(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}=(SELECT (SELECT {name} FROM f))");
        check(&sql, &[], &[]);
    }
}
