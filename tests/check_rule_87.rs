pub mod cli;

use cli::Fixture;

const CASE_PARSE_RECOVERY: &str = "parse-recovery";
const FN_INSTALL: &str = "fn install() {}\n";
const KEEP_AN_AUDIT_TRAIL_FOR_EVERY_ORDER_IMPORT: &str =
    "Keep an audit trail for every order import.";
const MIGRATIONS: &str = "migrations";
const ORIGINAL_QUERY: &str = "SELECT 1;\n";
const RULES_60_77_87: &str = "60,77,87";
const RULES_60_87: &str = "60,87";
const RULE_87: &str = "87";
const SETUP_SQL: &str = "setup.sql";

const PROJECT: &str = "audit-hooks";
const AUDIT: &str = "migrations/0001_audit.sql";
const FORWARD: &str = "migrations/0002_forward.sql";
const INLINE: &str = "bootstrap.rs";

const CHECKED_RULE: u64 = 87;

#[test]
fn declarations_and_replacements_in_migrations_need_their_own_reasons() {
    let project = Fixture::from_project(PROJECT);
    project.use_crlf(AUDIT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_77_87, AUDIT], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [1, 5, 10, 18, 19].map(|line| cli::site(87, line)),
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
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(&[AUDIT], CHECKED_RULE, &rows);
}

#[test]
fn a_parenthesized_list_of_actions_belongs_to_one_rule() {
    let project = Fixture::from_project(PROJECT);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_87, FORWARD], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(87, 1), cli::site(87, 5)],
        "{rows:#?}"
    );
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
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_87, INLINE], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [3, 5, 10, 10].map(|line| cli::site(87, line)),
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
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_77_87, SETUP_SQL], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(87, 2),
            cli::site(77, 4),
            cli::site(87, 6),
            cli::site(77, 6)
        ],
        "{rows:#?}"
    );
}

#[test]
fn malformed_declarations_belong_to_rule_60_without_hiding_later_ones() {
    let project = Fixture::from_project(CASE_PARSE_RECOVERY);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_87], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(60, 1),
            cli::site(87, 2),
            cli::site(87, 3),
            cli::site(87, 3)
        ],
        "{rows:#?}"
    );
    assert_ne!(rows[2]["cause"], rows[3]["cause"]);
}

#[test]
fn staged_sql_and_rust_only_use_staged_file_and_directory_exemptions() {
    let project = Fixture::from_project(PROJECT);
    project.stage(&[FORWARD, INLINE]);
    project.revise(FORWARD, ORIGINAL_QUERY);
    project.revise(INLINE, FN_INSTALL);
    assert!(
        project
            .check_json(&["--rule", "87", FORWARD, INLINE], 0)
            .is_empty()
    );
    // Both exceptions must reach the index before they can affect the staged review.
    // Exercise each scope with its own path so a swapped selector cannot pass.
    for cli::Scope { flag: scope, path } in [
        cli::Scope {
            flag: cli::FILE_FLAG,
            path: INLINE,
        },
        cli::Scope {
            flag: cli::DIRECTORY_FLAG,
            path: MIGRATIONS,
        },
    ] {
        // Record migration and inline SQL exceptions separately before staging.
        let output = project.run(
            cli::EXEMPT,
            &[
                RULE_87,
                scope,
                path,
                cli::REASON_FLAG,
                KEEP_AN_AUDIT_TRAIL_FOR_EVERY_ORDER_IMPORT,
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = [cli::STAGED_FLAG, cli::RULE_FLAG, RULE_87];
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [3, 5, 10, 10, 1, 5].map(|line| cli::site(87, line))
    );
    assert_eq!(rows[4]["path"], FORWARD);
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    project.stage(&[cli::LOCK_FILE]);
    let exempt = project.check_json(&args, cli::SUCCESS);
    assert_eq!(Fixture::sites(&exempt), Fixture::sites(&rows));
    assert!(exempt.iter().all(|row| row["severity"] == "exempt"));
}
