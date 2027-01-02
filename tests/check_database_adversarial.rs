// boring:reason[110] Compare adversarial SQL variants through the same ordered diagnostic site oracle so a parser change is visible across operations.
pub mod cli;

use cli::Fixture;
use serde_json::Value;

const A_REPLACE_SQL: &str = "a_replace.sql";
const B_RESERVE_SQL: &str = "b_reserve.sql";
const CASE_COMPARE_DERIVED_VALUES_ACROSS_QUERY_FILES: &str =
    "compare-derived-values-across-query-files";
const CASE_COMPARE_FIVE_STOCK_WRITES: &str = "compare-five-stock-writes";
const CASE_CONTINUE_AFTER_AN_UNCLOSED_EXPRESSION: &str = "continue-after-an-unclosed-expression";
const CASE_DEFAULT_SQL_DISCOVERY_AND_LEGACY_LANGUAGE_ISOLATION: &str =
    "default-sql-discovery-and-legacy-language-isolation";
const CASE_DETECT_CLAIMED_JOBS_AND_SCHEMA_LOCAL_READ_BEFORE_WRITE: &str =
    "detect-claimed-jobs-and-schema-local-read-before-write";
const CASE_DISTINGUISH_READS_FROM_WRITES_WITH_CTES: &str =
    "distinguish-reads-from-writes-with-ctes";
const CASE_EXPLAIN_THE_TABLE_FACT_ONCE_EVEN_AFTER_RENAMING_COLUMNS: &str =
    "explain-the-table-fact-once-even-after-renaming-columns";
const CASE_IGNORE_NESTED_COMMENT_AND_DOLLAR_QUOTED_SQL_SNIPPETS: &str =
    "ignore-nested-comment-and-dollar-quoted-sql-snippets";
const CASE_INSPECT_EVERY_ALTER_ACTION_INCLUDING_OPTIONAL_COLUMN_KEYWORD: &str =
    "inspect-every-alter-action-including-optional-column-keyword";
const CASE_KEEP_REWRITE_ACTIONS_AND_WRITE_REASONS_SEPARATE: &str =
    "keep-rewrite-actions-and-write-reasons-separate";
const CASE_ONLY_DOCUMENTED_REFERENCE_COLUMNS_NEED_FOREIGN_KEYS: &str =
    "only-documented-reference-columns-need-foreign-keys";
const CASE_ORDER_REPEATED_JOINS_BY_SOURCE: &str = "order-repeated-joins-by-source";
const CASE_RECOGNIZE_MEMBERS_OF_A_COMPOSITE_FOREIGN_KEY: &str =
    "recognize-members-of-a-composite-foreign-key";
const CASE_REJECT_POSITIONAL_AND_INCOMPLETE_TABLE_DECLARATIONS: &str =
    "reject-positional-and-incomplete-table-declarations";
const CASE_REPEATED_JOINS_ONLY_IN_SELECT: &str = "repeated-joins-only-in-select";
const CASE_REPEAT_A_JOIN_INSIDE_A_PARENTHESIZED_RELATION: &str =
    "repeat-a-join-inside-a-parenthesized-relation";
const CASE_RESTRICT_EACH_REVIEW_TO_ITS_OWN_EVIDENCE: &str =
    "restrict-each-review-to-its-own-evidence";
const CASE_SEPARATE_QUOTED_MIXED_CASE_FROM_ORDINARY_TABLES: &str =
    "separate-quoted-mixed-case-from-ordinary-tables";
const CASE_SERIAL_IMPLIES_NON_NULL_WITHOUT_A_PRIMARY_KEY: &str =
    "serial-implies-non-null-without-a-primary-key";
const CASE_SKIP_ONLY_THE_UNEVALUATED_SUBTREE: &str = "skip-only-the-unevaluated-subtree";
const CASE_TABLE_DESCRIPTION_TRACKS_THE_EXACT_COLUMN_SET: &str =
    "table-description-tracks-the-exact-column-set";
const CONSTRAINT_BUYER_FOREIGN_KEY_PURCHASER_REFERENCES_BUYERS_TICKET: &str =
    ", CONSTRAINT buyer FOREIGN KEY (purchaser) REFERENCES buyers(ticket)";
