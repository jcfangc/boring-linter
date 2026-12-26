use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

pub struct Fixture(TempDir);

pub fn cli() -> Command {
    let executable = std::env::var_os("BORING_LINTER_TEST_RUNNER")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_boring-linter").into());
    Command::new(executable)
}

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

    pub fn path(&self) -> &Path {
        self.0.path()
    }

    // Each integration test binary owns the matching directory under tests/projects.
    pub fn from_project(name: &str) -> Self {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/projects")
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

    pub fn write(&self, path: &str, content: impl AsRef<[u8]>) {
        fs::write(self.path().join(path), content).unwrap();
    }

    pub fn use_crlf(&self, path: &str) {
        let text = self.read(path).replace("\r\n", "\n");
        self.write(path, text.replace('\n', "\r\n"));
    }

    pub fn run_nesting_check(&self, args: &[&str]) -> Output {
        self.run("check", &[["--rule", "6"].as_slice(), args].concat())
    }

    pub fn stage(&self, paths: &[&str]) {
        let output = Command::new("git")
            .current_dir(self.path())
            .args(["add", "--"])
            .args(paths)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    pub fn check_json(&self, args: &[&str], status: i32) -> Vec<serde_json::Value> {
        let output = self.run("check", &[args, &["--format", "json"]].concat());
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        serde_json::from_slice(&output.stdout).unwrap()
    }

    pub fn sites(rows: &[serde_json::Value]) -> Vec<(u64, u64)> {
        rows.iter()
            .map(|row| {
                (
                    row["rule_number"].as_u64().unwrap(),
                    row["line"].as_u64().unwrap(),
                )
            })
            .collect()
    }

    pub fn run(&self, command: &str, args: &[&str]) -> Output {
        cli()
            .current_dir(self.path())
            .arg(command)
            .args(args)
            .output()
            .unwrap()
    }
}

// Never reuse a local exemption, Git index or build output from a manual run.
fn copy_project(source: &Path, destination: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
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
            continue;
        }
        let target = destination.join(name);
        let kind = entry.file_type()?;
        if kind.is_dir() {
            fs::create_dir(&target)?;
            copy_project(&entry.path(), &target)?;
        } else {
            assert!(
                kind.is_file(),
                "Expected a regular file at {:?}",
                entry.path()
            );
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
