use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET (a,b)=row($1,$2,$3)"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &[];

#[test]
fn different_arities_do_not_pair() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn implicit_arity_mismatch(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET (x,{name})=($1,$2,$3)");
        check(&sql, &[], &[]);
    }
}