const C_COMPARE_SQL: &str = "c_compare.sql";
const DERIVED: &str = "derived";
const DEVICES_SQL: &str = "devices.sql";
const D_LOCK_SQL: &str = "d_lock.sql";
const EMPTY: &str = "";
const END_COLUMNS: &str = ");";
const E_APPEND_SQL: &str = "e_append.sql";
const FACTS: &str = "facts";
const LOOKUP_SQL: &str = "lookup.sql";
const NAME: &str = "name";
const OBSERVED_AT_TIMESTAMP: &str = "observed_at timestamp";
const OBSERVED_AT_TIMESTAMP_NOT_NULL: &str = "observed_at timestamp NOT NULL, ";
const PURCHASER_BIGINT_NOT_NULL: &str = "purchaser bigint NOT NULL";
const PURCHASER_DERIVED_REFERENCES_PURCHASER: &str =
    r#""purchaser"],"derived":[],"references":["purchaser"]"#;
const PURCHASER_HEADER: &str = r#""purchaser"],"derived":[],"references":[]"#;
const PURPOSE: &str = "purpose";
const READ_TICKET: &str = "SELECT number FROM receipts;";
const RECEIVED_AT_TIMESTAMP: &str = "received_at timestamp";
const REFERENCES: &str = "references";
const REFERENCES_BUYERS: &str = "REFERENCES buyers";
const REFERENCES_BUYERS_TICKET: &str = "REFERENCES buyers(ticket)";
const RULES_53_54_55_56_60: &str = "53,54,55,56,60";
const RULES_53_54_55_58_59_60: &str = "53,54,55,58,59,60";
const RULES_53_54_59_60: &str = "53,54,59,60";
const RULES_53_56_60: &str = "53,56,60";
const RULES_53_60: &str = "53,60";
const RULES_54_55_60: &str = "54,55,60";
const RULES_56_60: &str = "56,60";
const RULES_57_60: &str = "57,60";
const RULES_58_60: &str = "58,60";
const RULES_58_60_82_83_84_85_88_89_90_91_92: &str = "58,60,82,83,84,85,88,89,90,91,92";
const RULES_58_60_85_86: &str = "58,60,85,86";
const RULES_60_82_83_84_85: &str = "60,82,83,84,85";
const RULES_60_82_83_84_85_86_87: &str = "60,82,83,84,85,86,87";
const RULES_60_83_85_87: &str = "60,83,85,87";
const STEPS_SQL: &str = "steps.sql";
const STOCK_SQL: &str = "stock.sql";
const TABLES_SQL: &str = "tables.sql";
const TABLE_HEADER_PREFIX: &str = "-- boring:table ";
const UNITS_INT_NOT_NULL: &str = ", units int NOT NULL);";

fn warnings(project: &Fixture, rules: &str) -> Vec<Value> {
    project.check_json(&[cli::RULE_FLAG, rules], cli::FINDINGS)
}

// Sorting by rule and line keeps repeated diagnostics visible across worker schedules.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Site {
    rule: u64,
    line: u64,
}

// Each stock operation has its own expected set of concurrency signals.
struct Operation {
    file: &'static str,
    expected: &'static [u64],
}

fn assert_sites(project: &Fixture, rules: &str, expected: &[Site]) {
    let rows = warnings(project, rules);
    let sites = {
        // boring:reason[24] Sort one site per diagnostic to compare duplicate findings independently of worker order.
        let mut sites: Vec<_> = rows
            .iter()
            .map(|row| Site {
                rule: row[cli::RULE_NUMBER_KEY].as_u64().unwrap(),
                line: row[cli::LINE_KEY].as_u64().unwrap(),
            })
            .collect();
        sites.sort_unstable();
        sites
    }; // boring:reason[51] Sorting is the only mutation. Comparison uses the final immutable order.
    assert_eq!(sites, expected, "{rows:#?}");
}

const OPERATIONS: &[Operation] = &[
    Operation {
        file: A_REPLACE_SQL,
        expected: &[58, 85, 88, 91, 92],
    },
    Operation {
        file: B_RESERVE_SQL,
        expected: &[85, 91, 92],
    },
    Operation {
        file: C_COMPARE_SQL,
        expected: &[58, 85, 91, 92],
    },
    Operation {
        file: D_LOCK_SQL,
        expected: &[58, 58, 58, 85, 91, 92],
    },
    Operation {
        file: E_APPEND_SQL,
        expected: &[],
    },
];

