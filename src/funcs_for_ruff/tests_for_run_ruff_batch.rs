//! An empty or failed batch must not alter previously accumulated reports.
use super::{Path, run_ruff_batch};
const MISSING: &str = "./absent-ruff";
#[test]
fn no_paths_mean_no_subprocess() {
    let mut results = Default::default();
    run_ruff_batch(Path::new(MISSING), &[], &[], &mut results).unwrap();
    assert!(results.is_empty());
    // boring:reason[51] The batch interface borrows the destination until its effect can be checked.
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(12))]
    #[test]
    fn failed_launch_keeps_earlier_rows(n in 1..6usize){
        let root=tempfile::tempdir().unwrap();
        let mut results=(0..n).map(|i|serde_json::from_value(serde_json::json!({"filename":format!("old{i}.py"),"location":{"row":1},"code":"ANN001","message":"missing"})).unwrap()).collect::<Vec<_>>();
        assert!(run_ruff_batch(&root.path().join("missing"),&[Path::new("later.py")],&[],&mut results).is_err());
        assert_eq!(results.len(),n);
        assert!(results.iter().enumerate().all(|(i,row)|row.filename==Path::new(&format!("old{i}.py"))));
    }
}
