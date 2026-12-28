const BOM: &str = "\u{feff}";
pub mod cli;

use std::process::Command;

use cli::Fixture;
use serde_json::Value;

const CASE_BORROW_PARAMETERS_BY_DEFAULT: &str = "borrow-parameters-by-default";
const CASE_BORROW_REVIEW_WITHOUT_TYPE_INFERENCE: &str = "borrow-review-without-type-inference";
const CASE_INLINE_SOURCE_REASONS_AND_LOCK_EXEMPTIONS: &str =
    "inline-source-reasons-and-lock-exemptions";
const CASE_MUTABLE_SCOPE_CLOSING_REASONS: &str = "mutable-scope-closing-reasons";
const CASE_PRESERVE_RUST_REASONS_ACROSS_ENCODINGS: &str = "preserve-rust-reasons-across-encodings";
const CASE_STANDARD_MATERIALIZATION_BOUNDARY: &str = "standard-materialization-boundary";
const CASE_TUPLE_REVIEW_IGNORES_PRETEND_REASONS: &str = "tuple-review-ignores-pretend-reasons";
const CONTAINER_CACHE: &str = "Container cache";
const EMPTY: &str = "";
const LOCKS_RS: &str = "locks.rs";
const LOOPS_RS: &str = "loops.rs";
const PER_ITEM_CONDITION: &str = "Per-item condition";
const QUERIES_RS: &str = "queries.rs";
const QUEUE_RS: &str = "queue.rs";
const RULE_24: &str = "24";
const RULE_25: &str = "25";
const RULE_50: &str = "50";
const RULE_51: &str = "51";

// A leading BOM and line endings affect byte offsets independently.
struct Encoding {
    prefix: &'static str,
    eol: &'static str,
}
const ENCODINGS: &[Encoding] = &[
    Encoding {
        prefix: EMPTY,
        eol: cli::LF,
    },
    Encoding {
        prefix: BOM,
        eol: cli::LF,
    },
    Encoding {
        prefix: EMPTY,
        eol: cli::CRLF,
    },
    Encoding {
        prefix: BOM,
        eol: cli::CRLF,
    },
];

// Each scope decision is paired with the specific operation it justifies.
struct Decision {
    rule: &'static str,
    reason: &'static str,
}
const DECISIONS: &[Decision] = &[
    Decision {
        rule: RULE_24,
        reason: CONTAINER_CACHE,
    },
    Decision {
        rule: RULE_25,
        reason: PER_ITEM_CONDITION,
    },
];

