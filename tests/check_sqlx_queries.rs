// boring:reason[110] Runtime and checked query fixtures use a shared call-site oracle to compare identical syntax under different binding evidence.
pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_ACCEPT_CHECKED_MACROS_AND_AVOID_CLASSIFYING_DYNAMIC_SQL: &str =
    "accept-checked-macros-and-avoid-classifying-dynamic-sql";
const CASE_CHECKED_SQLX_AND_UNRELATED_LOOKALIKES: &str = "checked-sqlx-and-unrelated-lookalikes";
const CASE_QUALIFIED_QUERY_BUILDER_CONSTRUCTORS: &str = "qualified-query-builder-constructors";
const CASE_REVIEW_LITERAL_SQL_IN_SQLX_RUNTIME_FUNCTIONS: &str =
    "review-literal-sql-in-sqlx-runtime-functions";
const CASE_SQLX_REASONS_APPLY_ONLY_TO_MATCHING_CALL: &str =
    "sqlx-reasons-apply-only-to-matching-call";
const FIND_SQL: &str = "find.sql";
const FN_LOAD: &str = "fn load() {}\n";
const QUERIES_RS: &str = "queries.rs";
const RULES_16_60_65_66: &str = "16,60,65,66";
const RULES_16_65: &str = "16,65";
const RULES_16_65_66: &str = "16,65,66";
const RULES_16_66: &str = "16,66";
const RULES_55_58: &str = "55,58";
const RULES_55_58_60: &str = "55,58,60";
const RULES_55_60: &str = "55,60";
const RULES_58_60: &str = "58,60";
const RULES_65_66: &str = "65,66";
const RULE_16: &str = "16";
const RULE_65: &str = "65";
const RULE_66: &str = "66";
const THESE_GENERATED_CALLS_USE_A_RUNTIME_SCHEMA: &str =
    "These generated calls use a runtime schema.";

