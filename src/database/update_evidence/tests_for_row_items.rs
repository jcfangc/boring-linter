use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET (a,b)="row"($1,$2)"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &[];

#[test]
fn quoted_row_is_not_a_constructor() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn qualified_function_is_not_a_constructor(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET (a,b)={name}.row($1,$2)");
        check(&sql, &[], &[]);
    }
}
