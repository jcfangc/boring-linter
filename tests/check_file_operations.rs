pub mod cli;

use cli::Fixture;
use serde_json::Value;

const DANGER: &str = "dangerous-defaults";
const SAFE: &str = "safe-controls";
const GUARD: &str = "guard-and-alias";
const RULES: &str = "98,99,100,101,102,104,105";
const PY: &str = "cleanup.py";
const RS: &str = "cleanup.rs";
const GUARD_PY: &str = "guard.py";
const GUARD_RS: &str = "guard.rs";
const PATH: &str = "path";
const NUMBER: &str = "rule_number";
const LINE: &str = "line";
const SEVERITY: &str = "severity";
const ERROR: &str = "error";
const REVIEW: &str = "review";

fn check(project: &Fixture, selection: &str) -> Vec<Value> {
    let result = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, selection, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(result.status.code(), Some(cli::FINDINGS), "{result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

// One selector must retain exactly its own ordered source locations.
struct Case {
    rule: &'static str,
    python: &'static [u64],
    rust: &'static [u64],
}

const CASES: &[Case] = &[
    Case {
        rule: "98",
        python: &[7, 8, 9],
        rust: &[6],
    },
    Case {
        rule: "99",
        python: &[11],
        rust: &[6],
    },
    Case {
        rule: "100",
        python: &[11, 13],
        rust: &[6, 8],
    },
    Case {
        rule: "101",
        python: &[14, 17],
        rust: &[9, 10],
    },
    Case {
        rule: "102",
        python: &[14, 17, 20],
        rust: &[9, 10, 14, 15],
    },
    Case {
        rule: "104",
        python: &[17],
        rust: &[9, 11, 12, 13],
    },
    Case {
        rule: "105",
        python: &[11],
        rust: &[6],
    },
];

fn verify(rows: &[Value], path: &str, expected: &[u64]) {
    assert!(
        rows.iter()
            .filter(|item| item[PATH] == path)
            .map(|item| item[LINE].as_u64().unwrap())
            .eq(expected.iter().copied()),
        "{rows:?}"
    );
}

#[test]
fn each_selector_reports_only_its_own_operations() {
    let project = Fixture::from_project(DANGER);
    // The shared visitor still has to honor individual CLI selections.
    for case in CASES {
        // Check exact locations independently for each language.
        let rows = check(&project, case.rule);
        let number = case.rule.parse::<u64>().unwrap();
        assert!(rows.iter().all(|row| row[NUMBER] == number));
        verify(&rows, PY, case.python);
        verify(&rows, RS, case.rust);
    }
}

#[test]
fn one_scan_retains_independent_errors_and_reviews() {
    let project = Fixture::from_project(DANGER);
    let rows = check(&project, RULES);
    assert_eq!(rows.len(), 28);
    assert!(
        rows.iter()
            .all(|row| row[SEVERITY] == if row[NUMBER] == 105 { REVIEW } else { ERROR })
    );
}

#[test]
fn guards_do_not_authorize_deletion_or_replacement() {
    let project = Fixture::from_project(GUARD);
    let rows = check(&project, RULES);
    assert_eq!(rows.len(), 7, "{rows:?}");
    const PY_LINES: &[u64] = &[8, 8, 12, 15];
    const RS_LINES: &[u64] = &[4, 7, 10];
    verify(&rows, GUARD_PY, PY_LINES);
    verify(&rows, GUARD_RS, RS_LINES);
    assert!(rows.iter().filter(|row| row[NUMBER] == 105).count() == 2);
}

#[test]
fn strings_exclusive_creation_and_propagated_errors_are_safe() {
    let project = Fixture::from_project(SAFE);
    let result = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULES, cli::FORMAT_FLAG, cli::JSON],
    );
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap(),
        serde_json::json!([])
    );
}

const KEYWORDS: &str = "keyword-writes";
const EXCLUSIVE: &str = "101";
const OVERWRITE: &str = "102";

#[test]
fn explicit_none_uses_the_archive_path() {
    let project = Fixture::from_project(KEYWORDS);
    project.stage(&[PY]);
    const LINES: &[u64] = &[4, 5, 6, 12, 13, 16, 17, 28, 32];
    let findings = check(&project, EXCLUSIVE);
    verify(&findings, PY, LINES);
    assert!(
        findings
            .iter()
            .all(|row| row[NUMBER] == EXCLUSIVE.parse::<u64>().unwrap() && row[SEVERITY] == ERROR)
    );
}

#[test]
fn positional_and_named_destinations_have_equal_overwrite_risk() {
    let project = Fixture::from_project(KEYWORDS);
    project.stage(&[PY]);
    const LINES: &[u64] = &[4, 6, 8, 9, 12, 16, 25, 28, 32];
    let findings = check(&project, OVERWRITE);
    verify(&findings, PY, LINES);
    assert!(
        findings
            .iter()
            .all(|row| row[NUMBER] == OVERWRITE.parse::<u64>().unwrap() && row[SEVERITY] == ERROR)
    );
}

const SILENCED: &str = "104";
const CHECKED: &str = "105";
#[test]
fn named_replace_preserves_guard_and_suppression_evidence() {
    let project = Fixture::from_project(KEYWORDS);
    project.stage(&[PY]);
    let errors = check(&project, SILENCED);
    let reviews = check(&project, CHECKED);
    const CALL: &[u64] = &[25];
    verify(&errors, PY, CALL);
    verify(&reviews, PY, CALL);
    assert_eq!(errors[0][SEVERITY], ERROR);
    assert_eq!(reviews[0][SEVERITY], REVIEW);
}
