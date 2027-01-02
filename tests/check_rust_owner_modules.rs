pub mod cli;

use cli::Fixture;
use serde_json::Value;

const AGENTS_MD_RECORDS_WHEN_TO_USE_PROPTEST: &str = "AGENTS.md records when to use proptest.";
const CARGO_NET_OFFLINE: &str = "CARGO_NET_OFFLINE";
// The owner check must explain the proposed placement at the declaration site.
#[derive(Debug, PartialEq)]
struct OwnershipIssue<'a> {
    path: &'a str,
    line: u64,
    cause: &'a str,
}
const PROPERTY_RULE: u64 = 49;
const TEST_OWNER_RULE: u64 = 44;
const CASE_RUST_ANALYZER_OWNERSHIP_REGRESSION: &str = "rust-analyzer-ownership-regression";
const CASE_RUST_PROPERTY_TEST_REMINDER: &str = "rust property test reminder";
const CASE_RUST_TEST_PLACEMENT_REMINDER: &str = "rust test placement reminder";
const CASE_STREAMING_POLICY_AND_MATERIALIZATION: &str = "streaming-policy-and-materialization";
const REASON_AGENTS_MD_RECORDS_THE_RUST_TEST_PLACEMENT_CONVENTION: &str =
    "AGENTS.md records the Rust test placement convention.";
const REASON_AGENTS_MD_RECORDS_THE_STREAMING_AND_MEMORY: &str =
    "AGENTS.md records the streaming and memory reuse convention.";
const RULES_24_52: &str = "24,52";
const RULES_44_49: &str = "44,49";
const RULE_44: &str = "44";
const RULE_49: &str = "49";
const RULE_52: &str = "52";
const RUST_OWNER_MODULE: &str = "RUST_OWNER_MODULE";
const TRUE_TEXT: &str = "true";

#[test]
#[ignore = "requires the rust-analyzer toolchain component"]
fn resolves_module_owners_and_type_aliases() {
    let fixture = Fixture::from_project(CASE_RUST_ANALYZER_OWNERSHIP_REGRESSION);

    // The fixture has no dependencies. Cargo can skip registry requests for sysroot tooling.
    let output = cli::command()
        .current_dir(fixture.path())
        .env(CARGO_NET_OFFLINE, TRUE_TEXT)
        .args([cli::CHECK, cli::FORMAT_FLAG, cli::JSON])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let actual: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    // boring:reason[24] Preserve the ordered ownership messages and line numbers for readable multi-file failure diffs.
    let actual: Vec<_> = actual
        .iter()
        .filter(|finding| finding[cli::RULE_KEY] == RUST_OWNER_MODULE)
        .map(|finding| {
            // Reject a matching label emitted under the wrong numeric selector.
            assert_eq!(finding["rule_number"], 27);
            OwnershipIssue {
                path: finding[cli::PATH_KEY].as_str().unwrap(),
                line: finding[cli::LINE_KEY].as_u64().unwrap(),
                cause: finding[cli::CAUSE_KEY].as_str().unwrap(),
            }
        })
        .collect();
    assert_eq!(
        actual,
        [
            OwnershipIssue {
                path: "lib.rs",
                line: 6,
                cause: "Declare test_support_for_validate under crate::orders::validate."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 7,
                cause: "Declare exactly one module doc field `theme: normalization`."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 11,
                cause: "The declared owner \"unknown\" is missing or ambiguous."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 19,
                cause: "This impl belongs in crate::orders or one of its child modules."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 21,
                cause: "Declare type \"not_a_type\" in its owner module."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 26,
                cause: "The declared owner \"parse\" is missing or ambiguous."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 27,
                cause: "test_support_for_ declares one target."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 28,
                cause: "Name a unit-test module tests_for_<target>."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 33,
                cause: "impls_for_first declares impls for \"first\", but this impl has Self type \"second\"."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 36,
                cause: "Add inner module docs explaining why these functions belong together."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 37,
                cause: "Use funcs_for_<snake_case_name> as the module name."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 38,
                cause: "Module docs use the mod declaration for scope and the module name for a concrete target."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 46,
                cause: "Add inner module docs explaining why these impls belong to this theme."
            },
            OwnershipIssue {
                path: "lib.rs",
                line: 54,
                cause: "This impl belongs in crate::orders or one of its child modules."
            },
        ],
    );
}

