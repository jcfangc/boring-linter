//! Native Ruff messages retain their original line and the corresponding script policy.
use super::{Path, RuffFinding};
const ROW: &str =
    r#"{"filename":"project/run.py","location":{"row":9},"code":"SIM115","message":"unmanaged"}"#;
const ROOT: &str = "project";
#[test]
fn resource_context_is_reported_relative_to_the_invocation() {
    let finding: RuffFinding = serde_json::from_str(ROW).unwrap();
    let result = finding.diagnostic(Path::new(ROOT));
    assert_eq!(result.path, Path::new("run.py"));
    assert_eq!(result.line, 9);
    assert_eq!(result.rule, "PYTHON_SCRIPT_RESOURCE_CONTEXT");
}
proptest::proptest! {
    #[test]
    fn policy_depends_on_code_and_not_message(code in "ANN001|ANN206|PLW1510|SIM115",row in 1..500usize,message in ".{0,25}"){
        let finding:RuffFinding=serde_json::from_value(serde_json::json!({"filename":"outside/a.py","location":{"row":row},"code":code,"message":message})).unwrap();
        let result=finding.diagnostic(Path::new(ROOT));
        let expected=match code.as_str(){"PLW1510"=>"PYTHON_SCRIPT_SUBPROCESS_CHECK","SIM115"=>"PYTHON_SCRIPT_RESOURCE_CONTEXT",_=>"PYTHON_SCRIPT_ANNOTATIONS"};
        assert_eq!(result.rule,expected);
        assert_eq!(result.line,row);
        assert_eq!(result.path,Path::new("outside/a.py"));
        assert!(result.cause.contains(if code=="PLW1510" {"failure propagation"} else {&message}));
    }
}