#[test]
fn five_stock_operations_expose_distinct_local_and_shared_write_evidence() {
    let project = Fixture::from_project(CASE_COMPARE_FIVE_STOCK_WRITES);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULES_58_60_82_83_84_85_88_89_90_91_92],
        cli::FINDINGS,
    );
    // Compare evidence per operation so swapping the blind and guarded cases fails.
    for &Operation { file, expected } in OPERATIONS {
        // Restrict sorting to this file so line numbers shared by separate operations cannot collide.
        let actual = {
            // boring:reason[24] Sort just this operation’s rule numbers while preserving repeated lock findings.
            let mut actual: Vec<_> = rows
                .iter()
                .filter(|row| row[cli::PATH_KEY].as_str().unwrap().ends_with(file))
                .map(|row| row[cli::RULE_NUMBER_KEY].as_u64().unwrap())
                .collect();
            actual.sort_unstable();
            actual
        }; // boring:reason[51] Sorting is the only mutation. Comparison uses the final immutable order.
        assert_eq!(actual, expected, "{file}: {rows:#?}");
    }
}

#[test]
fn a_rewrite_reason_does_not_explain_the_writes_in_its_action_list() {
    const EXPECTED_SITES: &[Site] = &[Site { rule: 85, line: 3 }, Site { rule: 87, line: 7 }];
    let project = Fixture::from_project(CASE_KEEP_REWRITE_ACTIONS_AND_WRITE_REASONS_SEPARATE);
    assert_sites(&project, RULES_60_83_85_87, EXPECTED_SITES);
}

#[test]
fn missing_syntax_never_swallows_the_next_complete_statement() {
    const EXPECTED_SITES: &[Site] = &[
        Site { rule: 58, line: 3 },
        Site { rule: 60, line: 1 },
        Site { rule: 60, line: 7 },
        Site { rule: 60, line: 9 },
        Site { rule: 85, line: 5 },
        Site { rule: 85, line: 8 },
        Site { rule: 86, line: 4 },
    ];
    let project = Fixture::from_project(CASE_CONTINUE_AFTER_AN_UNCLOSED_EXPRESSION);
    project.use_crlf(STEPS_SQL);
    assert_sites(&project, RULES_58_60_85_86, EXPECTED_SITES);
}

#[test]
fn a_skipped_plan_or_empty_copy_never_hides_later_siblings() {
    const EXPECTED_SITES: &[Site] = &[
        Site { rule: 82, line: 11 },
        Site { rule: 83, line: 10 },
        Site { rule: 84, line: 10 },
        Site { rule: 85, line: 9 },
        Site { rule: 85, line: 10 },
        Site { rule: 86, line: 8 },
        Site { rule: 87, line: 17 },
    ];
    let project = Fixture::from_project(CASE_SKIP_ONLY_THE_UNEVALUATED_SUBTREE);
    assert_sites(&project, RULES_60_82_83_84_85_86_87, EXPECTED_SITES);
}

#[test]
fn conflict_overwrite_filter_result_and_mutation_reviews_are_independent() {
    const EXPECTED_SITES: &[Site] = &[
        Site { rule: 82, line: 13 },
        Site { rule: 83, line: 7 },
        Site { rule: 84, line: 11 },
        Site { rule: 85, line: 7 },
    ];
    let project = Fixture::from_project(CASE_RESTRICT_EACH_REVIEW_TO_ITS_OWN_EVIDENCE);
    assert_sites(&project, RULES_60_82_83_84_85, EXPECTED_SITES);
}

#[test]
fn table_documentation_belongs_to_one_statement_independent_of_column_names() {
    let project =
        Fixture::from_project(CASE_EXPLAIN_THE_TABLE_FACT_ONCE_EVEN_AFTER_RENAMING_COLUMNS);
    let rows = warnings(&project, RULES_53_56_60);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["rule_number"], 53);
    assert!(rows[0]["cause"].as_str().unwrap().contains("departures"));
}