#[test]
fn test_placement_can_be_exempted_at_repository_scope() {
    let fixture = Fixture::empty(CASE_RUST_TEST_PLACEMENT_REMINDER);
    let check = || {
        // Read the placement reminder independently of other repository decisions.
        fixture.run(
            cli::CHECK,
            &[cli::RULE_FLAG, RULE_44, cli::FORMAT_FLAG, cli::JSON],
        )
    };
    let first = check();
    assert_eq!(first.status.code(), Some(1));
    let reason = REASON_AGENTS_MD_RECORDS_THE_RUST_TEST_PLACEMENT_CONVENTION;
    let exempt = fixture.run(
        cli::EXEMPT,
        &[RULE_44, cli::REPOSITORY_FLAG, cli::REASON_FLAG, reason],
    );
    assert!(exempt.status.success(), "{exempt:?}");
    let second = check();
    assert_eq!(second.status.code(), Some(0), "{second:?}");
    let findings: Vec<Value> = serde_json::from_slice(&second.stdout).unwrap();
    assert_eq!(findings[0]["rule_number"], 44);
    assert_eq!(findings[0]["exemption_reason"], reason);
}

#[test]
fn property_test_review_has_an_independent_repository_exemption() {
    let fixture = Fixture::empty(CASE_RUST_PROPERTY_TEST_REMINDER);
    let check = || {
        // Check the property testing decision through its own selector.
        fixture.run(
            cli::CHECK,
            &[cli::RULE_FLAG, RULES_44_49, cli::FORMAT_FLAG, cli::JSON],
        )
    };
    assert_eq!(check().status.code(), Some(1));
    let reason = AGENTS_MD_RECORDS_WHEN_TO_USE_PROPTEST;
    let exempt = fixture.run(
        cli::EXEMPT,
        &[RULE_49, cli::REPOSITORY_FLAG, cli::REASON_FLAG, reason],
    );
    assert!(exempt.status.success(), "{exempt:?}");
    let output = check();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let property = findings
        .iter()
        .find(|row| row[cli::RULE_NUMBER_KEY] == PROPERTY_RULE)
        .unwrap();
    assert_eq!(property["exemption_reason"], reason);
    let placement = findings
        .iter()
        .find(|row| row[cli::RULE_NUMBER_KEY] == TEST_OWNER_RULE)
        .unwrap();
    assert_eq!(placement["severity"], "review");
}

#[test]
fn streaming_policy_is_independent_of_materialization_review() {
    let fixture = Fixture::from_project(CASE_STREAMING_POLICY_AND_MATERIALIZATION);
    let output = fixture.run(
        cli::EXEMPT,
        &[
            RULE_52,
            cli::REPOSITORY_FLAG,
            cli::REASON_FLAG,
            REASON_AGENTS_MD_RECORDS_THE_STREAMING_AND_MEMORY,
        ],
    );
    assert!(output.status.success(), "{output:?}");
    let output = fixture.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULES_24_52, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        findings
            .iter()
            .find(|row| row["rule_number"] == 52)
            .unwrap()["severity"],
        "exempt"
    );
    assert_eq!(
        findings
            .iter()
            .find(|row| row["rule_number"] == 24)
            .unwrap()["severity"],
        "review"
    );
}

const HEADER_LAYOUT: &str = "theme-before-length";
const THEME_FILE: &str = "funcs_for_protocol.rs";
const BOTH_RULES: &str = "27,110";
const SOURCE_RULE: &str = "110";
const REVIEWED_LINES: usize = 400;
const ENTRY: &str = "const _: u16 = OPEN;\n";
const OPEN_CODE: &str = "pub const OPEN: u16 = 1;\n";
const HEADER_REASON: &str =
    "// boring:reason[110] Keeping the table in wire order makes version comparisons auditable.\n";
