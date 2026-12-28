//! Use a local module so no user suite or external Python packages are needed.
use super::*;
const LOCAL_MODULE: &str = "pytest.py";
const PASS: &str = "print('suite passed')\n";
#[test]
fn successful_module_is_not_a_finding() {
    let dir = tempfile::tempdir().unwrap();
    std::io::Write::write_all(
        &mut std::fs::File::create_new(dir.path().join(LOCAL_MODULE)).unwrap(),
        PASS.as_bytes(),
    )
    .unwrap();
    run_pytest(dir.path()).unwrap();
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn failures_preserve_both_streams(code in 1..=5u8,token in "[a-z]{1,12}"){
        let dir=tempfile::tempdir().unwrap();
        let source=format!("import sys\nprint('out-{token}')\nprint('err-{token}',file=sys.stderr)\nsys.exit({code})\n");
        std::fs::write(dir.path().join(LOCAL_MODULE),source).unwrap();
        let message=run_pytest(dir.path()).unwrap_err().to_string();
        assert!(message.contains(&format!("out-{token}")));
        assert!(message.contains(&format!("err-{token}")));
    }
}