#[test]
fn a_table_header_requires_named_fields_even_for_empty_classifications() {
    let project = Fixture::from_project(CASE_REJECT_POSITIONAL_AND_INCOMPLETE_TABLE_DECLARATIONS);
    let sql = project.read(DEVICES_SQL);
    assert!(project.run("check", &["--rule", "53,60"]).status.success());
    // Keep the full SQL body unchanged while varying only the first line.
    let declaration = sql.lines().next().unwrap();
    let ddl = sql
        .strip_prefix(declaration)
        .unwrap()
        .strip_prefix(cli::LF)
        .unwrap();
    let table: Value =
        serde_json::from_str(declaration.strip_prefix(TABLE_HEADER_PREFIX).unwrap()).unwrap();
    let check_header = |header: &Value| {
        // Vary only the header, keeping the underlying declaration valid.
        project.revise(DEVICES_SQL, format!("-- boring:table {header}\n{ddl}"));
        let rows = warnings(&project, RULES_53_60);
        assert!(rows.iter().any(|row| row["rule_number"] == 53), "{rows:#?}");
    };
    // Removing even an empty classification must make the header incomplete.
    for field in [NAME, PURPOSE, FACTS, DERIVED, REFERENCES] {
        // Begin every removal with a complete header to isolate the missing key.
        let mut incomplete = table.clone();
        incomplete.as_object_mut().unwrap().remove(field);
        check_header(&incomplete);
    } // boring:reason[51] Each deletion needs a fresh private copy until the incomplete header is checked.
    // Serde can deserialize a struct from a positional sequence as well as an object.
    check_header(&serde_json::json!([
        "events",
        "Record device readings.",
        ["id"],
        [],
        []
    ]));
}

#[test]
fn adding_dropping_or_renaming_columns_invalidates_the_previous_description() {
    let project = Fixture::from_project(CASE_TABLE_DESCRIPTION_TRACKS_THE_EXACT_COLUMN_SET);
    let sql = project.read(STOCK_SQL);
    let output = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULES_53_60, cli::FORMAT_FLAG, cli::JSON],
    );
    assert!(output.status.success(), "{output:?}");
    // Exercise deletion, renaming and addition against an unchanged description.
    for changed in [
        sql.replace(OBSERVED_AT_TIMESTAMP_NOT_NULL, EMPTY),
        sql.replace(OBSERVED_AT_TIMESTAMP, RECEIVED_AT_TIMESTAMP),
        sql.replace(END_COLUMNS, UNITS_INT_NOT_NULL),
    ] {
        // Replace the whole statement to prevent earlier edits from affecting the result.
        project.revise(STOCK_SQL, changed);
        let rows = warnings(&project, RULES_53_60);
        assert!(rows.iter().any(|row| row["rule_number"] == 53), "{rows:#?}");
    }
}

#[test]
fn serial_types_are_required_but_do_not_declare_a_primary_key() {
    const EXPECTED_SITES: &[Site] = &[
        Site { rule: 54, line: 9 },
        Site { rule: 54, line: 10 },
        Site { rule: 54, line: 11 },
        Site { rule: 55, line: 1 },
    ];
    let project = Fixture::from_project(CASE_SERIAL_IMPLIES_NON_NULL_WITHOUT_A_PRIMARY_KEY);
    assert_sites(&project, RULES_54_55_60, EXPECTED_SITES);
}

#[test]
fn composite_keys_cover_exactly_the_declared_local_columns() {
    const EXPECTED_SITES: &[Site] = &[Site { rule: 54, line: 7 }, Site { rule: 56, line: 7 }];
    let project = Fixture::from_project(CASE_RECOGNIZE_MEMBERS_OF_A_COMPOSITE_FOREIGN_KEY);
    assert_sites(&project, RULES_53_54_55_56_60, EXPECTED_SITES);
}

