mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

fn lines(project: &Fixture, path: &str, expected: &[u64]) {
    let result = project.run("check", &["--rule", "81", "--format", "json", path]);
    assert_eq!(
        result.status.code(),
        Some(i32::from(!expected.is_empty())),
        "{result:?}"
    );
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] == 81));
    let actual: Vec<_> = rows
        .iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect();
    assert_eq!(actual, expected, "{rows:?}");
}

#[test]
fn nested_decisions_and_single_line_guards_have_individual_sites() {
    let project = Fixture::from_project("missing-control-comments");
    lines(&project, "controls.rs", &[2, 3, 4, 5, 6, 8, 10, 14, 15]);
    lines(&project, "controls.py", &[2, 3, 4, 5, 6, 8, 9, 10, 11, 11]);
    let output = project.run("check", &["--format", "json"]);
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        rows.iter().filter(|row| row["rule_number"] == 81).count(),
        19
    );
}

#[test]
fn standalone_explanations_and_existing_loop_reasons_are_reusable() {
    let project = Fixture::from_project("explain-each-decision");
    // Both parsers must preserve comment anchors across Windows line endings.
    for path in ["controls.rs", "controls.py"] {
        project.use_crlf(path);
        lines(&project, path, &[]);
    }
}

#[test]
fn strings_trailing_comments_and_placeholders_cannot_cover_decisions() {
    let project = Fixture::from_project("missing-control-comments");
    project.write("controls.rs", "fn f() {\n    let s = r#\"\n    // fake\n    \"#; // trailing\n    if true {}\n    // TODO\n    loop { break; }\n}\n");
    project.write(
        "controls.py",
        "s = '''\n# fake\n''' # trailing\nif s: pass\n# FIXME\nwhile s: break\n",
    );
    lines(&project, "controls.rs", &[5, 7]);
    lines(&project, "controls.py", &[4, 6]);
}

#[test]
fn alternatives_and_compact_expressions_each_own_their_comment() {
    let project = Fixture::from_project("explain-each-decision");
    project.write(
        "controls.rs",
        "fn f(x: i32) {
    // Zero is a sentinel.
    if x == 0 { return; } else if x < 0 {
        // Negative signals cannot be retried.
        return;
    } else {
        // Positive values are pending.
        consume(x);
    }
}
",
    );
    project.write(
        "controls.py",
        "# Preserve the input order.
# Reject missing records.
result = [x for x in samples if x]
",
    );
    lines(&project, "controls.rs", &[]);
    lines(&project, "controls.py", &[]);
    project.write(
        "controls.py",
        "# Preserve the input order.
result = [x for x in samples if x]
",
    );
    lines(&project, "controls.py", &[2]);
    project.write(
        "controls.rs",
        "fn f() {
    // Only samples need processing.
    if ready {
        loop { break; }
    }
}
",
    );
    lines(&project, "controls.rs", &[4]);
}

#[test]
fn refutable_bindings_and_pattern_guards_are_decisions() {
    let project = Fixture::from_project("missing-control-comments");
    project.write(
        "controls.rs",
        "fn f(x: Option<i32>) {
    let Some(n) = x else { return; };
    match n {
        n if n > 0 => accept(n),
        _ => return,
    }
}
",
    );
    lines(&project, "controls.rs", &[2, 3, 4, 4, 5]);
    project.write(
        "controls.py",
        "match item:
    case x if x > 0: accept(x)
    case _: pass
",
    );
    lines(&project, "controls.py", &[1, 2, 2, 3]);
}
