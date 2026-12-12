mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
fn cargo_config_requires_an_enabled_native_missing_docs_lint() {
    let fixture = Fixture::new("rust-doc-policy");
    std::fs::create_dir(fixture.0.join("src")).unwrap();
    fixture.write("src/lib.rs", "pub struct Public;");
    let package = "[package]\nname=\"example\"\nversion=\"0.1.0\"\n";
    for (config, expected) in [
        ("", 1),
        ("[lints.rust]\nmissing_docs = 'allow'\n", 1),
        ("[lints.rust]\nmissing-docs = 'warn'\n", 1),
        ("[lints.rust]\nmissing_docs = 'warn'\n", 0),
        (
            "[lints.rust]\nmissing_docs = { level = 'deny', priority = 1 }\n",
            0,
        ),
    ] {
        fixture.write("Cargo.toml", format!("{package}{config}"));
        let result = fixture.run("check-rust-docs", &["--format", "json"]);
        assert_eq!(result.status.code(), Some(expected), "{:?}", result.stderr);
        let data: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(data.len(), expected as usize);
        if expected == 1 {
            assert_eq!(data[0]["rule"], "RUST_MISSING_DOCS");
            assert_eq!(data[0]["severity"], "error");
        }
    }
}

#[test]
fn cargo_config_rejects_suppressed_or_ambiguous_missing_docs() {
    let fixture = Fixture::new("rust-doc-policy-suppressed-or-ambiguous");
    std::fs::create_dir(fixture.0.join("src")).unwrap();
    fixture.write("src/lib.rs", "pub struct Public;");
    for (lints, expected) in [
        ("missing_docs = 'warn'\nwarnings = 'allow'\n", 1),
        (
            "missing_docs = 'warn'\nwarnings = { level = 'allow', priority = -1 }\n",
            1,
        ),
        ("missing_docs = 'deny'\nwarnings = 'allow'\n", 0),
        ("missing_docs = 'deny'\nmissing-docs = 'allow'\n", 1),
    ] {
        fixture.write(
            "Cargo.toml",
            format!("[package]\nname = 'example'\nversion = '0.1.0'\n[lints.rust]\n{lints}"),
        );
        let result = fixture.run("check-rust-docs", &["--format", "json"]);
        assert_eq!(result.status.code(), Some(expected), "{lints}");
    }
}

#[test]
fn workspace_lints_require_explicit_inheritance() {
    let fixture = Fixture::new("rust-doc-workspace");
    fixture.write("Cargo.toml", "[workspace]\nmembers = ['a', 'b']\nresolver = '2'\n[workspace.lints.rust]\nmissing_docs = 'deny'\n");
    for (member, lints) in [("a", "[lints]\nworkspace = true\n"), ("b", "")] {
        std::fs::create_dir_all(fixture.0.join(member).join("src")).unwrap();
        fixture.write(&format!("{member}/src/lib.rs"), "pub struct Foo;");
        fixture.write(
            &format!("{member}/Cargo.toml"),
            format!("[package]\nname = '{member}'\nversion = '0.1.0'\n{lints}"),
        );
    }
    let workspace = fixture.run("check-rust-docs", &["--format", "json"]);
    assert_eq!(workspace.status.code(), Some(1));
    let data: Vec<Value> = serde_json::from_slice(&workspace.stdout).unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(
        std::path::Path::new(data[0]["path"].as_str().unwrap()),
        std::path::Path::new("b/Cargo.toml")
    );
    let package = fixture.run("check-rust-docs", &["a/Cargo.toml", "--format", "json"]);
    assert_eq!(package.status.code(), Some(0));
    assert_eq!(package.stdout, b"[]\n");
}
