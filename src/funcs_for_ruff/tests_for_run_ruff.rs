//! No implicit workspace scan or fallback is permitted when launching Ruff.
use super::{Path, run_ruff};
const ABSENT: &str = "./absent-ruff";
#[test]
fn empty_inputs_need_no_tool() {
    assert!(run_ruff(Path::new(ABSENT), &[], &[]).unwrap().is_empty());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(12))]
    #[test]
    fn nonempty_batches_propagate_missing_executable(n in 1..100usize) {
        let root=tempfile::tempdir().unwrap();
        let paths=(0..n).map(|i|root.path().join(format!("{i}-{}.py","x".repeat(150)))).collect::<Vec<_>>();
        assert!(run_ruff(&root.path().join("absent"),&paths,&[]).is_err());
    }
}
