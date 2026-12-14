use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

pub struct Fixture(pub PathBuf);

pub fn cli() -> Command {
    let executable = std::env::var_os("BORING_LINTER_TEST_RUNNER")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_boring-linter").into());
    Command::new(executable)
}

impl Fixture {
    pub fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("boring-linter-{}-{name}", std::process::id()));
        fs::create_dir(&path).unwrap();
        assert!(
            Command::new("git")
                .current_dir(&path)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        Self(path)
    }

    pub fn write(&self, path: &str, content: impl AsRef<[u8]>) {
        fs::write(self.0.join(path), content).unwrap();
    }

    #[allow(dead_code)]
    pub fn run_nesting_check(&self, args: &[&str]) -> Output {
        self.run("check", &[["--rule", "6"].as_slice(), args].concat())
    }

    pub fn run(&self, command: &str, args: &[&str]) -> Output {
        cli()
            .current_dir(&self.0)
            .arg(command)
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