#[test]
fn reviews_string_literals_in_sqlx_runtime_query_functions() {
    let fixture = Fixture::from_project(CASE_REVIEW_LITERAL_SQL_IN_SQLX_RUNTIME_FUNCTIONS);
    let result = fixture.run(cli::CHECK_SQLX_QUERIES, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    const CALL_LINES: &[u64] = &[2, 3, 5];
    assert!(
        findings
            .iter()
            .map(|finding| finding[cli::LINE_KEY].as_u64().unwrap())
            .eq(CALL_LINES.iter().copied()),
        "{findings:?}"
    );
    // The legacy command must retain the same severity for each call.
    for finding in findings {
        // The legacy command identifies static text separately from dynamic SQL.
        assert_eq!(finding["rule"], "SQLX_STATIC_RUNTIME_QUERY");
        assert_eq!(finding["severity"], "review");
    }
}

#[test]
fn accepts_checked_macros_and_flags_the_dynamic_call_for_review() {
    let fixture =
        Fixture::from_project(CASE_ACCEPT_CHECKED_MACROS_AND_AVOID_CLASSIFYING_DYNAMIC_SQL);
    let result = fixture.run(cli::CHECK_SQLX_QUERIES, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["rule_number"], 66);
    assert_eq!(rows[0]["rule"], "SQLX_RUNTIME_QUERY");
    assert_eq!(rows[0]["line"], 4);
}

const RUNTIME: &str = "static-inputs-to-runtime-sqlx";
const UNCHECKED: &str = "unchecked-sqlx-macros-and-sql-locations";
const DYNAMIC: &str = "runtime-sqlx-calls-and-query-builders";
const STATIC_SITES: [Site; 6] = [
    Site {
        number: 16,
        path: QUERIES_RS,
        line: 2,
    },
    Site {
        number: 16,
        path: QUERIES_RS,
        line: 3,
    },
    Site {
        number: 16,
        path: QUERIES_RS,
        line: 4,
    },
    Site {
        number: 16,
        path: QUERIES_RS,
        line: 6,
    },
    Site {
        number: 16,
        path: QUERIES_RS,
        line: 9,
    },
    Site {
        number: 16,
        path: QUERIES_RS,
        line: 11,
    },
];
const UNCHECKED_SITES: [Site; 6] = [
    Site {
        number: 65,
        path: QUERIES_RS,
        line: 2,
    },
    Site {
        number: 65,
        path: QUERIES_RS,
        line: 5,
    },
    Site {
        number: 65,
        path: QUERIES_RS,
        line: 6,
    },
    Site {
        number: 65,
        path: QUERIES_RS,
        line: 7,
    },
    Site {
        number: 65,
        path: QUERIES_RS,
        line: 8,
    },
    Site {
        number: 65,
        path: QUERIES_RS,
        line: 9,
    },
];
const DYNAMIC_SITES: [Site; 10] = [
    Site {
        number: 66,
        path: QUERIES_RS,
        line: 2,
    },
    Site {
        number: 66,
        path: QUERIES_RS,
        line: 5,
    },
    Site {
        number: 66,
        path: QUERIES_RS,
        line: 6,
    },
    Site {
        number: 66,
        path: QUERIES_RS,
        line: 7,
    },
    Site {
        number: 66,
        path: QUERIES_RS,
        line: 8,
    },
    Site {
        number: 66,
        path: QUERIES_RS,
        line: 9,
    },
    Site {
        number: 66,
        path: QUERIES_RS,
        line: 10,
    },
    Site {
        number: 66,
        path: QUERIES_RS,
        line: 11,
    },
    Site {
        number: 66,
        path: QUERIES_RS,
        line: 12,
    },
    Site {
        number: 66,
        path: QUERIES_RS,
        line: 13,
    },
];

const STATIC_RUNTIME: u16 = 16;
const UNCHECKED_MACRO: u16 = 65;
const DYNAMIC_RUNTIME: u16 = 66;

// Each expected SQLx diagnostic pins the call site as well as the policy.
#[derive(Clone, Debug, PartialEq)]
struct Site<'a> {
    number: u16,
    path: &'a str,
    line: u64,
}

