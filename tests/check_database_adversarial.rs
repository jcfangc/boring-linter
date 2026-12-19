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
fn table_documentation_belongs_to_one_statement_independent_of_column_names() {
    let project = Fixture::new("explain-the-table-fact-once-even-after-renaming-columns");
    project.write(
        "events.sql",
        r#"-- boring:table {"name":"signals","purpose":"Store device observations with the original request token.","facts":["status","is_live","request_id"],"derived":[],"references":[]}
-- boring:table {"name":"arrivals","purpose":"Store each arriving ticket.","facts":["ticket"],"derived":[],"references":[]}
CREATE TABLE signals (status text NOT NULL, is_live boolean NOT NULL, request_id uuid PRIMARY KEY);
CREATE TABLE arrivals (ticket uuid PRIMARY KEY);
CREATE TABLE departures (ticket uuid PRIMARY KEY);"#,
    );
    project.write(
        "events.boring.json",
        r#"{"tables":{"departures":{"purpose":"Archive departing tickets.","facts":["ticket"],"derived":[],"references":[]}},"materializations":{}}"#,
    );
    let rows = warnings(&project, "53,56,60");
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["rule_number"], 53);
    assert!(rows[0]["cause"].as_str().unwrap().contains("departures"));
}

#[test]
fn a_table_header_requires_named_fields_even_for_empty_classifications() {
    let project = Fixture::new("reject-positional-and-incomplete-table-declarations");
    let table = serde_json::json!({
        "name": "events",
        "purpose": "Record device readings.",
        "facts": ["id"],
        "derived": [],
        "references": []
    });
    let check_header = |header: &Value| {
        project.write(
            "devices.sql",
            format!("-- boring:table {header}\nCREATE TABLE events (id bigint PRIMARY KEY);"),
        );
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
    let project = Fixture::new("table-description-tracks-the-exact-column-set");
    let header = r#"-- boring:table {"name":"stock","purpose":"Record inventory observations.","facts":["item","observed_at"],"derived":[],"references":[]}"#;
    let schema = |columns: &str| {
        project.write(
            "stock.sql",
            format!("{header}\nCREATE TABLE stock ({columns});"),
        );
    };
    for changed in [
        "item int PRIMARY KEY",
        "item int PRIMARY KEY, received_at timestamp NOT NULL",
        "item int PRIMARY KEY, observed_at timestamp NOT NULL, units int NOT NULL",
    ] {
        schema(changed);
        let rows = warnings(&project, "53,60");
        assert!(rows.iter().any(|row| row["rule_number"] == 53), "{rows:#?}");
    }
    schema("observed_at timestamp NOT NULL, item int PRIMARY KEY");
    let output = project.run("check", &["--rule", "53,60", "--format", "json"]);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn composite_keys_cover_exactly_the_declared_local_columns() {
    let project = Fixture::new("recognize-members-of-a-composite-foreign-key");
    project.write(
        "ledger.sql",
        r#"-- boring:table {"name":"accounts","purpose":"Identify accounts within their tenant.","facts":["tenant","number"],"derived":[],"references":[]}
-- boring:table {"name":"invoices","purpose":"Bill the tenant account through a channel.","facts":["invoice_no","tenant_id","account_id","channel_id"],"derived":[],"references":["tenant_id","account_id","channel_id"]}
CREATE TABLE accounts (tenant bigint, number bigint, PRIMARY KEY (tenant, number));
CREATE TABLE invoices (
    tenant_id bigint,
    account_id bigint,
    channel_id bigint,
    invoice_no bigint,
    CONSTRAINT invoice_pk PRIMARY KEY (tenant_id, account_id, invoice_no),
    CONSTRAINT account_fk FOREIGN KEY (tenant_id, account_id)
        REFERENCES accounts (tenant, number)
);
"#,
    );
    assert_sites(&project, "53,54,55,56,60", &[(54, 7), (56, 7)]);
}

#[test]
fn only_explicit_references_require_a_key_regardless_of_joins_and_names() {
    let project = Fixture::new("only-documented-reference-columns-need-foreign-keys");
    project.write(
        "lookup.sql",
        r#"SELECT r.number FROM buyers AS "Buyer" JOIN receipts r ON "Buyer".ticket = r.purchaser;"#,
    );
    let schema = |references: &str, constraint: &str| {
        project.write(
            "tables.sql",
            format!(
                r#"-- boring:table {{"name":"buyers","purpose":"Assign a ticket to a buyer.","facts":["ticket"],"derived":[],"references":[]}}
-- boring:table {{"name":"receipts","purpose":"Record the receipt issued to a buyer.","facts":["number","trace_id","purchaser"],"derived":[],"references":[{references}]}}
CREATE TABLE buyers (ticket bigint PRIMARY KEY);
CREATE TABLE receipts (
    number bigint PRIMARY KEY,
    trace_id uuid NOT NULL,
    purchaser bigint NOT NULL {constraint}
);"#
            ),
        );
    };
    let check = || project.run("check", &["--rule", "56,60", "--format", "json"]);
    schema("", "");
    let no_declaration = check();
    assert!(no_declaration.status.success(), "{no_declaration:?}");
    schema(r#""purchaser""#, "");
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
        schema(r#""purchaser""#, constraint);
        let output = check();
        assert!(output.status.success(), "{constraint}: {output:?}");
        assert_eq!(output.stdout, b"[]\n");
    }
}

#[test]
fn one_alter_statement_can_add_multiple_independent_candidates() {
    let project = Fixture::new("inspect-every-alter-action-including-optional-column-keyword");
    project.write(
        "upgrade.sql",
        r#"ALTER TABLE IF EXISTS public."Orders"
    ADD COLUMN IF NOT EXISTS "state" text NOT NULL DEFAULT 'open',
    ADD COLUMN total bigint GENERATED ALWAYS AS (units * price) STORED,
    ADD is_paid boolean NOT NULL DEFAULT false;
"#,
    );
    assert_sites(
        &project,
        "53,54,59,60",
        &[(54, 2), (54, 3), (54, 4), (59, 3)],
    );
}

#[test]
fn duplicate_expressions_fold_identifiers_but_preserve_literal_case() {
    let project = Fixture::new("compare-derived-values-across-query-files");
    project.write(
        "detail.sql",
        "SELECT CASE WHEN paid_at IS NULL THEN 'Due' ELSE 'Paid' END FROM orders;
SELECT id FROM orders WHERE EXISTS (SELECT 1 FROM payments WHERE payments.order_id = orders.id);
SELECT a.id FROM accounts a JOIN orders o ON a.id = o.account_id;
",
    );
    project.write(
        "summary.sql",
        "select case when PAID_AT is null then 'Due' else 'Paid' end AS label from orders;
select count(*) from orders where exists (select 1 from PAYMENTS where PAYMENTS.order_id=orders.id);
select count(*) from accounts a join orders o on A.ID=O.account_id;
",
    );
    project.write(
        "different.sql",
        "SELECT CASE WHEN paid_at IS NULL THEN 'due' ELSE 'Paid' END FROM orders;",
    );
    let rows = warnings(&project, "57,60");
    assert!(rows.iter().all(|row| row["rule_number"] == 57), "{rows:#?}");
    assert!(rows.iter().all(|row| row["path"] != "different.sql"));
    for line in [1, 2, 3] {
        assert!(rows.iter().any(|row| row["line"] == line), "{rows:#?}");
    }
}

#[test]
fn parenthesized_join_groups_still_share_an_on_expression() {
    let project = Fixture::new("repeat-a-join-inside-a-parenthesized-relation");
    project.write(
        "shipping.sql",
        "SELECT o.id FROM (orders o JOIN shipments s ON o.id = s.order_id);
SELECT count(*) FROM (orders o JOIN shipments s ON o.id = s.order_id);",
    );
    assert_sites(&project, "57,60", &[(57, 2)]);
}

#[test]
fn quoted_lowercase_and_folded_table_names_refer_to_the_same_relation() {
    let project = Fixture::new("separate-quoted-mixed-case-from-ordinary-tables");
    project.write(
        "orders.sql",
        r#"SELECT id FROM "orders";
UPDATE orders SET total = 0 WHERE id = 1;
SELECT id FROM "Orders";
UPDATE orders SET total = 0 WHERE id = 2;"#,
    );
    assert_sites(&project, "58,60", &[(58, 2)]);
}

#[test]
fn locks_inside_ctes_and_reads_with_schema_qualified_targets_are_visible() {
    let project = Fixture::new("detect-claimed-jobs-and-schema-local-read-before-write");
    project.write(
        "jobs.sql",
        "WITH claim AS (
    SELECT id FROM jobs ORDER BY id LIMIT 1 FOR UPDATE SKIP LOCKED
) SELECT id FROM claim;
SELECT priority FROM public.jobs AS j WHERE j.id = 1;
-- Keep the queue owner's priority in sync.
UPDATE PUBLIC.jobs SET priority = 2 WHERE id = 1;
SELECT id FROM archive.jobs;
DELETE FROM public.jobs WHERE id = 3;
",
    );
    assert_sites(&project, "58,60", &[(58, 2), (58, 6)]);
}

#[test]
fn sql_examples_in_comments_and_dollar_quoted_strings_are_data() {
    let project = Fixture::new("ignore-nested-comment-and-dollar-quoted-sql-snippets");
    project.write(
        "docs.sql",
        r#"/* Example /* a nested comment */
CREATE MATERIALIZED VIEW historical AS SELECT 1 AS id;
*/
SELECT $sample$
BEGIN;
CREATE TABLE example (status text);
COMMIT;
$sample$ AS example;
-- boring:reason[59] Nightly reporting refreshes the account summary.
CREATE MATERIALIZED VIEW daily AS SELECT count(*) AS total FROM accounts;
  -- boring:reason[59] Nightly reporting refreshes the invoice summary.
CREATE MATERIALIZED VIEW billed AS SELECT count(*) AS total FROM invoices;
-- boring:reason[59]
CREATE MATERIALIZED VIEW shipped AS SELECT count(*) AS total FROM shipments;
"#,
    );
    assert_sites(&project, "53,54,55,58,59,60", &[(59, 12), (59, 14)]);
}

#[test]
fn sql_is_discovered_by_default_but_never_parsed_as_rust() {
    let project = Fixture::new("default-sql-discovery-and-legacy-language-isolation");
    project.write("events.sql", "CREATE TABLE events (message text NOT NULL);");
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
