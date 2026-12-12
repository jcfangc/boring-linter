mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn accepts_explicit_annotations_in_engineering_script() {
    let fixture = Fixture::new("accept-annotated-python-engineering-script");
    fixture.write(
        "build.py",
        "def build(name: str, *args: str, **options: str) -> None:\n    pass\n",
    );
    let output = run_ruff(&fixture);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn reports_missing_annotations_even_with_project_suppressions() {
    let fixture = Fixture::new("report-script-annotations-with-project-suppressions");
    fixture.write("ruff.toml", "[lint]\nignore = ['ANN']\n");
    fixture.write(
        "build.py",
        "# ruff: noqa\ndef build(name, *args, **options):\n    pass\n",
    );
    let output = run_ruff(&fixture);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 4);
    for finding in findings {
        assert_eq!(finding["rule"], "PYTHON_SCRIPT_ANNOTATIONS");
        assert_eq!(finding["path"], "build.py");
        assert_eq!(finding["line"], 2);
    }
}

fn run_ruff(fixture: &Fixture) -> std::process::Output {
    let ruff = std::env::var("BORING_LINTER_TEST_RUFF").unwrap_or_else(|_| "ruff".into());
    fixture.run(
        "check-python-scripts",
        &["--ruff", &ruff, "--format", "json", "build.py"],
    )
}

#[test]
#[ignore = "requires Ruff and Pyright in the selected tool environment"]
fn reports_incompatible_return_despite_present_annotations() {
    let fixture = Fixture::new("report-script-incompatible-return-with-present-annotations");
    fixture.write(
        "build.py",
        "def build(name: str) -> int:\n    return name\n",
    );
    fixture.write("pyrightconfig.json", r#"{"include":["other"]}"#);
    let ruff = std::env::var("BORING_LINTER_TEST_RUFF").unwrap_or_else(|_| "ruff".into());
    let pyright = std::env::var("BORING_LINTER_TEST_PYRIGHT").unwrap_or_else(|_| "pyright".into());
    let output = fixture.run(
        "check-python-scripts",
        &[
            "--ruff",
            &ruff,
            "--pyright",
            &pyright,
            "--format",
            "json",
            "build.py",
        ],
    );
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "PYTHON_SCRIPT_TYPE");
    assert_eq!(findings[0]["line"], 2);
    assert_eq!(findings[0]["path"], "build.py");
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn reports_formatting_without_rewriting_script() {
    let fixture = Fixture::new("report-unformatted-engineering-script-without-rewriting");
    let source = "def build( name: str )->None: pass\n";
    fixture.write("build.py", source);
    let output = run_ruff(&fixture);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "PYTHON_SCRIPT_FORMAT");
    assert_eq!(
        std::fs::read_to_string(fixture.0.join("build.py")).unwrap(),
        source
    );
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn reports_missing_subprocess_check_with_aliased_import() {
    let fixture = Fixture::new("report-missing-subprocess-check-with-aliased-import");
    fixture.write(
        "build.py",
        r#"from subprocess import run as invoke

invoke(["cargo", "build"], check=True)
invoke(["cargo", "test"])
"#,
    );
    let output = run_ruff(&fixture);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "PYTHON_SCRIPT_SUBPROCESS_CHECK");
    assert_eq!(findings[0]["path"], "build.py");
    assert_eq!(findings[0]["line"], 4);
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn reports_unmanaged_temporary_file_but_accepts_context_manager() {
    let fixture = Fixture::new("report-unmanaged-temporary-file-with-managed-control");
    fixture.write(
        "build.py",
        r#"from tempfile import TemporaryFile

with TemporaryFile() as managed:
    managed.write(b"managed")

unmanaged = TemporaryFile()
unmanaged.close()
"#,
    );
    let output = run_ruff(&fixture);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "PYTHON_SCRIPT_RESOURCE_CONTEXT");
    assert_eq!(findings[0]["path"], "build.py");
    assert_eq!(findings[0]["line"], 6);
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn overlapping_script_paths_keep_single_invocation_diagnostics() {
    let fixture = Fixture::new("coalesce-ruff-path-aliases-across-batches");
    fixture.write("build.py", "def build(name):\n    return( name )\n");
    std::fs::create_dir(fixture.0.join("nested")).unwrap();
    let stem = "x".repeat(185);
    let other: Vec<_> = (0..96)
        .map(|index| format!("{index:02}-{stem}.py"))
        .collect();
    for file in &other {
        fixture.write(file, "pass\n");
    }
    let baseline = run_ruff(&fixture);
    assert_eq!(baseline.status.code(), Some(1), "{:?}", baseline.stderr);
    let ruff = std::env::var("BORING_LINTER_TEST_RUFF").unwrap_or_else(|_| "ruff".into());
    let mut args = vec!["--ruff", &ruff, "--format", "json", "build.py"];
    args.extend(other.iter().map(String::as_str));
    let absolute = fixture.0.join("build.py");
    args.extend([
        "./build.py",
        "nested/../build.py",
        absolute.to_str().unwrap(),
    ]);
    let batched = fixture.run("check-python-scripts", &args);
    assert_eq!(batched.status.code(), Some(1), "{:?}", batched.stderr);
    assert_eq!(batched.stdout, baseline.stdout);
}
