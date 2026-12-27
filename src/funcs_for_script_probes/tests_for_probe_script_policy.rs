//! A failed probe cannot supply pass evidence, and an unrelated selection needs no tool.
use super::{Path, probe_script_policy};
const SCRIPT: &str = "example.py";
const RULE: u16 = 43;
#[test]
fn unavailable_working_directory_is_a_tool_failure() {
    let root = tempfile::tempdir().unwrap();
    let missing = root.path().join(SCRIPT);
    assert!(probe_script_policy(&missing, Path::new(SCRIPT), &[RULE]).is_err());
}
proptest::proptest! {
    #[test]
    fn unrelated_rules_short_circuit_before_spawn(number in 44..99u16){
        let result=probe_script_policy(Path::new("missing-root"),Path::new(SCRIPT),&[number]).unwrap();
        assert!(result.is_empty());
    }
}
