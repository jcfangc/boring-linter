use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub mod general;
pub mod git_worktree;
pub mod python;
pub mod rust;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub files: Option<Vec<PathBuf>>,
    pub max_shell_percent: Option<u8>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Review,
    Exempt,
    Error,
}

impl Severity {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Review => "review",
            Self::Exempt => "exempt",
            Self::Error => "error",
        }
    }
}

#[derive(Serialize)]
pub struct Diagnostic<'a> {
    pub rule: &'static str,
    pub path: &'a Path,
    pub line: usize,
    pub severity: Severity,
    pub cause: String,
    pub remedy: &'static str,
    pub exemption_reason: Option<&'a str>,
}

mod rule_requirements {
    include!(concat!(env!("OUT_DIR"), "/rule_requirements.rs"));
}
