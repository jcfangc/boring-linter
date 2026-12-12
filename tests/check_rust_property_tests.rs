mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

const PACKAGE: &str =
    "[package]\nname = 'test-package'\nversion = '0.1.0'\n[lib]\npath = 'lib.rs'\n";

#[test]
fn accepts_renamed_proptest_inherited_from_workspace() {
    let fixture = Fixture::new("accept-renamed-proptest-inherited-from-workspace");
    std::fs::create_dir(fixture.0.join("member")).unwrap();
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = ['member']\nresolver = '2'\n[workspace.dependencies]\nproperties = { package = 'proptest', version = '1' }\n",
    );
    fixture.write(
        "member/Cargo.toml",
        format!("{PACKAGE}[dev-dependencies]\nproperties.workspace = true\n"),
    );
    fixture.write("member/lib.rs", "");
    let output = fixture.run(
        "check-rust-property-tests",
        &["member/Cargo.toml", "--format", "json"],
    );
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn rejects_build_only_proptest_and_unrelated_package_using_its_name() {
    let fixture = Fixture::new("reject-build-only-proptest-and-unrelated-alias");
    fixture.write(
        "Cargo.toml",
        format!("{PACKAGE}[build-dependencies]\nreal = {{ package = 'proptest', version = '1' }}\n[dev-dependencies]\nproptest = {{ package = 'other', version = '1' }}\n"),
    );
    fixture.write("lib.rs", "");
    let output = fixture.run("check-rust-property-tests", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_PROPTEST_DEPENDENCY");
    assert_eq!(findings[0]["path"], "Cargo.toml");
}

#[test]
fn requires_package_selection_for_a_virtual_workspace() {
    let fixture = Fixture::new("require-package-manifest-for-virtual-workspace");
    std::fs::create_dir(fixture.0.join("member")).unwrap();
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = ['member']\nresolver = '2'\n",
    );
    fixture.write("member/Cargo.toml", PACKAGE);
    fixture.write("member/lib.rs", "");
    let output = fixture.run("check-rust-property-tests", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(2), "{:?}", output);
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Select the Cargo.toml of a package"));
}

#[cfg(unix)]
#[test]
fn resolves_property_test_dependency_from_symlinked_member_manifest() {
    let fixture = Fixture::new("cargo-proptest-member-manifest-symlink");
    std::fs::create_dir(fixture.0.join("member")).unwrap();
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = ['member']\nresolver = '2'\n[workspace.dependencies]\nproptest = '1'\n",
    );
    fixture.write(
        "template.toml",
        format!("{PACKAGE}[dev-dependencies]\nproptest.workspace = true\n"),
    );
    fixture.write("member/lib.rs", "");
    std::os::unix::fs::symlink("../template.toml", fixture.0.join("member/Cargo.toml")).unwrap();

    for path in ["member/Cargo.toml", "missing/../member/Cargo.toml"] {
        let output = fixture.run("check-rust-property-tests", &[path, "--format", "json"]);
        assert!(output.status.success(), "{path}: {output:?}");
        assert_eq!(output.stdout, b"[]\n");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn refuses_a_cargo_manifest_fifo_without_opening_it() {
    let fixture = Fixture::new("reject-cargo-manifest-fifo");
    assert!(
        std::process::Command::new("mkfifo")
            .current_dir(&fixture.0)
            .arg("Cargo.toml")
            .status()
            .unwrap()
            .success()
    );
    let executable = std::env::var_os("BORING_LINTER_TEST_RUNNER")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_boring-linter").into());
    for command in ["check-rust-property-tests", "check-rust-single-domain"] {
        let result = std::process::Command::new("timeout")
            .current_dir(&fixture.0)
            .args(["3"])
            .arg(&executable)
            .args([command, "--format", "json"])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2), "{command}: {result:?}");
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("regular Cargo manifest file"));
    }
}
