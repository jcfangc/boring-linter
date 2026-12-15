mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::{Fixture, cli};

fn diagnostics(output: &std::process::Output) -> Vec<Value> {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|_| panic!("{output:?}"))
}

#[test]
fn workspace_roles_use_cargo_package_names_and_configured_prefixes() {
    let fixture = Fixture::new("workspace-crate-role-prefixes");
    for member in ["algos/buy", "services/buy", "contracts/buy"] {
        std::fs::create_dir_all(fixture.0.join(member)).unwrap();
        fixture.write(&format!("{member}/lib.rs"), "");
    }
    fixture.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = ['algos/buy', 'services/buy', 'contracts/buy']\n",
    );
    for (member, name) in [
        ("algos/buy", "algo-buy"),
        ("services/buy", "buy-service"),
        ("contracts/buy", "contract-buy"),
    ] {
        fixture.write(
            &format!("{member}/Cargo.toml"),
            format!("[package]\nname = {name:?}\nversion = \"0.0.0\"\n[lib]\npath = \"lib.rs\"\n"),
        );
    }
    let output = fixture.run("check", &["--rule", "45", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let rows = diagnostics(&output);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], "services/buy/Cargo.toml");
    fixture.write("boring.json", r#"{"crate_prefixes":{"services":"buy-"}}"#);
    let output = fixture.run("check", &["--rule", "45", "--config", "boring.json"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
#[ignore = "requires rust-analyzer and rust-src"]
fn shared_constants_and_errors_count_actual_uses_in_distinct_modules() {
    let fixture = Fixture::new("semantic-shared-constants-and-errors");
    std::fs::create_dir_all(fixture.0.join("src")).unwrap();
    std::fs::create_dir_all(fixture.0.join("derive/src")).unwrap();
    fixture.write("Cargo.toml", "[package]\nname = \"shared-fixture\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[dependencies]\nerrors_derive = { package = \"thiserror\", path = \"derive\" }\n");
    fixture.write("derive/Cargo.toml", "[package]\nname = \"thiserror\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[lib]\nproc-macro = true\n");
    fixture.write("derive/src/lib.rs", "#[proc_macro_derive(Error)]\npub fn derive_error(_: proc_macro::TokenStream) -> proc_macro::TokenStream { proc_macro::TokenStream::new() }\n");
    fixture.write("src/lib.rs", r#"
mod consts;
mod errors;
mod misplaced {
    pub(crate) const SHARED: usize = 2;
    pub(crate) const ONE: usize = 1;
    #[derive(Debug)]
    pub(crate) struct ManualError;
    impl std::fmt::Display for ManualError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("manual error") }
    }
    impl ::std::error::Error for ManualError {}
}
mod left {
    use crate::misplaced::{ONE, SHARED};
    fn task() -> usize { SHARED + ONE + ONE + crate::consts::READY }
    fn errors(_: crate::misplaced::ManualError, _: crate::errors::DerivedError, _: crate::offsite::DetachedError) {}
}
mod right {
    use crate::misplaced::{ONE as Unused, SHARED as Renamed};
    fn task() -> usize { Renamed + crate::consts::READY }
    fn errors(_: crate::misplaced::ManualError, _: crate::errors::DerivedError, _: crate::offsite::DetachedError) {}
}
mod offsite;
"#);
    fixture.write("src/consts.rs", "pub(crate) const READY: usize = 3;\n");
    fixture.write("src/errors.rs", "use errors_derive::Error as DeriveError;\n#[derive(DeriveError)]\npub(crate) struct DerivedError;\n");
    fixture.write("src/offsite.rs", "use errors_derive::Error as DeriveError;\n#[derive(DeriveError)]\npub(crate) struct DetachedError;\n");
    let output = cli()
        .current_dir(&fixture.0)
        .env("CARGO_NET_OFFLINE", "true")
        .args(["check", "--rule", "46,47,48", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let rows = diagnostics(&output);
    let actual: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                row["line"].as_u64().unwrap(),
                row["rule_number"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(actual, [(5, 46), (8, 47), (8, 48), (3, 47)], "{rows:?}");
}