#[test]
fn inline_reason_and_lock_are_alternatives_with_inline_precedence() {
    let fixture = Fixture::from_project(CASE_INLINE_SOURCE_REASONS_AND_LOCK_EXEMPTIONS);
    let first = fixture.run(cli::CHECK_LOOP_USAGE, cli::JSON_OUTPUT);
    assert_eq!(first.status.code(), Some(1), "{first:?}");
    let findings: Vec<Value> = serde_json::from_slice(&first.stdout).unwrap();
    let sites = Fixture::sites(&findings);
    assert_eq!(sites, [cli::site(25, 5), cli::site(24, 7)]);
    // Keep each explanation tied to the rule it was written for.
    for &Decision { rule, reason } in DECISIONS {
        // Persist both rules to check that a local explanation still takes precedence.
        let write = fixture.run(
            cli::EXEMPT,
            &[rule, cli::FILE_FLAG, LOOPS_RS, cli::REASON_FLAG, reason],
        );
        assert!(write.status.success(), "{write:?}");
    }
    let second = fixture.run(cli::CHECK_LOOP_USAGE, cli::JSON_OUTPUT);
    assert_eq!(second.status.code(), Some(0), "{second:?}");
    let findings: Vec<Value> = serde_json::from_slice(&second.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert!(findings.iter().all(|item| item["severity"] == "exempt"));
}

#[test]
fn tuple_review_uses_ast_and_only_accepts_real_local_comments() {
    let fixture = Fixture::from_project(CASE_TUPLE_REVIEW_IGNORES_PRETEND_REASONS);
    let output = fixture.run(cli::CHECK_TUPLES, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 3);
    assert_eq!(findings[0]["line"], 5);
    assert_eq!(findings[1]["path"], "tuples.py");
    assert_eq!(findings[1]["line"], 6);
    assert_eq!(findings[2]["path"], "tuples.rs");
    assert_eq!(findings[2]["line"], 6);
    assert!(findings.iter().all(|item| item["rule_number"] == 26));
}

#[test]
fn owned_rust_parameters_use_their_own_inline_reason() {
    let fixture = Fixture::from_project(CASE_BORROW_PARAMETERS_BY_DEFAULT);
    let output = fixture.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_50, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const UNEXPLAINED_LINES: &[u64] = &[4, 10];
    assert!(
        findings
            .iter()
            .map(|row| row[cli::LINE_KEY].as_u64().unwrap())
            .eq(UNEXPLAINED_LINES.iter().copied()),
        "{findings:?}"
    );
}

#[test]
fn unresolved_copy_types_are_review_candidates() {
    let fixture = Fixture::from_project(CASE_BORROW_REVIEW_WITHOUT_TYPE_INFERENCE);
    let output = fixture.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_50, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const UNEXPLAINED_LINES: &[u64] = &[3, 3, 4];
    assert!(
        findings
            .iter()
            .map(|row| row[cli::LINE_KEY].as_u64().unwrap())
            .eq(UNEXPLAINED_LINES.iter().copied()),
        "{findings:?}"
    );
    assert!(findings.iter().all(|row| {
        row["remedy"]
            .as_str()
            .unwrap()
            .contains("unless the parameter type implements Copy")
    }));
}

#[test]
fn mutable_scope_reasons_belong_to_the_nearest_closing_brace() {
    let fixture = Fixture::from_project(CASE_MUTABLE_SCOPE_CLOSING_REASONS);
    let output = fixture.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_51, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const UNEXPLAINED_LINES: &[u64] = &[18, 22, 26, 28, 29];
    assert!(
        findings
            .iter()
            .map(|row| row[cli::LINE_KEY].as_u64().unwrap())
            .eq(UNEXPLAINED_LINES.iter().copied()),
        "{findings:?}"
    );
    assert!(findings.iter().all(|row| row["rule_number"] == 51));
}

#[test]
fn materialization_review_uses_standard_library_spellings() {
    let fixture = Fixture::from_project(CASE_STANDARD_MATERIALIZATION_BOUNDARY);
    let output = fixture.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_24, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const UNEXPLAINED_LINES: &[u64] = &[2, 3, 8, 9];
    assert!(
        findings
            .iter()
            .map(|row| row[cli::LINE_KEY].as_u64().unwrap())
            .eq(UNEXPLAINED_LINES.iter().copied()),
        "{findings:?}"
    );
}

fn assert_unexplained_neighbors(project: &Fixture, staged: bool) {
    const RULES: &str = "24,25,26,50,58,66";
    const INDEX: &[&str] = &[cli::RULE_FLAG, RULES, cli::STAGED_FLAG];
    const WORKTREE: &[&str] = &[cli::RULE_FLAG, RULES];
    // Hold the selected rules constant while changing the source snapshot.
    let args = if staged {
        // Exercise the committed bytes independently of working-copy edits.
        INDEX
    } else {
        // Establish the working-copy expectation before staging.
        WORKTREE
    };
    let rows = project.check_json(args, cli::FINDINGS);

    // A neighboring statement may share a file or rule but must retain its own location.
    #[derive(Debug, PartialEq)]
    struct Review<'a> {
        path: &'a str,
        line: u64,
        rule: u64,
    }
    // boring:reason[24] Preserve the six ordered locations for a complete diff when staged and worktree anchors disagree.
    let sites: Vec<_> = rows
        .iter()
        .map(|item| Review {
            path: item[cli::PATH_KEY].as_str().unwrap(),
            line: item[cli::LINE_KEY].as_u64().unwrap(),
            rule: item[cli::RULE_NUMBER_KEY].as_u64().unwrap(),
        })
        .collect();
    assert_eq!(
        sites,
        [
            Review {
                path: "locks.rs",
                line: 3,
                rule: 58
            },
            Review {
                path: "queries.rs",
                line: 3,
                rule: 66
            },
            Review {
                path: "queue.rs",
                line: 12,
                rule: 50
            },
            Review {
                path: "queue.rs",
                line: 13,
                rule: 24
            },
            Review {
                path: "queue.rs",
                line: 15,
                rule: 25
            },
            Review {
                path: "queue.rs",
                line: 16,
                rule: 26
            },
        ],
        "staged={staged}"
    );
}

#[test]
fn rust_reasons_survive_bom_and_crlf_without_suppressing_neighbors() {
    // Exercise BOM and line endings independently of the reason text.
    for &Encoding { prefix, eol } in ENCODINGS {
        // Start from original LF input so a previous conversion cannot supply a second BOM.
        let project = Fixture::from_project(CASE_PRESERVE_RUST_REASONS_ACROSS_ENCODINGS);
        // Apply the same encoding to the Rust, SQLx and locking examples.
        for file in [QUEUE_RS, QUERIES_RS, LOCKS_RS] {
            // Normalize existing CRLF before applying the requested line ending.
            let text = project
                .read(file)
                .replace(cli::CRLF, cli::LF)
                .replace(cli::LF, eol);
            project.revise(file, format!("{prefix}{text}"));
        }
        assert!(
            Command::new("git")
                .current_dir(project.path())
                .args(["-c", "core.autocrlf=false", "add", "."])
                .status()
                .unwrap()
                .success()
        );
        assert_unexplained_neighbors(&project, false);
        assert_unexplained_neighbors(&project, true);
    }
}
