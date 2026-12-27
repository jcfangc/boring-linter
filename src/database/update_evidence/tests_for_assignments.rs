use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET data=($1,$2)"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &[];

#[test]
fn composite_value_not_split() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn tuple_self_assignment_is_ignored(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET (a,{name})=(a,$2)");
        check(&sql, &[name.as_str()], &[]);
    }
}
