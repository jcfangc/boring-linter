pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_EXPLAIN_EACH_DECISION: &str = "explain-each-decision";
const CASE_MISSING_CONTROL_COMMENTS: &str = "missing-control-comments";
const COMMENTED_ALTERNATIVES: &str = "fn f(x: i32) {
    // Zero is a sentinel.
    if x == 0 { return; } else if x < 0 {
        // Negative signals cannot be retried.
        return;
    } else {
        // Positive values are pending.
        consume(x);
    }
}
";
const COMMENTED_LOOP: &str = "fn f() {
    // Only samples need processing.
    if ready {
        loop { break; }
    }
}
";
const CONTROLS_PY: &str = "controls.py";
const CONTROLS_RS: &str = "controls.rs";
const FAKE_CONTROL_COMMENTS: &str = "fn f() {\n    let s = r#\"\n    // fake\n    \"#; // trailing\n    if true {}\n    // TODO\n    loop { break; }\n}\n";
const LET_ELSE_AND_MATCH: &str = "fn f(x: Option<i32>) {
    let Some(n) = x else { return; };
    match n {
        n if n > 0 => accept(n),
        _ => return,
    }
}
";
const MATCH_WITH_GUARD: &str = "match item:
    case x if x > 0: accept(x)
    case _: pass
";
const EXPLAINED_COMPREHENSION: &str = "# Preserve the input order.
# Reject missing records.
result = [x for x in samples if x]
";
const PARTIAL_COMPREHENSION: &str = "# Preserve the input order.
result = [x for x in samples if x]
";
const RULE_81: &str = "81";
const FAKE_PYTHON_COMMENTS: &str =
    "s = '''\n# fake\n''' # trailing\nif s: pass\n# FIXME\nwhile s: break\n";

fn lines(project: &Fixture, path: &str, expected: &[u64]) {
    let result = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_81, cli::FORMAT_FLAG, cli::JSON, path],
    );
    assert_eq!(
        result.status.code(),
        Some(i32::from(!expected.is_empty())),
        "{result:?}"
    );
    let rows: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] == 81));
    cli::assert_lines(&rows, expected);
}

#[test]
fn nested_decisions_and_single_line_guards_have_individual_sites() {
    let project = Fixture::from_project(CASE_MISSING_CONTROL_COMMENTS);
    const MISSING_RS_COMMENTS: &[u64] = &[2, 3, 4, 5, 6, 8, 10, 14, 15];
    lines(&project, CONTROLS_RS, MISSING_RS_COMMENTS);
    const MISSING_PY_COMMENTS: &[u64] = &[2, 3, 4, 5, 6, 8, 9, 10, 11, 11];
    lines(&project, CONTROLS_PY, MISSING_PY_COMMENTS);
    let output = project.run(cli::CHECK, cli::JSON_OUTPUT);
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        rows.iter().filter(|row| row["rule_number"] == 81).count(),
        19
    );
}

#[test]
fn standalone_explanations_and_existing_loop_reasons_are_reusable() {
    let project = Fixture::from_project(CASE_EXPLAIN_EACH_DECISION);
    // Both parsers must preserve comment anchors across Windows line endings.
    for path in [CONTROLS_RS, CONTROLS_PY] {
        // Convert the fixture before parsing to expose off-by-one comment anchors.
        project.use_crlf(path);
        lines(&project, path, &[]);
    }
}

#[test]
fn strings_trailing_comments_and_placeholders_cannot_cover_decisions() {
    let project = Fixture::from_project(CASE_MISSING_CONTROL_COMMENTS);
    project.revise(CONTROLS_RS, FAKE_CONTROL_COMMENTS);
    project.revise(CONTROLS_PY, FAKE_PYTHON_COMMENTS);
    const MISSING_RS_COMMENTS: &[u64] = &[5, 7];
    lines(&project, CONTROLS_RS, MISSING_RS_COMMENTS);
    const MISSING_PY_COMMENTS: &[u64] = &[4, 6];
    lines(&project, CONTROLS_PY, MISSING_PY_COMMENTS);
}

#[test]
fn alternatives_and_compact_expressions_each_own_their_comment() {
    let project = Fixture::from_project(CASE_EXPLAIN_EACH_DECISION);
    project.revise(CONTROLS_RS, COMMENTED_ALTERNATIVES);
    project.revise(CONTROLS_PY, EXPLAINED_COMPREHENSION);
    lines(&project, CONTROLS_RS, &[]);
    lines(&project, CONTROLS_PY, &[]);
    project.revise(CONTROLS_PY, PARTIAL_COMPREHENSION);
    const MISSING_PY_COMMENTS: &[u64] = &[2];
    lines(&project, CONTROLS_PY, MISSING_PY_COMMENTS);
    project.revise(CONTROLS_RS, COMMENTED_LOOP);
    const MISSING_RS_COMMENTS: &[u64] = &[4];
    lines(&project, CONTROLS_RS, MISSING_RS_COMMENTS);
}

#[test]
fn refutable_bindings_and_pattern_guards_are_decisions() {
    let project = Fixture::from_project(CASE_MISSING_CONTROL_COMMENTS);
    project.revise(CONTROLS_RS, LET_ELSE_AND_MATCH);
    const MISSING_RS_COMMENTS: &[u64] = &[2, 3, 4, 4, 5];
    lines(&project, CONTROLS_RS, MISSING_RS_COMMENTS);
    project.revise(CONTROLS_PY, MATCH_WITH_GUARD);
    const MISSING_PY_COMMENTS: &[u64] = &[1, 2, 2, 3];
    lines(&project, CONTROLS_PY, MISSING_PY_COMMENTS);
}

#[test]
fn python_tool_metadata_does_not_explain_a_decision() {
    const CASE: &str = "directives-are-not-decisions";
    const MISSING: &[u64] = &[2, 4, 6, 11];
    let project = Fixture::from_project(CASE);
    lines(&project, CONTROLS_PY, MISSING);
}
