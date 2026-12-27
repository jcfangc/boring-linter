use super::{test_support_for_unchecked::update, *};
const SQL: &str = "UPDATE t SET (b,a)=($1,$2), address.city=$3";
#[test]
fn distinct_roots_in_sorted_order() {
    let input = update(SQL);
    assert!(
        written_columns(&input.assignments)
            .iter()
            .map(String::as_str)
            .eq(["a", "address", "b"])
    );
}
proptest::proptest! {
    #[test]
    fn sibling_fields_share_one_root(name in "field_[a-z]{1,10}") {
        let input = update(&format!("UPDATE t SET {name}.city=$1, {name}.zip=$2"));
        let names = written_columns(&input.assignments);
        assert_eq!(names.len(),1);
        assert!(names.contains(&name));
    }
}
