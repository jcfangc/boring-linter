use super::*;
#[test]
fn bare_name_has_no_table_component() {
    assert_eq!(relation_directory(Path::new("find.rs")), None);
}
proptest::proptest! {
    #[test]
    fn retain_exact_relation_spelling(name in "tbl_[A-Za-z_]{1,10}") {
        let path = format!("databases/query/{name}/read.sql");
        assert_eq!(relation_directory(Path::new(&path)), Some(name.as_str()));
    }
}
