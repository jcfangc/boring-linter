mod test_support_for_cli;

use test_support_for_cli::Fixture;

const PROJECT: &str = "stock-counts";

#[test]
fn default_and_targeted_scans_detect_casts_and_pair_each_tuple_position() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,88,89", "apply.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4, 5].map(|line| (88, line)),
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
    let mut default = project.check_json(&[], 1);
    default.retain(|row| row["rule_number"] == 88);
    assert_eq!(default, project.check_json(&["--rule", "88"], 1));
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
    let rows = project.check_json(&["--rule", "60,88", "bypasses.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        (1..=19).map(|line| (88, line)).collect::<Vec<_>>(),
        "{rows:#?}"
    );
}

#[test]
fn reassigning_the_lookup_value_does_not_check_the_other_columns() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,88,89", "reused.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 2, 3, 4].map(|line| (88, line)),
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
    let alternatives = "(active OR retired) AND ".repeat(128);
    project.write(
        "apply.sql",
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
    project.use_crlf("reasons.sql");
    let rows = project.check_json(&["--rule", "60,88,89", "reasons.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [
            (88, 5),
            (88, 7),
            (88, 9),
            (88, 11),
            (88, 14),
            (88, 16),
            (89, 18),
            (88, 20)
        ],
        "{rows:#?}"
    );
}

#[test]
fn staged_sqlx_arguments_and_exemptions_share_the_index_snapshot() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&["import.rs"]);
    project.write("import.rs", "fn import() {}\n");
    assert!(
        project
            .check_json(&["--rule", "88", "import.rs"], 0)
            .is_empty()
    );
    let result = project.run(
        "exempt",
        &[
            "88",
            "--file",
            "import.rs",
            "--reason",
            "Import signed counts.",
        ],
    );
    assert!(result.status.success(), "{result:?}");
    let args = ["--staged", "--rule", "60,88"];
    let rows = project.check_json(&args, 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(88, 3), (88, 9), (88, 9)],
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .all(|row| row["path"] == "import.rs" && row["severity"] == "review")
    );
    assert_ne!(rows[1]["cause"], rows[2]["cause"]);
    project.stage(&["boring.lock"]);
    let exempt = project.check_json(&args, 0);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