fn assert_sites(project: &Fixture, args: &[&str], expected: &[Site<'_>]) {
    let rows = project.check_json(args, i32::from(!expected.is_empty()));
    assert_eq!(rows.len(), expected.len(), "{rows:?}");
    // Compare in source order so identical calls on distinct lines remain distinguishable.
    let actual = rows.iter().map(|row| {
        // Reject out-of-range numbers before comparing them with the typed catalog.
        let number = u16::try_from(row[cli::RULE_NUMBER_KEY].as_u64().unwrap()).unwrap();
        // SQL structure diagnostics use their own labels alongside SQLx findings.
        match number {
            // A string literal passed to a runtime function is still a runtime query.
            STATIC_RUNTIME => assert_eq!(row["rule"], "SQLX_STATIC_RUNTIME_QUERY"),
            // Unchecked macros need their own review even when their SQL is static.
            UNCHECKED_MACRO => assert_eq!(row["rule"], "SQLX_UNCHECKED_QUERY"),
            // Dynamic calls and builders share the runtime policy.
            DYNAMIC_RUNTIME => assert_eq!(row["rule"], "SQLX_RUNTIME_QUERY"),
            // Other SQL structure checks are compared by number and location below.
            _ => {}
        }
        Site {
            number,
            path: row[cli::PATH_KEY].as_str().unwrap(),
            line: row[cli::LINE_KEY].as_u64().unwrap(),
        }
    });
    assert!(
        actual.eq(expected.iter().cloned()),
        "expected {expected:?}, received {rows:?}"
    );
}

#[test]
fn static_arguments_to_runtime_functions_are_located_at_their_source() {
    const SQL_SITES: &[Site] = &[
        Site {
            number: 55,
            path: QUERIES_RS,
            line: 2,
        },
        Site {
            number: 55,
            path: QUERIES_RS,
            line: 6,
        },
    ];
    let project = Fixture::from_project(RUNTIME);
    assert_sites(&project, &[cli::RULE_FLAG, RULE_16], &STATIC_SITES);
    assert_sites(&project, &[cli::RULE_FLAG, RULES_65_66], &[]);
    // Both the direct query_with literal and the complete concat! expression lack a key.
    assert_sites(&project, &[cli::RULE_FLAG, RULES_55_60], SQL_SITES);
}

#[test]
fn unchecked_macros_are_distinct_from_runtime_calls_and_from_sql_diagnostics() {
    const SQL_SITES: &[Site] = &[
        Site {
            number: 58,
            path: FIND_SQL,
            line: 1,
        },
        Site {
            number: 55,
            path: QUERIES_RS,
            line: 3,
        },
        Site {
            number: 58,
            path: QUERIES_RS,
            line: 5,
        },
        Site {
            number: 58,
            path: QUERIES_RS,
            line: 6,
        },
    ];
    let project = Fixture::from_project(UNCHECKED);
    assert_sites(&project, &[cli::RULE_FLAG, RULE_65], &UNCHECKED_SITES);
    assert_sites(&project, &[cli::RULE_FLAG, RULES_16_66], &[]);
    // Each file macro points to the same SQL file. Its path must never be parsed as SQL.
    assert_sites(&project, &[cli::RULE_FLAG, RULES_55_58_60], SQL_SITES);
}

#[test]
fn checked_macros_and_unrelated_functions_have_no_sqlx_warnings() {
    const SQL_SITES: &[Site] = &[Site {
        number: 58,
        path: QUERIES_RS,
        line: 14,
    }];
    let project = Fixture::from_project(CASE_CHECKED_SQLX_AND_UNRELATED_LOOKALIKES);
    assert_sites(&project, &[cli::RULE_FLAG, RULES_16_65_66], &[]);
    // The lock appears in the full concatenated statement. A bind value is never SQL.
    assert_sites(&project, &[cli::RULE_FLAG, RULES_58_60], SQL_SITES);
}

#[test]
fn runtime_queries_raw_sql_and_builders_are_located_at_the_call() {
    let project = Fixture::from_project(DYNAMIC);
    assert_sites(&project, &[cli::RULE_FLAG, RULE_66], &DYNAMIC_SITES);
    assert_sites(&project, &[cli::RULE_FLAG, RULES_16_65], &[]);
}

#[test]
fn reasons_follow_the_call_and_leave_the_sql_structure_checks_intact() {
    const SQL_SITES: &[Site] = &[
        Site {
            number: 55,
            path: QUERIES_RS,
            line: 4,
        },
        Site {
            number: 58,
            path: QUERIES_RS,
            line: 7,
        },
    ];
    const QUERY_SITES: &[Site] = &[
        Site {
            number: 16,
            path: QUERIES_RS,
            line: 12,
        },
        Site {
            number: 65,
            path: QUERIES_RS,
            line: 14,
        },
        Site {
            number: 66,
            path: QUERIES_RS,
            line: 16,
        },
        Site {
            number: 66,
            path: QUERIES_RS,
            line: 19,
        },
        Site {
            number: 65,
            path: QUERIES_RS,
            line: 22,
        },
    ];
    let project = Fixture::from_project(CASE_SQLX_REASONS_APPLY_ONLY_TO_MATCHING_CALL);
    assert_sites(&project, &[cli::RULE_FLAG, RULES_16_65_66], QUERY_SITES);
    assert_sites(&project, &[cli::RULE_FLAG, RULES_55_58], SQL_SITES);
}

#[test]
fn staged_sqlx_review_uses_the_original_calls_when_the_worktree_is_fixed() {
    // Pair each project with its original call sites before replacing the working copy.
    struct StagedCase {
        name: &'static str,
        sites: &'static [Site<'static>],
    }
    const ALL: &[&str] = &["."];
    // Replace only worktree content after staging each family of query calls.
    for StagedCase { name, sites } in [
        StagedCase {
            name: RUNTIME,
            sites: &STATIC_SITES,
        },
        StagedCase {
            name: UNCHECKED,
            sites: &UNCHECKED_SITES,
        },
        StagedCase {
            name: DYNAMIC,
            sites: &DYNAMIC_SITES,
        },
    ] {
        // Stage a fresh copy to avoid carrying index edits between query families.
        let project = Fixture::from_project(name);
        project.stage(ALL);
        project.revise(QUERIES_RS, FN_LOAD);
        assert_sites(&project, &[cli::RULE_FLAG, RULES_16_65_66], &[]);
        assert_sites(
            &project,
            &[cli::STAGED_FLAG, cli::RULE_FLAG, RULES_16_65_66],
            sites,
        );
    }
}

