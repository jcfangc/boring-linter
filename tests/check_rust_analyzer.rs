mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
fn upstream_rust_analyzer_jsonc_and_policy_drift() {
    let fixture = Fixture::new("analyzer-jsonc");
    let settings = r#"{
    // 禁止后台编译
    "rust-analyzer.checkOnSave": false,
    "rust-analyzer.cargo.buildScripts.enable": false,
    "rust-analyzer.procMacro.enable": false,

    // 禁止启动时主动预热缓存
    "rust-analyzer.cachePriming.enable": false,

    // 限制资源占用
    "rust-analyzer.numThreads": 2,
    "rust-analyzer.lru.capacity": 64,

    // 禁止自动重新加载 Cargo 项目
    "rust-analyzer.cargo.autoreload": false,

    // 禁止后台辅助分析
    "rust-analyzer.diagnostics.enable": false,
    "rust-analyzer.lens.enable": false,

    "[rust]": {
        "editor.inlayHints.enabled": "on",
        "editor.semanticHighlighting.enabled": false,
        "editor.quickSuggestions": false,
        "editor.suggestOnTriggerCharacters": false,
        "editor.parameterHints.enabled": false,
        "editor.occurrencesHighlight": "off",
        "editor.hover.enabled": "off",
        "editor.formatOnSave": false,
        "editor.codeLens": false
    },

    // 排除编译产物的文件监听
    "files.watcherExclude": {
        "**/target/**": true,
        "**/.git/objects/**": true,
        "**/node_modules/**": true
    }
}"#;
    let settings = settings.trim_end_matches('}').to_owned()
        + ",\n \"unrelated\": [\"https://example.test//path\", \"/* literal */\",],\n}";
    for (document, expected) in [
        (settings.clone(), 0),
        (
            settings
                .replace(
                    "\"rust-analyzer.numThreads\": 2",
                    "\"rust-analyzer.numThreads\": 2.0",
                )
                .replace(
                    "\"rust-analyzer.lru.capacity\": 64",
                    "\"rust-analyzer.lru.capacity\": 6.4e1",
                ),
            0,
        ),
        (
            settings.replace(
                "\"rust-analyzer.numThreads\": 2",
                "\"rust-analyzer.numThreads\": \"2\"",
            ),
            1,
        ),
        (
            settings.replace(
                "\"rust-analyzer.numThreads\": 2",
                "\"rust-analyzer.numThreads\": 2.5",
            ),
            1,
        ),
        (
            settings.replace(
                "\"rust-analyzer.numThreads\": 2",
                "\"rust-analyzer.numThreads\": 10, \"rust-analyzer.numThreads\": 2",
            ),
            2,
        ),
    ] {
        fixture.write("settings.json", document);
        let result = fixture.run(
            "check-rust-analyzer",
            &["settings.json", "--format", "json"],
        );
        assert_eq!(
            result.status.code(),
            Some(expected),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        if expected == 2 {
            assert!(result.stdout.is_empty());
        } else {
            let data: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
            assert_eq!(data.len(), expected as usize);
            if expected == 1 {
                assert_eq!(data[0]["rule"], "RUST_ANALYZER");
                assert!(data[0]["cause"].as_str().unwrap().contains("numThreads"));
            }
        }
    }
}

#[test]
fn malformed_jsonc_does_not_return_partial_policy_findings() {
    let fixture = Fixture::new("analyzer-invalid");
    for input in [
        r#"{"[rust]":{"editor.hover.enabled":"off", "editor.hover.enabled":false}}"#,
        r#"{"value":[,]}"#,
        r#"{"value":[1,,]}"#,
        "{ /* unterminated",
        "[]",
    ] {
        fixture.write("settings.json", input);
        let result = fixture.run(
            "check-rust-analyzer",
            &["settings.json", "--format", "json"],
        );
        assert_eq!(result.status.code(), Some(2), "{input}");
        assert!(result.stdout.is_empty());
        assert!(!result.stderr.is_empty());
    }
}

#[test]
fn dynamic_setting_values_cannot_split_one_human_record() {
    let fixture = Fixture::new("analyzer-human-line");
    fixture.write(
        "settings.json",
        r#"{"rust-analyzer.numThreads":"prefix\u2028suffix"}"#,
    );
    let human = fixture.run("check-rust-analyzer", &["settings.json"]);
    assert_eq!(human.status.code(), Some(1));
    let human = String::from_utf8(human.stdout).unwrap();
    assert!(!human.contains('\u{2028}'));
    assert!(human.contains(r"prefix\u{2028}suffix"));
    let json = fixture.run(
        "check-rust-analyzer",
        &["settings.json", "--format", "json"],
    );
    let diagnostics: Vec<Value> = serde_json::from_slice(&json.stdout).unwrap();
    assert!(diagnostics.iter().any(|item| {
        item["cause"]
            .as_str()
            .unwrap()
            .contains("prefix\u{2028}suffix")
    }));
}
