//! Invalid inputs must fail before an external executable can be started.
use super::{Format, PythonScriptArgs, run_python_scripts};
const SCRIPT: &str = "build.sh";
const BODY: &str = "true";
const TOOL: &str = "missing";
#[test]
fn non_python_input_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join(SCRIPT);
    std::io::Write::write_all(
        &mut std::fs::File::create_new(&file).unwrap(),
        BODY.as_bytes(),
    )
    .unwrap();
    let args = PythonScriptArgs {
        files: [file].into(),
        format: Format::Json,
        ruff: root.path().join(TOOL),
    };
    assert!(
        run_python_scripts(args)
            .unwrap_err()
            .to_string()
            .contains("Expected a Python source file")
    );
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(10))]
    #[test]
    fn a_late_invalid_input_prevents_execution(n in 1..8usize){
        let root=tempfile::tempdir().unwrap();
        let mut files=Vec::new();
        for i in 0..n {
            let path=root.path().join(format!("{i}.py"));
            std::fs::write(&path,"pass").unwrap();
            files.push(path);
        }
        let invalid=root.path().join("invalid.py");
        std::fs::write(&invalid,[0xff]).unwrap();
        files.push(invalid);
        let args=PythonScriptArgs{files,format:Format::Json,ruff:root.path().join(TOOL)};
        assert!(run_python_scripts(args).unwrap_err().to_string().contains("invalid.py"));
    }
}