#[test]
fn default_check_reports_each_query_policy_and_keeps_exemptions_independent() {
    let project = Fixture::from_project(CASE_SQLX_REASONS_APPLY_ONLY_TO_MATCHING_CALL);
    let output = project.run(cli::CHECK, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    // Each query family must be enabled independently by default.
    for rule in [STATIC_RUNTIME, UNCHECKED_MACRO, DYNAMIC_RUNTIME] {
        // Check each policy independently so one missing family cannot hide behind another.
        assert!(
            rows.iter().any(|row| row["rule_number"] == rule),
            "{rows:?}"
        );
    }
    let saved = project.run(
        cli::EXEMPT,
        &[
            RULE_66,
            cli::FILE_FLAG,
            QUERIES_RS,
            cli::REASON_FLAG,
            THESE_GENERATED_CALLS_USE_A_RUNTIME_SCHEMA,
        ],
    );
    assert!(saved.status.success(), "{saved:?}");
    let result = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULES_16_65_66, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(result.status.code(), Some(1));
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 5);
    // Only runtime calls should inherit the file exemption.
    for row in findings {
        // Static and unchecked sites must retain their original review severity.
        assert_eq!(row["severity"] == "exempt", row["rule_number"] == 66);
    }
}

#[test]
fn qualified_builder_constructors_require_an_explicit_sqlx_owner() {
    const QUERY_SITES: &[Site] = &[
        Site {
            number: 66,
            path: QUERIES_RS,
            line: 2,
        },
        Site {
            number: 66,
            path: QUERIES_RS,
            line: 3,
        },
        Site {
            number: 66,
            path: QUERIES_RS,
            line: 9,
        },
    ];
    let project = Fixture::from_project(CASE_QUALIFIED_QUERY_BUILDER_CONSTRUCTORS);
    assert_sites(&project, &[cli::RULE_FLAG, RULES_16_60_65_66], QUERY_SITES);
}

const SKIP_CASES: &str = "skip-independent-sources";
const SKIPPED_SOURCE: &str = "cases/broken.rs";

#[test]
fn standalone_sqlx_review_prunes_before_parsing_and_preserves_neighboring_names() {
    let fixture = Fixture::from_project(SKIP_CASES);
    let full = fixture.run(cli::CHECK_SQLX_QUERIES, cli::JSON_OUTPUT);
    assert_eq!(full.status.code(), Some(1), "{full:?}");
    let rows: Vec<Value> = serde_json::from_slice(&full.stdout).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], "cases-old/save.rs");
    let explicit = fixture.run(
        cli::CHECK_SQLX_QUERIES,
        &[cli::FORMAT_FLAG, cli::JSON, SKIPPED_SOURCE],
    );
    assert!(explicit.status.success(), "{explicit:?}");
    assert!(
        serde_json::from_slice::<Vec<Value>>(&explicit.stdout)
            .unwrap()
            .is_empty()
    );
}
