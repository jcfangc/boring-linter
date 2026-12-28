pub mod cli;

use std::process::Command;

use cli::Fixture;
use serde_json::Value;

const CASE_ORDINARY_MODULES_AND_PATH_DATA: &str = "ordinary-modules-and-path-data";
const OPTIONAL: &str = "optional";
const PUB_MOD_CATALOG: &str = "pub mod catalog;";
const READS: &str = "reads";
const RECORDS: &str = "records";
const RULE_64: &str = "64";
const TESTS_OPERATIONS_MAIN_RS: &str = "tests/operations/main.rs";
const THE_TARGET_EXISTS: &str = "The target exists";
const TOTALS: &str = "totals";

const REDIRECTED: &str = "redirected-library-and-test-modules";

#[test]
fn scans_direct_raw_and_nested_conditional_module_attributes() {
    let project = Fixture::from_project(REDIRECTED);
    let output = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_64, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    // Each path attribute must point back to its own module declaration.
    struct Redirect {
        path: &'static str,
        line: u64,
        name: &'static str,
    }
    const REDIRECTS: [Redirect; 4] = [
        Redirect {
            path: cli::LIBRARY_ROOT,
            line: 1,
            name: RECORDS,
        },
        Redirect {
            path: cli::LIBRARY_ROOT,
            line: 7,
            name: TOTALS,
        },
        Redirect {
            path: cli::LIBRARY_ROOT,
            line: 13,
            name: OPTIONAL,
        },
        Redirect {
            path: TESTS_OPERATIONS_MAIN_RS,
            line: 1,
            name: READS,
        },
    ];
    assert_eq!(findings.len(), REDIRECTS.len(), "{findings:?}");
    {
        // Retain only the current position while matching the diagnostic sequence.
        let mut results = findings.iter();
        // Each redirected declaration must report the module at its original location.
        for Redirect { path, line, name } in REDIRECTS {
            // Compare in declaration order to catch swapped locations.
            let finding = results.next().unwrap();
            assert_eq!(finding["rule_number"], 64);
            assert_eq!(finding["path"], path);
            assert_eq!(finding["line"], line);
            assert!(finding["cause"].as_str().unwrap().contains(name));
        }
    } // boring:reason[51] Stop advancing the diagnostic cursor as soon as the last declaration has been matched.
    // No exemption scope can authorize a module path override.
    for scope in [
        &[cli::FILE_FLAG, cli::LIBRARY_ROOT][..],
        &[cli::DIRECTORY_FLAG, cli::SOURCE_DIR],
        &[cli::REPOSITORY_FLAG],
    ] {
        // Supply a real target so only the exemption policy can cause rejection.
        let result = project.run(
            cli::EXEMPT,
            &[&[RULE_64], scope, &[cli::REASON_FLAG, THE_TARGET_EXISTS]].concat(),
        );
        assert_eq!(result.status.code(), Some(2), "{result:?}");
        assert!(String::from_utf8_lossy(&result.stderr).contains("does not allow exemptions"));
    }
    assert!(!project.path().join("boring.lock").exists());
}

#[test]
fn default_staged_check_uses_the_index_and_leaves_path_data_alone() {
    let project = Fixture::from_project(REDIRECTED);
    assert!(
        Command::new("git")
            .current_dir(project.path())
            .args(["add", "src/lib.rs"])
            .status()
            .unwrap()
            .success()
    );
    project.revise(cli::LIBRARY_ROOT, PUB_MOD_CATALOG);
    let result = project.run(cli::CHECK, &[cli::STAGED_FLAG, cli::FORMAT_FLAG, cli::JSON]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        findings.iter().filter(|r| r["rule_number"] == 64).count(),
        3
    );
    let current = project.run(cli::CHECK, &[cli::RULE_FLAG, RULE_64, cli::LIBRARY_ROOT]);
    assert!(current.status.success(), "{current:?}");

    // A path string in ordinary Rust data must remain valid.
    let ordinary = Fixture::from_project(CASE_ORDINARY_MODULES_AND_PATH_DATA);
    let clean = ordinary.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_64, cli::FORMAT_FLAG, cli::JSON],
    );
    assert!(clean.status.success(), "{clean:?}");
    assert_eq!(String::from_utf8_lossy(&clean.stdout).trim(), "[]");
}
