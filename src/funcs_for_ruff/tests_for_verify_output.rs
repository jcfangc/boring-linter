use super::*;
#[test]
fn interpreter_failure_retains_stderr() {
    const BAD_FLAG: &str = "--unknown-ruff-option";
    let result = Command::new(std::env::current_exe().unwrap())
        .arg(BAD_FLAG)
        .output()
        .unwrap();
    assert!(
        verify_output(&result)
            .err()
            .unwrap()
            .to_string()
            .contains("unknown-ruff-option")
    );
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(5))]
    #[test]
    fn clean_exit_requires_an_empty_report(n in 0..8usize) {
        let mut result=Command::new(std::env::current_exe().unwrap()).arg("--list").output().unwrap();
        result.stdout=serde_json::to_vec(&vec![serde_json::json!({"filename":"a.py","location":{"row":1},"code":"PLW1510","message":"missing"});n]).unwrap();
        assert_eq!(verify_output(&result).is_ok(),n==0);
    }
}
