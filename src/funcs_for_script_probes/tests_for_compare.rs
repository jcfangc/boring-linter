//! A native finding on a control line cannot prove the expected diagnostic was enabled.
use super::{Path, RuffFinding, compare};
const PATH: &str = "scripts/build.py";
const RULE: u16 = 34;
const CONTROL: &str = r#"{"filename":"scripts/build.py","location":{"row":40},"code":"ANN001","message":"wrong line"}"#;
#[test]
fn unrelated_line_keeps_the_probe_open() {
    let report: RuffFinding = serde_json::from_str(CONTROL).unwrap();
    let rows = compare(Path::new(PATH), &[RULE], &[report]);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].rule, "RUFF_SCRIPT_ANN001");
}
proptest::proptest! {
    #[test]
    fn exact_line_sets_ignore_repetition_but_not_extra_control_hits(copies in 0..5usize, extra in proptest::bool::ANY){
        let mut reports=(0..copies).map(|_|serde_json::from_value::<RuffFinding>(serde_json::json!({"filename":PATH,"location":{"row":3},"code":"ANN001","message":"missing"})).unwrap()).collect::<Vec<_>>();
        if extra {reports.push(serde_json::from_str(CONTROL).unwrap());}
        let rows=compare(Path::new(PATH),&[RULE],&reports);
        assert_eq!(rows.is_empty(),copies>0 && !extra);
    }
}
