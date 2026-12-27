//! Several rules may diagnose the same line but each requires its own approval.
use super::*;
const FILE: &str = "input.py";
const SOURCE: &str = "# boring:reason[24] Retain sorted results\nresult=tuple(items)";
const LINE: usize = 2;
const NOTE: usize = 1;
#[test]
fn a_materialization_reason_keeps_the_tuple_finding() {
    let path = Path::new(FILE);
    // boring:reason[24] Verify in-place removal from a two-finding report at a shared location.
    let mut rows = vec![
        finding(path, LINE, MATERIALIZATION),
        finding(path, LINE, TUPLE),
    ];
    apply_reasons(SOURCE, std::iter::once(NOTE), &mut rows);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].rule, TUPLE);
    // boring:reason[51] Inspect the report immediately after the single filtering pass.
}
proptest::proptest! {
    #[test]
    fn inline_comment_never_grants_a_reason(prefix in "[a-z]{1,16}"){
        let source=format!("{prefix} {SOURCE}");
        let mut rows=vec![finding(Path::new(FILE),LINE,MATERIALIZATION)];
        apply_reasons(&source,std::iter::once(NOTE),&mut rows);
        assert_eq!(rows.len(),1);
    }
}
