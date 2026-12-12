mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

fn workspace(
    name: &str,
    core_dependencies: &str,
    backend_dependencies: &str,
    cli_dependencies: &str,
) -> Fixture {
    let fixture = Fixture::new(name);
    fixture.write(
        "Cargo.toml",
        "[workspace]\nmembers = ['common', 'backend', 'entry']\nresolver = '2'\n",
    );
    for (directory, dependencies) in [
        ("common", core_dependencies),
        ("backend", backend_dependencies),
        ("entry", cli_dependencies),
    ] {
        std::fs::create_dir(fixture.0.join(directory)).unwrap();
        fixture.write(
            &format!("{directory}/Cargo.toml"),
            format!("[package]\nname = '{directory}'\nversion = '0.1.0'\n[lib]\npath = 'lib.rs'\n{dependencies}"),
        );
        fixture.write(&format!("{directory}/lib.rs"), "");
    }
    fixture
}

#[test]
fn reports_renamed_reverse_normal_path_dependency() {
    let fixture = workspace(
        "report-aliased-backend-dependency-from-common-package",
        "[dependencies]\nlanguage = { package = 'backend', path = '../backend' }\n",
        "",
        "",
    );
    let result = fixture.run(
        "check-rust-workspace-roles",
        &[
            "--common",
            "common",
            "--backend",
            "backend",
            "--cli",
            "entry",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_WORKSPACE_ROLE_DEPENDENCY");
    assert_eq!(findings[0]["path"], "common/Cargo.toml");
}

#[test]
fn accepts_cli_dispatch_and_ignores_dev_only_reverse_dependency() {
    let fixture = workspace(
        "accept-cargo-dispatch-and-dev-only-backend-dependency",
        "[dev-dependencies]\nbackend = { path = '../backend' }\n",
        "[dependencies]\ncommon = { path = '../common' }\n",
        "[dependencies]\nbackend = { path = '../backend' }\n",
    );
    let result = fixture.run(
        "check-rust-workspace-roles",
        &[
            "--common",
            "common",
            "--backend",
            "backend",
            "--cli",
            "entry",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn rejects_role_named_for_a_missing_workspace_package() {
    let fixture = workspace("reject-missing-cargo-package-for-role", "", "", "");
    let result = fixture.run(
        "check-rust-workspace-roles",
        &[
            "--common",
            "common",
            "--backend",
            "unknown",
            "--cli",
            "entry",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(2), "{:?}", result);
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("No Cargo workspace member"));
}
