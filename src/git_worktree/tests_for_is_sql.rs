use super::*;

#[test]
fn stem_is_not_a_suffix() {
    assert!(!is_sql(Path::new(".sql")));
    assert!(!is_sql(Path::new("read.sql.bak")));
}

proptest::proptest! {
    #[test]
    fn accepts_mixed_case_extensions(suffix in "[sS][qQ][lL]") {
        assert!(is_sql(Path::new(&format!("query.{suffix}"))));
    }
}