#[test]
fn only_explicit_references_require_a_key_regardless_of_joins_and_names() {
    const EXPECTED_SITES: &[Site] = &[Site { rule: 56, line: 7 }];
    let project = Fixture::from_project(CASE_ONLY_DOCUMENTED_REFERENCE_COLUMNS_NEED_FOREIGN_KEYS);
    let sql = project.read(TABLES_SQL);
    let check = || {
        // Include parser coverage so a skipped statement cannot pass the reference check.
        project.run(
            cli::CHECK,
            &[cli::RULE_FLAG, RULES_56_60, cli::FORMAT_FLAG, cli::JSON],
        )
    };
    let no_declaration = check();
    assert!(no_declaration.status.success(), "{no_declaration:?}");
    let declared = sql.replace(PURCHASER_HEADER, PURCHASER_DERIVED_REFERENCES_PURCHASER);
    project.revise(TABLES_SQL, &declared);
    let rows = warnings(&project, RULES_56_60);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["rule_number"], 56);
    assert_eq!(rows[0]["path"], "tables.sql");
    assert_eq!(rows[0]["line"], 7);
    project.revise(LOOKUP_SQL, READ_TICKET);
    assert_sites(&project, RULES_56_60, EXPECTED_SITES);
    // Accept both column references and a named table constraint for the declared key.
    for constraint in [
        REFERENCES_BUYERS,
        REFERENCES_BUYERS_TICKET,
        CONSTRAINT_BUYER_FOREIGN_KEY_PURCHASER_REFERENCES_BUYERS_TICKET,
    ] {
        // Add one foreign key form at a time without changing the reference declaration.
        project.revise(
            TABLES_SQL,
            declared.replace(
                PURCHASER_BIGINT_NOT_NULL,
                &format!("purchaser bigint NOT NULL {constraint}"),
            ),
        );
        let output = check();
        assert!(output.status.success(), "{constraint}: {output:?}");
        assert_eq!(output.stdout, b"[]\n");
    }
}

#[test]
fn one_alter_statement_can_add_multiple_independent_candidates() {
    const EXPECTED_SITES: &[Site] = &[
        Site { rule: 54, line: 2 },
        Site { rule: 54, line: 3 },
        Site { rule: 54, line: 4 },
        Site { rule: 59, line: 3 },
    ];
    let project =
        Fixture::from_project(CASE_INSPECT_EVERY_ALTER_ACTION_INCLUDING_OPTIONAL_COLUMN_KEYWORD);
    assert_sites(&project, RULES_53_54_59_60, EXPECTED_SITES);
}

#[test]
fn duplicate_expressions_fold_identifiers_but_preserve_literal_case() {
    let project = Fixture::from_project(CASE_COMPARE_DERIVED_VALUES_ACROSS_QUERY_FILES);
    let rows = warnings(&project, RULES_57_60);
    assert!(rows.iter().all(|row| row["rule_number"] == 57), "{rows:#?}");
    assert!(rows.iter().all(|row| row["path"] != "different.sql"));
    const DUPLICATE_LINES: &[u64] = &[1, 2, 3];
    // Each spelling of the same expression needs its own location.
    for &line in DUPLICATE_LINES {
        // A duplicate on one line cannot substitute for a missing occurrence elsewhere.
        assert!(rows.iter().any(|row| row["line"] == line), "{rows:#?}");
    }
}

#[test]
fn parenthesized_join_groups_still_share_an_on_expression() {
    const EXPECTED_SITES: &[Site] = &[Site { rule: 57, line: 2 }];
    let project = Fixture::from_project(CASE_REPEAT_A_JOIN_INSIDE_A_PARENTHESIZED_RELATION);
    assert_sites(&project, RULES_57_60, EXPECTED_SITES);
}

#[test]
fn a_join_in_the_projection_precedes_the_outer_join() {
    let project = Fixture::from_project(CASE_ORDER_REPEATED_JOINS_BY_SOURCE);
    let rows = warnings(&project, RULES_57_60);
    const REPEATED_JOINS: &[u64] = &[3, 5];
    assert_eq!(rows.len(), REPEATED_JOINS.len(), "{rows:#?}");
    // Require projection and outer join diagnostics in source order.
    assert!(
        rows.iter()
            .map(|row| row[cli::LINE_KEY].as_u64().unwrap())
            .eq(REPEATED_JOINS.iter().copied()),
        "{rows:#?}"
    );
    // The later joins must cite the same first occurrence in the projection.
    for row in rows {
        // Verify the source and the reference target for each repeated join.
        assert_eq!(row["rule_number"], 57, "{row}");
        assert_eq!(row["path"], "orders.sql");
        assert!(
            row["cause"].as_str().unwrap().contains("orders.sql:1."),
            "{row}"
        );
    }
}

