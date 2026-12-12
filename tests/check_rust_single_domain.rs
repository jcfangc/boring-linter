mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
fn reviews_only_direct_wrappers_in_cargo_entry_files() {
    let fixture = Fixture::new("review-direct-domain-wrapper-in-cargo-entry");
    std::fs::create_dir(fixture.0.join("src")).unwrap();
    fixture.write(
        "Cargo.toml",
        "[package]\nname = 'catalog'\nversion = '0.1.0'\nedition = '2024'\n",
    );
    fixture.write(
        "src/lib.rs",
        "mod type_catalog {}\nmod domain_catalog { mod domain_nested {} }\n",
    );
    fixture.write("src/main.rs", "fn main() {}\n");
    let result = fixture.run("check-rust-single-domain", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_DOMAIN_WRAPPER");
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[0]["path"], "src/lib.rs");
    assert_eq!(findings[0]["line"], 2);
}

#[test]
fn ignores_conventional_source_path_when_cargo_selects_another_entry() {
    let fixture = Fixture::new("ignore-conventional-lib-path-with-custom-cargo-entry");
    std::fs::create_dir(fixture.0.join("src")).unwrap();
    fixture.write(
        "Cargo.toml",
        "[package]\nname = 'catalog'\nversion = '0.1.0'\n[lib]\npath = 'custom.rs'\n",
    );
    fixture.write("src/lib.rs", "mod domain_unused {}\n");
    fixture.write("custom.rs", "mod type_catalog {}\n");
    let result = fixture.run("check-rust-single-domain", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}
