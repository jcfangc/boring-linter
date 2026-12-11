use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::funcs_for_jsonc::parse_jsonc;
use crate::{Diagnostic, Severity};

fn equal_setting(found: &Value, expected: &Value) -> bool {
    // JSON has one number type: VS Code reads 2, 2.0 and 2e0 alike.
    // Boolean and string settings must still use their own types.
    match (found.as_f64(), expected.as_f64()) {
        (Some(found), Some(expected)) => found == expected,
        _ => found == expected,
    }
}

pub fn check_rust_analyzer<'a>(path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
    let settings = parse_jsonc(source)?;
    if !settings.is_object() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected a VS Code JSONC settings object",
        ));
    }
    let mut diagnostics = Vec::new();
    let mut check = |group: Option<&str>, key: &str, expected: Value| {
        let found = group
            .map_or(Some(&settings), |name| settings.get(name))
            .and_then(|object| object.get(key));
        if !found.is_some_and(|value| equal_setting(value, &expected)) {
            let label =
                group.map_or_else(|| format!("{key:?}"), |name| format!("{name:?} → {key:?}"));
            let actual = found.map_or_else(|| "missing".into(), Value::to_string);
            diagnostics.push(Diagnostic {
                rule: "RUST_ANALYZER",
                path,
                line: 1,
                severity: Severity::Review,
                cause: format!("Expected {label} = {expected}, found {actual}."),
                remedy: "Set the named VS Code setting to the expected value in this file.",
                exemption_reason: None,
            });
        }
    };
    for key in [
        "rust-analyzer.checkOnSave",
        "rust-analyzer.cargo.buildScripts.enable",
        "rust-analyzer.procMacro.enable",
        "rust-analyzer.cachePriming.enable",
        "rust-analyzer.cargo.autoreload",
        "rust-analyzer.diagnostics.enable",
        "rust-analyzer.lens.enable",
    ] {
        check(None, key, json!(false));
    }
    check(None, "rust-analyzer.numThreads", json!(2));
    check(None, "rust-analyzer.lru.capacity", json!(64));
    for key in [
        "editor.semanticHighlighting.enabled",
        "editor.quickSuggestions",
        "editor.suggestOnTriggerCharacters",
        "editor.parameterHints.enabled",
        "editor.formatOnSave",
        "editor.codeLens",
    ] {
        check(Some("[rust]"), key, json!(false));
    }
    check(Some("[rust]"), "editor.inlayHints.enabled", json!("on"));
    check(Some("[rust]"), "editor.occurrencesHighlight", json!("off"));
    check(Some("[rust]"), "editor.hover.enabled", json!("off"));
    for key in ["**/target/**", "**/.git/objects/**", "**/node_modules/**"] {
        check(Some("files.watcherExclude"), key, json!(true));
    }
    Ok(diagnostics)
}