#[test]
fn nested_joins_only_count_inside_a_select_including_subqueries() {
    let project = Fixture::from_project(CASE_REPEATED_JOINS_ONLY_IN_SELECT);
    let rows = warnings(&project, RULES_57_60);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["rule_number"], 57);
    assert_eq!(rows[0]["line"], 3);
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains("accounts.sql:2.")
    );
}

#[test]
fn quoted_lowercase_and_folded_table_names_refer_to_the_same_relation() {
    const EXPECTED_SITES: &[Site] = &[Site { rule: 58, line: 2 }];
    let project = Fixture::from_project(CASE_SEPARATE_QUOTED_MIXED_CASE_FROM_ORDINARY_TABLES);
    assert_sites(&project, RULES_58_60, EXPECTED_SITES);
}

#[test]
fn locks_inside_ctes_and_reads_with_schema_qualified_targets_are_visible() {
    const EXPECTED_SITES: &[Site] = &[Site { rule: 58, line: 2 }, Site { rule: 58, line: 6 }];
    let project =
        Fixture::from_project(CASE_DETECT_CLAIMED_JOBS_AND_SCHEMA_LOCAL_READ_BEFORE_WRITE);
    assert_sites(&project, RULES_58_60, EXPECTED_SITES);
}

#[test]
fn with_preserves_the_write_target_and_only_selects_contribute_reads() {
    const EXPECTED_SITES: &[Site] = &[
        Site { rule: 58, line: 2 },
        Site { rule: 58, line: 7 },
        Site { rule: 58, line: 17 },
    ];
    let project = Fixture::from_project(CASE_DISTINGUISH_READS_FROM_WRITES_WITH_CTES);
    assert_sites(&project, RULES_58_60, EXPECTED_SITES);
}

#[test]
fn sql_examples_in_comments_and_dollar_quoted_strings_are_data() {
    const EXPECTED_SITES: &[Site] = &[Site { rule: 59, line: 12 }, Site { rule: 59, line: 14 }];
    let project = Fixture::from_project(CASE_IGNORE_NESTED_COMMENT_AND_DOLLAR_QUOTED_SQL_SNIPPETS);
    assert_sites(&project, RULES_53_54_55_58_59_60, EXPECTED_SITES);
}

#[test]
fn sql_is_discovered_by_default_but_never_parsed_as_rust() {
    let project = Fixture::from_project(CASE_DEFAULT_SQL_DISCOVERY_AND_LEGACY_LANGUAGE_ISOLATION);
    let output = project.run(cli::CHECK, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(rows.iter().any(|row| row["rule_number"] == 55), "{rows:#?}");
    // Legacy language checks must ignore SQL even when the default scan reports it.
    for command in [
        cli::CHECK_NESTING,
        cli::CHECK_LITERALS,
        cli::CHECK_INTENT_COMMENTS,
    ] {
        // An empty report proves the command skipped the SQL file without a parse error.
        let output = project.run(command, cli::JSON_OUTPUT);
        assert!(output.status.success(), "{command}: {output:?}");
        assert_eq!(output.stdout, b"[]\n");
    }
}

#[test]
fn adjacent_writes_follow_table_commands_but_not_cte_aliases() {
    const CASE: &str = "adjacent-writes-use-physical-query-sources";
    const EXPECTED: &[Site] = &[
        Site { rule: 58, line: 4 },
        Site { rule: 58, line: 6 },
        Site { rule: 58, line: 10 },
    ];
    let project = Fixture::from_project(CASE);
    assert_sites(&project, RULES_58_60, EXPECTED);
}

#[test]
fn a_gap_leaves_header_ownership_unknown_but_later_tables_still_need_declarations() {
    const CASE: &str = "partial-schema-keeps-later-table-checks";
    const EXPECTED: &[Site] = &[Site { rule: 53, line: 3 }, Site { rule: 60, line: 2 }];
    let project = Fixture::from_project(CASE);
    assert_sites(&project, RULES_53_60, EXPECTED);
}
