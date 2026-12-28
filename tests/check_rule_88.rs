pub mod cli;

use cli::Fixture;

const ACTIVE_OR_RETIRED_AND: &str = "(active OR retired) AND ";
const APPLY_SQL: &str = "apply.sql";
const BYPASSES_SQL: &str = "bypasses.sql";
const FN_IMPORT: &str = "fn import() {}\n";
const IMPORT_RS: &str = "import.rs";
const IMPORT_SIGNED_COUNTS: &str = "Import signed counts.";
const REASONS_SQL: &str = "reasons.sql";
const REUSED_SQL: &str = "reused.sql";
const RULES_60_88: &str = "60,88";
const RULES_60_88_89: &str = "60,88,89";
const RULE_88: &str = "88";

const PROJECT: &str = "stock-counts";

const CHECKED_RULE: u64 = 88;

const DISJUNCTION_COUNT: usize = 128;

#[test]
fn default_and_targeted_scans_detect_casts_and_pair_each_tuple_position() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_88_89, APPLY_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 5].map(|line| cli::site(88, line)),
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| {
        row["rule"] == "SQL_UPDATE_PARAMETER_OVERWRITE"
            && row["severity"] == "review"
            && row["remedy"]
                .as_str()
                .unwrap()
                .contains("boring:reason[88]")
    }));
    assert!(rows[2]["cause"].as_str().unwrap().contains("qty, \"Lot\""));
    assert!(!rows[3]["cause"].as_str().unwrap().contains("note"));
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(
        &[],
        CHECKED_RULE,
        &project.check_json(&[cli::RULE_FLAG, RULE_88], cli::FINDINGS),
    );
}

#[test]
fn the_previous_value_or_a_column_changed_with_it_can_supply_equality() {
    let project = Fixture::from_project(PROJECT);
    assert!(
        project
            .check_json(&["--rule", "60,88,89", "expected.sql"], 0)
            .is_empty()
    );
}

#[test]
fn a_mere_mention_or_optional_check_cannot_protect_an_overwrite() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_88, BYPASSES_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        (1..=19).map(|line| cli::site(88, line)).collect::<Vec<_>>(),
        "{rows:#?}"
    );
}

#[test]
fn reassigning_the_lookup_value_does_not_check_the_other_columns() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_88_89, REUSED_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4].map(|line| cli::site(88, line)),
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| {
        row["cause"]
            .as_str()
            .unwrap()
            .contains("assigns parameters to qty ")
    }));
}

#[test]
fn long_chains_preserve_the_required_equality_without_enumerating_alternatives() {
    let project = Fixture::from_project(PROJECT);
    let alternatives = ACTIVE_OR_RETIRED_AND.repeat(DISJUNCTION_COUNT);
    project.revise(
        APPLY_SQL,
        format!("UPDATE stock SET qty = $2 WHERE {alternatives}qty = $3;"),
    );
    assert!(
        project
            .check_json(&["--rule", "60,88", "apply.sql"], 0)
            .is_empty()
    );
}

#[test]
fn local_reasons_apply_to_one_update_and_one_check() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(REASONS_SQL);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_60_88_89, REASONS_SQL],
        cli::FINDINGS,
    );
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(88, 5),
            cli::site(88, 7),
            cli::site(88, 9),
            cli::site(88, 11),
            cli::site(88, 14),
            cli::site(88, 16),
            cli::site(89, 18),
            cli::site(88, 20)
        ],
        "{rows:#?}"
    );
}

#[test]
fn staged_sqlx_arguments_and_exemptions_share_the_index_snapshot() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[IMPORT_RS]);
    project.revise(IMPORT_RS, FN_IMPORT);
    assert!(
        project
            .check_json(&["--rule", "88", "import.rs"], 0)
            .is_empty()
    );
    let result = project.run(
        cli::EXEMPT,
        &[
            RULE_88,
            cli::FILE_FLAG,
            IMPORT_RS,
            cli::REASON_FLAG,
            IMPORT_SIGNED_COUNTS,
        ],
    );
    assert!(result.status.success(), "{result:?}");
    let args = [cli::STAGED_FLAG, cli::RULE_FLAG, RULES_60_88];
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(88, 3), cli::site(88, 9), cli::site(88, 9)],
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .all(|row| row["path"] == "import.rs" && row["severity"] == "review")
    );
    assert_ne!(rows[1]["cause"], rows[2]["cause"]);
    project.stage(&[cli::LOCK_FILE]);
    let exempt = project.check_json(&args, cli::SUCCESS);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
