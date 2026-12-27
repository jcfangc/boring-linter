use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET (b,a)=($1,$2)"#;
const PARAMETERS: &[&str] = &["b", "a"];
const CALCULATIONS: &[&str] = &[];

#[test]
fn ordered_tuple() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn scalar_target(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}=$1");
        check(&sql, &[name.as_str()], &[]);
    }
}
