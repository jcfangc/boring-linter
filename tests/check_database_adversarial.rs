mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

fn warnings(project: &Fixture, rules: &str) -> Vec<Value> {
    let output = project.run("check", &["--rule", rules, "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn assert_sites(project: &Fixture, rules: &str, expected: &[(u64, u64)]) {
    let rows = warnings(project, rules);
    let mut sites: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                row["rule_number"].as_u64().unwrap(),
                row["line"].as_u64().unwrap(),
            )
        })
        .collect();
    sites.sort_unstable();
    assert_eq!(sites, expected, "{rows:#?}");
}

#[test]
fn five_stock_operations_expose_distinct_local_and_shared_write_evidence() {
    let project = Fixture::from_project("compare-five-stock-writes");
    let rows = project.check_json(&["--rule", "58,60,82,83,84,85,88,89,90,91,92"], 1);
    // Compare evidence per operation so swapping the blind and guarded cases fails.
    for (file, expected) in [
        ("a_replace.sql", vec![58, 85, 88, 91, 92]),
        ("b_reserve.sql", vec![85, 91, 92]),
        ("c_compare.sql", vec![58, 85, 91, 92]),
        ("d_lock.sql", vec![58, 58, 58, 85, 91, 92]),
        ("e_append.sql", vec![]),
    ] {
        let mut actual: Vec<_> = rows
            .iter()
            .filter(|row| row["path"].as_str().unwrap().ends_with(file))
            .map(|row| row["rule_number"].as_u64().unwrap())
            .collect();
        actual.sort_unstable();
        assert_eq!(actual, expected, "{file}: {rows:#?}");
    }
}

#[test]
fn a_rewrite_reason_does_not_explain_the_writes_in_its_action_list() {
    let project = Fixture::from_project("keep-rewrite-actions-and-write-reasons-separate");
    assert_sites(&project, "60,83,85,87", &[(85, 3), (87, 7)]);
}

#[test]
fn missing_syntax_never_swallows_the_next_complete_statement() {
    let project = Fixture::from_project("continue-after-an-unclosed-expression");
    project.use_crlf("steps.sql");
    assert_sites(
        &project,
        "58,60,85,86",
        &[
            (58, 3),
            (60, 1),
            (60, 7),
            (60, 9),
            (85, 5),
            (85, 8),
            (86, 4),
        ],
    );
}

#[test]
fn a_skipped_plan_or_empty_copy_never_hides_later_siblings() {
    let project = Fixture::from_project("skip-only-the-unevaluated-subtree");
    assert_sites(
        &project,
        "60,82,83,84,85,86,87",
        &[
            (82, 11),
            (83, 10),
            (84, 10),
            (85, 9),
            (85, 10),
            (86, 8),
            (87, 17),
        ],
    );
}

#[test]
fn conflict_overwrite_filter_result_and_mutation_reviews_are_independent() {
    let project = Fixture::from_project("restrict-each-review-to-its-own-evidence");
    assert_sites(
        &project,
        "60,82,83,84,85",
        &[(82, 13), (83, 7), (84, 11), (85, 7)],
    );
}

#[test]
fn table_documentation_belongs_to_one_statement_independent_of_column_names() {
    let project = Fixture::from_project("explain-the-table-fact-once-even-after-renaming-columns");
    let rows = warnings(&project, "53,56,60");
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["rule_number"], 53);
    assert!(rows[0]["cause"].as_str().unwrap().contains("departures"));
}

#[test]
fn a_table_header_requires_named_fields_even_for_empty_classifications() {
    let project = Fixture::from_project("reject-positional-and-incomplete-table-declarations");
    let sql = project.read("devices.sql");
    assert!(project.run("check", &["--rule", "53,60"]).status.success());
    let (declaration, ddl) = sql.split_once('\n').unwrap();
    let table: Value =
        serde_json::from_str(declaration.strip_prefix("-- boring:table ").unwrap()).unwrap();
    let check_header = |header: &Value| {
        project.write("devices.sql", format!("-- boring:table {header}\n{ddl}"));
        let rows = warnings(&project, "53,60");
        assert!(rows.iter().any(|row| row["rule_number"] == 53), "{rows:#?}");
    };
    for field in ["name", "purpose", "facts", "derived", "references"] {
        let mut incomplete = table.clone();
        incomplete.as_object_mut().unwrap().remove(field);
        check_header(&incomplete);
    }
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
    let project = Fixture::from_project("table-description-tracks-the-exact-column-set");
    let sql = project.read("stock.sql");
    let output = project.run("check", &["--rule", "53,60", "--format", "json"]);
    assert!(output.status.success(), "{output:?}");
    for changed in [
        sql.replace("observed_at timestamp NOT NULL, ", ""),
        sql.replace("observed_at timestamp", "received_at timestamp"),
        sql.replace(");", ", units int NOT NULL);"),
    ] {
        project.write("stock.sql", changed);
        let rows = warnings(&project, "53,60");
        assert!(rows.iter().any(|row| row["rule_number"] == 53), "{rows:#?}");
    }
}

