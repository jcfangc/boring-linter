mod test_support_for_cli;

use test_support_for_cli::Fixture;

const PROJECT: &str = "audit-hooks";
const AUDIT: &str = "migrations/0001_audit.sql";
const FORWARD: &str = "migrations/0002_forward.sql";
const INLINE: &str = "bootstrap.rs";

#[test]
fn declarations_and_replacements_in_migrations_need_their_own_reasons() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(AUDIT);
    let rows = project.check_json(&["--rule", "60,77,87", AUDIT], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 5, 10, 18, 19].map(|line| (87, line)),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .all(|row| { row["rule"] == "SQL_IMPLICIT_ACTION" && row["severity"] == "review" })
    );
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains(r#""Audit Orders" on shop.orders"#)
    );
    assert!(
        rows[3]["cause"]
            .as_str()
            .unwrap()
            .contains("DELETE on audit.history")
    );
    let mut default = project.check_json(&[AUDIT], 1);
    default.retain(|row| row["rule_number"] == 87);
    assert_eq!(default, rows);
}

#[test]
fn a_parenthesized_list_of_actions_belongs_to_one_rule() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,87", FORWARD], 1);
    assert_eq!(Fixture::sites(&rows), [(87, 1), (87, 5)], "{rows:#?}");
}

#[test]
fn text_function_bodies_drops_renames_and_plans_do_not_install_actions() {
    let project = Fixture::from_project(PROJECT);
    assert!(
        project
            .check_json(&["--rule", "60,87", "undo.SQL"], 0)
            .is_empty()
    );
}

#[test]
fn sqlx_reports_each_declaration_at_the_rust_argument_and_uses_rust_reasons() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,87", INLINE], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [3, 5, 10, 10].map(|line| (87, line)),
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["path"] == INLINE));
    assert!(
        rows[2]["cause"]
            .as_str()
            .unwrap()
            .contains("SQL line 3, column 9")
    );
    assert!(
        rows[3]["cause"]
            .as_str()
            .unwrap()
            .contains("SQL line 4, column 9")
    );
}

#[test]
fn a_migration_exception_does_not_explain_an_implicit_action() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&["--rule", "60,77,87", "setup.sql"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(87, 2), (77, 4), (87, 6), (77, 6)],
        "{rows:#?}"
    );
}

#[test]
fn malformed_declarations_belong_to_rule_60_without_hiding_later_ones() {
    let project = Fixture::from_project("parse-recovery");
    let rows = project.check_json(&["--rule", "60,87"], 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(60, 1), (87, 2), (87, 3), (87, 3)],
        "{rows:#?}"
    );
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
}

#[test]
fn staged_sql_and_rust_only_use_staged_file_and_directory_exemptions() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[FORWARD, INLINE]);
    project.write(FORWARD, "SELECT 1;\n");
    project.write(INLINE, "fn install() {}\n");
    assert!(
        project
            .check_json(&["--rule", "87", FORWARD, INLINE], 0)
            .is_empty()
    );
    // Both exceptions must reach the index before they can affect the staged review.
    for (scope, path) in [("--file", INLINE), ("--directory", "migrations")] {
        let output = project.run(
            "exempt",
            &[
                "87",
                scope,
                path,
                "--reason",
                "Keep an audit trail for every order import.",
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = ["--staged", "--rule", "87"];
    let rows = project.check_json(&args, 1);
    assert_eq!(
        Fixture::sites(&rows),
        [3, 5, 10, 10, 1, 5].map(|line| (87, line))
    );
    assert_eq!(rows[4]["path"], FORWARD);
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    project.stage(&["boring.lock"]);
    let exempt = project.check_json(&args, 0);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
