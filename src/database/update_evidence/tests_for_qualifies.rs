use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE stock s SET qty=stock.qty+1 FROM feed stock"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &[];

#[test]
fn target_alias_hides_original() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn alias_shadows_relation(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE stock AS {name} SET qty={name}.qty+1");
        check(&sql, &[], &["qty"]);
    }
}
