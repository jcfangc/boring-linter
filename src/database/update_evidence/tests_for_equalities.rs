use super::test_support_for_unchecked::check;
const SQL: &str = r#"UPDATE t SET qty=$1 WHERE (id,$2)=($3,qty)"#;
const PARAMETERS: &[&str] = &[];
const CALCULATIONS: &[&str] = &[];

#[test]
fn mixed_operand_order_in_row() {
    check(SQL, PARAMETERS, CALCULATIONS);
}

proptest::proptest! {
    #[test]
    fn row_equality_pairs_each_slot(name in "field_[a-z]{1,10}") {
        let sql = format!("UPDATE t SET {name}=$1 WHERE row(id,{name})=row($2,$3)");
        check(&sql, &[], &[]);
    }
}
