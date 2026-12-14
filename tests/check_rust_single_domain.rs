mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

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

#[cfg(unix)]
#[test]
fn reviews_the_actual_entry_of_a_symlinked_member_directory() {
    let fixture = Fixture::new("cargo-domain-entry-member-directory-symlink");
    std::fs::create_dir_all(fixture.0.join("source/src")).unwrap();
    std::fs::create_dir(fixture.0.join("workspace")).unwrap();
    fixture.write(
        "workspace/Cargo.toml",
        "[workspace]\nmembers = ['member']\nresolver = '2'\n",
    );
    fixture.write(
        "source/Cargo.toml",
        "[package]\nname = 'member'\nversion = '0.1.0'\n",
    );
    fixture.write("source/src/lib.rs", "mod domain_ops {}\n");
    std::os::unix::fs::symlink("../source", fixture.0.join("workspace/member")).unwrap();

    let output = fixture.run(
        "check-rust-single-domain",
        &["workspace/member/Cargo.toml", "--format", "json"],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_DOMAIN_WRAPPER");
    assert_eq!(findings[0]["path"], "workspace/member/src/lib.rs");
}
