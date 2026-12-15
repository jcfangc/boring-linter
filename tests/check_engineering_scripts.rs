mod test_support_for_cli;

use serde_json::Value;
use std::process::Command;
use test_support_for_cli::Fixture;

fn check(fixture: &Fixture, rules: &str) -> (Option<i32>, Vec<Value>) {
    let output = fixture.run("check", &["--rule", rules, "--format", "json"]);
    let findings = serde_json::from_slice(&output.stdout).unwrap_or_else(|_| panic!("{output:?}"));
    (output.status.code(), findings)
}

#[test]
fn simple_variable_declarations_are_checked_in_each_scope() {
    let fixture = Fixture::new("engineering-variable-annotations");
    std::fs::create_dir(fixture.0.join("scripts")).unwrap();
    fixture.write(
        "scripts/build.py",
        concat!(
            "count: int = 0\ncount = 2\n",
            "if count:\n    missing = 1\n    missing = 2\n",
            "def inner(value: int) -> None:\n    value = 5\n    count = value\n",
            "x, y = (1, 2)\n",
        ),
    );
    let (status, findings) = check(&fixture, "31");
    assert_eq!(status, Some(1));
    assert_eq!(
        findings
            .iter()
            .map(|row| row["line"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [4, 8]
    );
}

#[test]
fn reuse_reports_each_direction_and_exempts_only_one_script() {
    let fixture = Fixture::new("engineering-reuse-directions");
    for dir in [".github/workflows", ".githooks", "scripts"] {
        std::fs::create_dir_all(fixture.0.join(dir)).unwrap();
    }
    fixture.write(
        ".github/workflows/ci.yml",
        concat!(
            "jobs:\n  check:\n    defaults:\n      run:\n        working-directory: scripts\n",
            "    steps:\n      - run: python3 ./shared.py\n      - run: python3 ./publish.py\n",
            "      - run: echo 'python3 hook.py'\n      - run: python3 \"$DYNAMIC\"\n",
        ),
    );
    fixture.write(
        ".githooks/pre-commit",
        "python3 scripts/shared.py\nexec python3 scripts/hook.py\n",
    );
    for name in ["shared", "publish", "hook"] {
        fixture.write(&format!("scripts/{name}.py"), "pass\n");
    }
    assert!(
        Command::new("git")
            .current_dir(&fixture.0)
            .args(["add", "."])
            .status()
            .unwrap()
            .success()
    );
    let (status, rows) = check(&fixture, "32,33");
    assert_eq!(status, Some(1));
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["path"], "scripts/hook.py");
    assert_eq!(rows[0]["rule_number"], 33);
    assert_eq!(rows[1]["path"], "scripts/publish.py");
    assert_eq!(rows[1]["rule_number"], 32);
    assert!(
        fixture
            .run(
                "exempt",
                &[
                    "32",
                    "--file",
                    "scripts/publish.py",
                    "--reason",
                    "Publishing runs only in CI."
                ]
            )
            .status
            .success()
    );
    let (_, rows) = check(&fixture, "32,33");
    assert_eq!(rows[0]["severity"], "review");
    assert_eq!(rows[1]["severity"], "exempt");
}

#[test]
#[ignore = "requires Ruff"]
fn ruff_probes_use_project_defaults_and_can_be_exempted_individually() {
    let fixture = Fixture::new("engineering-ruff-policy");
    std::fs::create_dir(fixture.0.join("scripts")).unwrap();
    fixture.write("scripts/build.py", "pass\n");
    fixture.write("ruff.toml", "[lint]\nselect = ['ANN', 'SIM115']\n[lint.per-file-ignores]\n'scripts/build.py' = ['ANN205', 'SIM115']\n");
    let ruff = std::env::var_os("BORING_LINTER_TEST_RUFF").unwrap_or_else(|| "ruff".into());
    let run = || {
        let output = test_support_for_cli::cli()
            .current_dir(&fixture.0)
            .env("BORING_LINTER_CHECK_RUFF", &ruff)
            .args([
                "check",
                "--rule",
                "34,35,36,37,38,39,40,41,42,43",
                "--format",
                "json",
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        serde_json::from_slice::<Vec<Value>>(&output.stdout).unwrap()
    };
    let rows = run();
    assert_eq!(
        rows.iter()
            .map(|row| row["rule_number"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [40, 43]
    );
    assert!(
        fixture
            .run(
                "exempt",
                &[
                    "43",
                    "--file",
                    "scripts/build.py",
                    "--reason",
                    "The script only works with in-memory values."
                ]
            )
            .status
            .success()
    );
    let rows = run();
    assert_eq!(rows[0]["severity"], "review");
    assert_eq!(rows[1]["severity"], "exempt");
}
