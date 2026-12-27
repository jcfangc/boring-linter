use crate::database::test_support_for_scan::verify;
const FILE: &str = "run.sql";
const WRITE: &[usize] = &[2];
const RULE: u16 = 58;
const SQL: &str = "WITH a AS (SELECT 1) SELECT * FROM public.a;\nDELETE FROM public.a;";
#[test]
fn qualified_reference_cannot_be_a_cte() {
    verify(FILE, SQL, RULE, WRITE);
}
proptest::proptest! {
    #[test]
    fn visible_alias_does_not_mark_a_read(name in "rel_[a-z]{1,10}") {
        let sql = format!("WITH {name} AS (SELECT 1) SELECT * FROM {name};\nDELETE FROM {name}");
        verify(FILE,&sql,RULE,&[]);
    }
}
