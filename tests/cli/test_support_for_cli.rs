//! Own the scratch repository for one CLI scenario and remove it when the fixture drops.

pub mod replacement;
use replacement::{ReplaceIntent, replace_checked};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

const RULE_6: &str = "6";

// boring:reason[69] Owning TempDir keeps the isolated repository alive for CLI calls and removes its lock on drop.
pub struct Fixture(TempDir);

// Each Cargo integration test compiles its own subset of these helpers.
#[allow(dead_code)]
impl Fixture {
    pub fn empty(name: &str) -> Self {
        let directory = tempfile::Builder::new()
            .prefix(&format!("boring-linter-{name}-"))
            .tempdir()
            .unwrap();
        assert!(
            Command::new("git")
                .current_dir(directory.path())
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        Self(directory)
    }

    // boring:reason[68] Borrow the repository path without exposing the TempDir that owns cleanup.
    pub fn path(&self) -> &Path {
        self.0.path()
    }

    // Each integration test binary owns the matching directory under tests/projects.
    pub fn from_project(name: &str) -> Self {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(super::PROJECTS_DIR)
            .join(env!("CARGO_CRATE_NAME"))
            .join(name);
        let fixture = Self::empty(name);
        copy_project(&source, fixture.path())
            .unwrap_or_else(|error| panic!("Cannot copy {}: {error}", source.display()));
        fixture
    }

    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.path().join(path)).unwrap()
    }

    #[track_caller]
    // boring:reason[50] Accept owned or borrowed fixture contents without copying the buffer.
    pub fn create(&self, path: &str, content: impl AsRef<[u8]>) {
        self.create_new(path, content.as_ref())
            .unwrap_or_else(|error| panic!("cannot create {path}: {error}"));
    }

    #[track_caller]
    // boring:reason[50] Consume temporary fixture text without cloning it for the checked revision.
    pub fn revise(&self, path: &str, content: impl AsRef<[u8]>) {
        let expected = self
            .version(path)
            .unwrap_or_else(|error| panic!("cannot observe {path}: {error}"));
        let permit = self
            .permit(path)
            .unwrap_or_else(|error| panic!("cannot acquire permission for {path}: {error}"));
        replace_checked(
            ReplaceIntent::ReviseFixture,
            permit,
            expected,
            content.as_ref(),
        )
        .unwrap_or_else(|error| panic!("cannot revise {path}: {error}"));
    }

    pub fn use_crlf(&self, path: &str) {
        let text = self.read(path).replace(super::CRLF, super::LF);
        self.revise(path, text.replace(super::LF, super::CRLF));
    }

    pub fn run_nesting_check(&self, args: &[&str]) -> Output {
        self.run(
            super::CHECK,
            &[[super::RULE_FLAG, RULE_6].as_slice(), args].concat(),
        )
    }

    pub fn fingerprint(&self, number: u16, scope: &[&str]) -> String {
        let output = self.run(super::LIST_RULES, &[scope, super::JSON_OUTPUT].concat());
        assert!(output.status.success(), "{output:?}");
        let rules: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).unwrap();
        rules
            .iter()
            .find(|r| r[super::NUMBER_KEY] == number)
            .unwrap()[super::FINGERPRINT_KEY]
            .as_str()
            .unwrap()
            .into()
    }

    pub fn stage(&self, paths: &[&str]) {
        let output = Command::new(super::GIT)
            .current_dir(self.path())
            .args([super::GIT_ADD, super::END_OPTIONS])
            .args(paths)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    pub fn check_json(&self, args: &[&str], status: i32) -> Vec<serde_json::Value> {
        let output = self.run(super::CHECK, &[args, super::JSON_OUTPUT].concat());
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    }

    // Filter lazily so unrelated default checks cannot affect the comparison order.
    pub fn assert_default_findings(
        &self,
        args: &[&str],
        rule: u64,
        expected: &[serde_json::Value],
    ) {
        let rows = self.check_json(args, super::FINDINGS);
        let selected = rows
            .iter()
            .filter(|row| row[super::RULE_NUMBER_KEY] == rule);
        assert!(
            selected.eq(expected),
            "rule {rule} expected {expected:#?}, full check returned {rows:#?}"
        );
    }

    pub fn sites(rows: &[serde_json::Value]) -> Vec<super::Site> {
        // boring:reason[24] Keep one ordered occurrence per diagnostic for duplicate-sensitive assertions and failure output.
        rows.iter()
            .map(|row| {
                // Preserve the original line even when two rules report the same span.
                super::site(
                    row[super::RULE_NUMBER_KEY].as_u64().unwrap(),
                    row[super::LINE_KEY].as_u64().unwrap(),
                )
            })
            .collect()
    }

    pub fn run(&self, command: &str, args: &[&str]) -> Output {
        super::command()
            .current_dir(self.path())
            .arg(command)
            .args(args)
            .output()
            .unwrap()
    }
}

// Never reuse a local exemption, Git index or build output from a manual run.
fn copy_project(source: &Path, destination: &Path) -> std::io::Result<()> {
    fs::read_dir(source)?.try_for_each(|entry| {
        // Propagate read errors so a partial copy cannot silently pass.
        let entry = entry?;
        let name = entry.file_name();
        // Only copy authored inputs so previous tool runs cannot affect this case.
        if matches!(
            name.to_str(),
            Some(
                ".git"
                    | "boring.lock"
                    | "target"
                    | "Cargo.lock"
                    | "__pycache__"
                    | ".ruff_cache"
                    | ".pytest_cache"
            )
        ) {
            // Ignore generated state at every level of the project tree.
            return Ok(());
        }
        let target = destination.join(name);
        let kind = entry.file_type()?;
        // Recurse only through real directories to keep symlinks outside the fixture.
        if kind.is_dir() {
            // Preserve empty directories used for migration discovery.
            fs::create_dir(&target)?;
            copy_project(&entry.path(), &target)?;
        } else {
            // Reject links and special files before opening the source.
            assert!(
                kind.is_file(),
                "Expected a regular file at {:?}",
                entry.path()
            );
            let mut input = fs::File::open(entry.path())?;
            let mut output = fs::File::create_new(target)?;
            std::io::copy(&mut input, &mut output)?;
            output.set_permissions(input.metadata()?.permissions())?;
            // boring:reason[51] Both handles are bound to this one copy through the final permission update.
        }
        Ok(())
    })
}
