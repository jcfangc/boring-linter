use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET (x,y)=row(f.*,$1) FROM f"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &[];

#[test]
fn wildcard_prevents_positional_inference() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn literal_argument_preserves_next_slot(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET (x,{name})=row(0,$1)");
        check(&sql, &[name.as_str()], &[]);
    }
}
