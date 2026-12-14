mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn reviews_qualified_any_in_types_and_bounds() {
    let fixture = Fixture::new("review-qualified-rust-any-in-types-and-bounds");
    fixture.write(
        "boundary.rs",
        concat!(
            "fn accept(value: Box<dyn std::any::Any + Send>) {}\n",
            "fn bound<T: ::core::any::Any>() {}\n",
            "type Erased = Box<dyn core::any::Any>;\n",
        ),
    );
    let output = fixture.run("check-rust-types", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 3);
    for (index, finding) in findings.iter().enumerate() {
        assert_eq!(finding["rule"], "RUST_ANY_TYPE");
        assert_eq!(finding["severity"], "review");
        assert_eq!(finding["line"], index + 1);
    }
}

#[test]
fn ignores_imports_text_and_unrelated_user_types() {
    let fixture = Fixture::new("ignore-imports-strings-and-unrelated-rust-any");
    fixture.write(
        "ordinary.rs",
        concat!(
            "use std::any::Any as Erased;\n",
            "trait Any {}\n",
            "fn use_local<T: Any>() {}\n",
            "fn show() { let _ = \"std::any::Any\"; }\n",
            "type Local = crate::any::Any;\n",
        ),
    );
    let output = fixture.run("check-rust-types", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}