const DESCRIPTION: &str = "//! Declare message codes in the order used by the protocol.\n";
const ALL_PROJECT_FILES: &[&str] = &["."];
const EMPTY_TEXT: &str = "";
const ONE_DIAGNOSTIC: usize = 1;
const ONLY_ROW: usize = 0;
const LENGTH_CODE: &str = "LENGTH";

#[test]
#[ignore = "requires the rust-analyzer toolchain component"]
fn theme_docs_and_file_approval_coexist_above_the_review_boundary() {
    let project = Fixture::from_project(HEADER_LAYOUT);
    let header = project.read(THEME_FILE);
    let long = format!("{header}{}", ENTRY.repeat(REVIEWED_LINES));
    project.revise(THEME_FILE, &long);
    project.stage(ALL_PROJECT_FILES);
    assert!(
        project
            .check_json(&[cli::RULE_FLAG, BOTH_RULES], cli::SUCCESS)
            .is_empty()
    );
    // A reason is an ordinary comment and cannot supply the missing theme explanation.
    project.revise(THEME_FILE, long.replace(DESCRIPTION, EMPTY_TEXT));
    let missing = project.check_json(&[cli::RULE_FLAG, BOTH_RULES], cli::FINDINGS);
    assert_eq!(missing.len(), ONE_DIAGNOSTIC, "{missing:?}");
    assert_eq!(missing[ONLY_ROW][cli::RULE_KEY], RUST_OWNER_MODULE);

    // Keep the valid theme intact and remove only the file-level approval.
    project.revise(THEME_FILE, long.replace(HEADER_REASON, EMPTY_TEXT));
    let rows = project.check_json(&[cli::RULE_FLAG, SOURCE_RULE], cli::FINDINGS);
    assert_eq!(rows.len(), ONE_DIAGNOSTIC);
    assert_eq!(rows[ONLY_ROW][cli::RULE_KEY], LENGTH_CODE);
}

const THEME_LINE: &str = "//! theme: protocol\n";
const OUT_OF_ORDER: &str = "// boring:reason[110] Keeping the table in wire order makes version comparisons auditable.\n//! theme: protocol\n//! Declare message codes in the order used by the protocol.\n";
const COMMAND_FILE: &str = "lib.rs";
const FREE_LAYOUT: &str = "// boring:reason[110] Preserve a single code table.\n//! Keep the API declarations adjacent.\npub mod funcs_for_protocol;\n";
const SOURCE_ONLY: &str = "27";
const FIRST_HEADER_LINE: u64 = 1;
const EXPECT_LAYOUT: &str = "//! theme:";
#[test]
#[ignore = "requires the rust-analyzer toolchain component"]
fn only_declared_themes_enable_the_ordered_header_contract() {
    let project = Fixture::from_project(HEADER_LAYOUT);
    // An ordinary crate with a length reason before its docs makes no theme declaration.
    project.revise(COMMAND_FILE, FREE_LAYOUT);
    project.revise(THEME_FILE, format!("{OUT_OF_ORDER}{OPEN_CODE}"));
    project.stage(ALL_PROJECT_FILES);
    let rows = project.check_json(&[cli::RULE_FLAG, SOURCE_ONLY], cli::FINDINGS);
    assert_eq!(rows.len(), ONE_DIAGNOSTIC, "{rows:?}");
    let finding = &rows[ONLY_ROW];
    assert_eq!(finding[cli::PATH_KEY], THEME_FILE);
    assert_eq!(finding[cli::LINE_KEY], FIRST_HEADER_LINE);
    assert_eq!(finding[cli::RULE_KEY], RUST_OWNER_MODULE);
    assert!(
        finding[cli::CAUSE_KEY]
            .as_str()
            .unwrap()
            .contains(EXPECT_LAYOUT)
    );
    // A themed file does not need a length approval unless it crosses the threshold.
    project.revise(THEME_FILE, format!("{THEME_LINE}{DESCRIPTION}{OPEN_CODE}"));
    assert!(
        project
            .check_json(&[cli::RULE_FLAG, BOTH_RULES], cli::SUCCESS)
            .is_empty()
    );
}
