mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
fn commit_body_checks_order_and_nonempty_sections() {
    let fixture = Fixture::new("commit-sections");
    let title = "Ship the Rust V0 checker";
    let body = "Abstraction: Unchanged\n## Algorithm\nBounded file reads.\nOrganization: Unchanged\nInvariant: 14 tests pass.";
    for (message, status, line) in [
        (format!("{title}\n\n{body}"), 0, 0),
        (
            format!("{title}\n\n{}", body.replace("Bounded file reads.", "")),
            1,
            4,
        ),
        (
            format!(
                "{title}\n\n{}",
                body.replace("## Algorithm", "## Invariant")
            ),
            1,
            4,
        ),
    ] {
        fixture.write("message.txt", message);
        let output = fixture.run("check-commit", &["message.txt", "--format", "json"]);
        assert_eq!(output.status.code(), Some(status));
        let data: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        if status == 0 {
            assert!(data.is_empty());
        } else {
            assert_eq!(data[0]["rule"], "COMMIT_BODY");
            assert_eq!(data[0]["line"], line);
        }
    }
}

#[test]
fn commit_trailers_and_markdown_examples_are_not_sections() {
    let fixture = Fixture::new("commit-metadata");
    let examples = "Explain checker grammar\n\nAbstraction: Unchanged\n## Algorithm\nThe input accepts this example:\n\n~~~text\nAbstraction: Unchanged\n~~~\n\nOrganization: Unchanged\n";
    for (last, expected) in [("Invariant:", 1), ("Invariant: 15 tests pass.", 0)] {
        let trailer = "\n\nSigned-off-by: Dev <dev@example.org>\n";
        fixture.write("message.txt", format!("{examples}{last}{trailer}"));
        let output = fixture.run("check-commit", &["message.txt", "--format", "json"]);
        assert_eq!(output.status.code(), Some(expected), "{last}");
        let data: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        if expected == 1 {
            assert_eq!(data[0]["cause"], "Invariant is empty.");
        } else {
            assert!(data.is_empty());
        }
    }
}

#[test]
fn commit_mixed_and_folded_trailers_do_not_supply_invariant_evidence() {
    let fixture = Fixture::new("commit-mixed-trailers");
    let body = "Title\n\nAbstraction: Unchanged\nAlgorithm: Unchanged\nOrganization: Unchanged\nInvariant:\n\n";
    for (tail, expected) in [
        ("Fixes: abc012\nSigned-off-by: Dev <dev@example.org>\n", 1),
        (
            "Reviewed-by: Dev <dev@example.org>\n (backport only)\nSigned-off-by: Dev <dev@example.org>\n",
            1,
        ),
        ("Evidence: all tests passed\n", 0),
    ] {
        fixture.write("message.txt", format!("{body}{tail}"));
        let output = fixture.run("check-commit", &["message.txt", "--format", "json"]);
        assert_eq!(output.status.code(), Some(expected), "{tail}");
    }
}

#[test]
fn dimension_prefix_in_commit_title_is_not_a_body_section() {
    let fixture = Fixture::new("accept-dimension-prefix-in-complete-commit-title");
    let body = "Abstraction: Unchanged\nAlgorithm: Read one bounded buffer at a time.\nOrganization: Unchanged\nInvariant: Unchanged";
    for title in [
        "Use bounded reads",
        "Abstraction: retain the public API",
        "Algorithm: use bounded reads",
        "Organization: keep the file layout",
        "Invariant: keep results valid",
    ] {
        fixture.write("message.txt", format!("{title}\n\n{body}\n"));
        let result = fixture.run("check-commit", &["message.txt", "--format", "json"]);
        assert_eq!(result.status.code(), Some(0), "{:?}", result);
        assert_eq!(result.stdout, b"[]\n");
    }
}

#[test]
fn dimensions_without_separate_title_still_report_incomplete_body() {
    let fixture = Fixture::new("reject-commit-with-body-dimensions-and-no-title");
    fixture.write(
        "message.txt",
        "Abstraction: Unchanged\nAlgorithm: Unchanged\nOrganization: Unchanged\nInvariant: Unchanged\n",
    );
    let result = fixture.run("check-commit", &["message.txt", "--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings[0]["rule"], "COMMIT_BODY");
}

#[test]
fn unchanged_commit_dimension_must_stand_alone() {
    let fixture = Fixture::new("commit-unchanged-is-a-standalone-marker");
    for (invariant, valid) in [
        ("Invariant: Unchanged", true),
        ("## Invariant\n\nUnchanged", true),
        ("Invariant: The CLI now prints the word Unchanged.", true),
        ("## Invariant\nThe output is:\n> Unchanged", true),
        (
            "## Invariant\nThe output is:\n~~~text\nUnchanged\n~~~",
            true,
        ),
        ("Invariant: Unchanged\nAdded a new CLI guarantee.", false),
        ("## Invariant\nAdded a new CLI guarantee.\nUnchanged", false),
        ("Invariant: Unchanged\n~~~text\nNew evidence\n~~~", false),
        ("Invariant: Unchanged\nUnchanged", false),
        ("## Invariant\n1. The output is:\n   Unchanged", true),
        ("## Invariant\nThe output is:\n\n    Unchanged", true),
    ] {
        fixture.write(
            "message.txt",
            format!("Title\n\nAbstraction: Unchanged\nAlgorithm: Unchanged\nOrganization: Unchanged\n{invariant}\n\nReviewed-by: Dev <dev@example.org>\n"),
        );
        let result = fixture.run("check-commit", &["message.txt", "--format", "json"]);
        assert_eq!(
            result.status.code(),
            Some(i32::from(!valid)),
            "{invariant}: {:?}",
            result.stderr
        );
        let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        if valid {
            assert!(findings.is_empty(), "{invariant}: {findings:?}");
        } else {
            assert_eq!(findings.len(), 1, "{invariant}: {findings:?}");
            assert_eq!(findings[0]["rule"], "COMMIT_BODY");
            assert!(findings[0]["cause"].as_str().unwrap().contains("Unchanged"));
        }
    }
}