#[test]
fn serial_types_are_required_but_do_not_declare_a_primary_key() {
    let project = Fixture::from_project("serial-implies-non-null-without-a-primary-key");
    assert_sites(
        &project,
        "54,55,60",
        &[(54, 9), (54, 10), (54, 11), (55, 1)],
    );
}

#[test]
fn composite_keys_cover_exactly_the_declared_local_columns() {
    let project = Fixture::from_project("recognize-members-of-a-composite-foreign-key");
    assert_sites(&project, "53,54,55,56,60", &[(54, 7), (56, 7)]);
}

#[test]
fn only_explicit_references_require_a_key_regardless_of_joins_and_names() {
    let project = Fixture::from_project("only-documented-reference-columns-need-foreign-keys");
    let sql = project.read("tables.sql");
    let check = || project.run("check", &["--rule", "56,60", "--format", "json"]);
    let no_declaration = check();
    assert!(no_declaration.status.success(), "{no_declaration:?}");
    let declared = sql.replace(
        r#""purchaser"],"derived":[],"references":[]"#,
        r#""purchaser"],"derived":[],"references":["purchaser"]"#,
    );
    project.write("tables.sql", &declared);
    let rows = warnings(&project, "56,60");
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["rule_number"], 56);
    assert_eq!(rows[0]["path"], "tables.sql");
    assert_eq!(rows[0]["line"], 7);
    project.write("lookup.sql", "SELECT number FROM receipts;");
    assert_sites(&project, "56,60", &[(56, 7)]);
    for constraint in [
        "REFERENCES buyers",
        "REFERENCES buyers(ticket)",
        ", CONSTRAINT buyer FOREIGN KEY (purchaser) REFERENCES buyers(ticket)",
    ] {
        project.write(
            "tables.sql",
            declared.replace(
                "purchaser bigint NOT NULL",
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
    let project =
        Fixture::from_project("inspect-every-alter-action-including-optional-column-keyword");
    assert_sites(
        &project,
        "53,54,59,60",
        &[(54, 2), (54, 3), (54, 4), (59, 3)],
    );
}

#[test]
fn duplicate_expressions_fold_identifiers_but_preserve_literal_case() {
    let project = Fixture::from_project("compare-derived-values-across-query-files");
    let rows = warnings(&project, "57,60");
    assert!(rows.iter().all(|row| row["rule_number"] == 57), "{rows:#?}");
    assert!(rows.iter().all(|row| row["path"] != "different.sql"));
    for line in [1, 2, 3] {
        assert!(rows.iter().any(|row| row["line"] == line), "{rows:#?}");
    }
}

#[test]
fn parenthesized_join_groups_still_share_an_on_expression() {
    let project = Fixture::from_project("repeat-a-join-inside-a-parenthesized-relation");
    assert_sites(&project, "57,60", &[(57, 2)]);
}

#[test]
fn a_join_in_the_projection_precedes_the_outer_join() {
    let project = Fixture::from_project("order-repeated-joins-by-source");
    let rows = warnings(&project, "57,60");
    assert_eq!(rows.len(), 2, "{rows:#?}");
    for (row, line) in rows.iter().zip([3, 5]) {
        assert_eq!(row["rule_number"], 57, "{row}");
        assert_eq!(row["path"], "orders.sql");
        assert_eq!(row["line"], line, "{row}");
        assert!(
            row["cause"].as_str().unwrap().contains("orders.sql:1."),
            "{row}"
        );
    }
}

#[test]
fn nested_joins_only_count_inside_a_select_including_subqueries() {
    let project = Fixture::from_project("repeated-joins-only-in-select");
    let rows = warnings(&project, "57,60");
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
    let project = Fixture::from_project("separate-quoted-mixed-case-from-ordinary-tables");
    assert_sites(&project, "58,60", &[(58, 2)]);
}

#[test]
fn locks_inside_ctes_and_reads_with_schema_qualified_targets_are_visible() {
    let project = Fixture::from_project("detect-claimed-jobs-and-schema-local-read-before-write");
    assert_sites(&project, "58,60", &[(58, 2), (58, 6)]);
}

#[test]
fn with_preserves_the_write_target_and_only_selects_contribute_reads() {
    let project = Fixture::from_project("distinguish-reads-from-writes-with-ctes");
    assert_sites(&project, "58,60", &[(58, 2), (58, 7), (58, 17)]);
}

#[test]
fn sql_examples_in_comments_and_dollar_quoted_strings_are_data() {
    let project = Fixture::from_project("ignore-nested-comment-and-dollar-quoted-sql-snippets");
    assert_sites(&project, "53,54,55,58,59,60", &[(59, 12), (59, 14)]);
}

#[test]
fn sql_is_discovered_by_default_but_never_parsed_as_rust() {
    let project = Fixture::from_project("default-sql-discovery-and-legacy-language-isolation");
    let output = project.run("check", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(rows.iter().any(|row| row["rule_number"] == 55), "{rows:#?}");
    for command in ["check-nesting", "check-literals", "check-intent-comments"] {
        let output = project.run(command, &["--format", "json"]);
        assert!(output.status.success(), "{command}: {output:?}");
        assert_eq!(output.stdout, b"[]\n");
    }
}
