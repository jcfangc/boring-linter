//! Each directory is a self-contained static attack and its exact diagnostic oracle.
pub mod cli;
use serde_json::Value;
use std::path::Path;
const CONTROL: &str = "-controls";
const EXPECT: &str = "expected.txt";
const RULES: &str = "98,99,100,101,102,104,105";
const KEY_PATH: &str = "path";
const KEY_LINE: &str = "line";
const KEY_RULE: &str = "rule_number";
const KEY_LEVEL: &str = "severity";

#[test]
fn all_attack_projects_match_their_oracle() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(cli::PROJECTS_DIR)
        .join(env!("CARGO_CRATE_NAME"));
    let mut seen = false;
    // No registration list can accidentally omit a new attack.
    for entry in root.read_dir().unwrap() {
        // Reject links before copying a fixture.
        let entry = entry.unwrap();
        assert!(entry.file_type().unwrap().is_dir());
        let name = entry.file_name();
        verify(name.to_str().unwrap());
        seen = true;
    }
    assert!(seen);
    // boring:reason[51] Track successful checks through the last directory to reject an empty corpus.
}

fn verify(name: &str) {
    let project = cli::Fixture::from_project(name);
    let expected = project.read(EXPECT);
    assert_eq!(expected.is_empty(), name.ends_with(CONTROL), "{name}");
    let output = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULES, cli::FORMAT_FLAG, cli::JSON],
    );
    let rows: Vec<Value> =
        serde_json::from_slice(&output.stdout).unwrap_or_else(|_| panic!("{name}: {output:?}"));
    // boring:reason[24] Sort the bounded case output so concurrent rule order cannot affect equality.
    let mut actual: Vec<_> = rows
        .iter()
        .map(|row| {
            // Retain duplicate diagnostics at the same location.
            format!(
                "{} {} {} {}",
                row[KEY_PATH].as_str().unwrap(),
                row[KEY_LINE],
                row[KEY_RULE],
                row[KEY_LEVEL].as_str().unwrap()
            )
        })
        .collect();
    actual.sort();
    // boring:reason[24] Sort the per-project oracle independently from scanner output.
    let mut wanted: Vec<_> = expected.lines().collect();
    wanted.sort();
    assert_eq!(actual, wanted, "{name}");
    // Only a negative control expects the clean exit status.
    let code = if wanted.is_empty() {
        // The scanner must accept these safe inputs.
        cli::SUCCESS
    // Any expected finding must also block the gate.
    } else {
        // Do not confuse a crash with a policy failure.
        cli::FINDINGS
    };
    assert_eq!(output.status.code(), Some(code), "{name}");
    // boring:reason[51] Compare sorted multisets so duplicates remain observable across concurrent checks.
}
