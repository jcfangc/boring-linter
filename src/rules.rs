use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ExemptionPolicy {
    RepositoryOnly,
    FileOnly,
    Unavailable,
    SourceScoped,
}

impl ExemptionPolicy {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::RepositoryOnly => "repository_only",
            Self::FileOnly => "file_only",
            Self::Unavailable => "unavailable",
            Self::SourceScoped => "source_scoped",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    tag = "kind",
    content = "path",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub(crate) enum ExemptionScope {
    Repository,
    Directory(PathBuf),
    File(PathBuf),
}

impl ExemptionScope {
    pub(crate) fn parts(&self) -> (&'static str, &Path) {
        match self {
            Self::Repository => ("repository", Path::new("")),
            Self::Directory(path) => ("directory", path),
            Self::File(path) => ("file", path),
        }
    }

    pub(crate) fn validate(&self, policy: ExemptionPolicy) -> bool {
        match policy {
            ExemptionPolicy::Unavailable => false,
            ExemptionPolicy::RepositoryOnly => matches!(self, Self::Repository),
            ExemptionPolicy::FileOnly => matches!(self, Self::File(path) if is_repo_path(path)),
            ExemptionPolicy::SourceScoped => {
                matches!(self, Self::Repository) || is_repo_path(self.parts().1)
            }
        }
    }

    pub(crate) fn rank(&self, path: &Path) -> Option<(u8, usize)> {
        match self {
            Self::Repository => Some((0, 0)),
            Self::Directory(directory) if path.starts_with(directory) && path != directory => {
                Some((1, directory.components().count()))
            }
            Self::File(file) if path == file => Some((2, 0)),
            _ => None,
        }
    }
}

pub(crate) fn is_repo_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path.to_str().is_some()
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        && path.as_os_str() == path.components().collect::<PathBuf>().as_os_str()
}

#[derive(Serialize)]
pub(crate) struct Rule {
    pub(crate) number: u16,
    #[serde(skip)]
    pub(crate) code: &'static str,
    pub(crate) title: &'static str,
    pub(crate) requirements: &'static str,
    pub(crate) policy: ExemptionPolicy,
    #[serde(skip)]
    pub(crate) source_check: Option<SourceCheck>,
    #[serde(skip)]
    digest: &'static str,
    #[serde(skip)]
    pub(crate) init: Option<fn(&boring_linter::git_worktree::Worktree) -> std::io::Result<bool>>,
}

impl Rule {
    pub(crate) fn fingerprint(&self, scope: &ExemptionScope) -> String {
        let (kind, path) = scope.parts();
        fingerprint([self.digest, kind, path.to_str().unwrap_or("")])
    }
}

fn fingerprint<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

pub(crate) fn by_number(number: u16) -> Option<&'static Rule> {
    RULES.iter().find(|rule| rule.number == number)
}

pub(crate) fn by_code(code: &str) -> Option<&'static Rule> {
    RULES.iter().find(|rule| rule.code == code)
}

// The catalog is also compiled by build.rs, which computes the static digest.
pub(crate) type Scan =
    for<'a> fn(&'a Path, &str) -> std::io::Result<Vec<boring_linter::Diagnostic<'a>>>;

#[derive(Clone, Copy)]
pub(crate) enum SourceLanguage {
    Rust,
    Python,
    Both,
    Owner,
}

#[derive(Clone, Copy)]
pub(crate) struct SourceCheck {
    pub(crate) group: &'static str,
    pub(crate) applicability: SourceLanguage,
    pub(crate) by_default: bool,
    pub(crate) rust: Option<Scan>,
    pub(crate) python: Option<Scan>,
}

include!(concat!(env!("OUT_DIR"), "/rule_digests.rs"));

macro_rules! source_check {
    (group: $group:literal, applicability: $language:ident, by_default: $default:literal,
     rust: $rust:expr, python: $python:expr $(,)?) => {
        Some(crate::rules::SourceCheck {
            group: $group,
            applicability: crate::rules::SourceLanguage::$language,
            by_default: $default,
            rust: $rust,
            python: $python,
        })
    };
}

macro_rules! rule {
    (@init) => { None };
    (@init $init:path) => { Some($init) };
    (number: $number:literal, code: $code:literal, title: $title:literal,
     requirements: $requirements:literal, policy: $policy:ident,
     sources: [$($source:literal,)*], source_check: $check:expr $(, init: $init:path)? $(,)?) => {
        crate::rules::Rule {
            number: $number,
            code: $code,
            title: $title,
            requirements: $requirements,
            policy: crate::rules::ExemptionPolicy::$policy,
            digest: crate::rules::definition_digest($number),
            source_check: $check,
            init: rule!(@init $($init)?),
        }
    };
}

mod catalog {
    use super::Rule;
    include!("rules/catalog.rs");
}
pub(crate) use catalog::RULES;

// Frozen conversion from published alias-based lock formats.
pub(crate) const LEGACY: &[(&str, &str, u16, &str)] = &[
    (
        "REVIEWER_REQUIREMENTS",
        "117c943521a5b69090b66031da14469497b2032377bb0b4a65f068f31dd544d5",
        1,
        "ac2123a752c68cf7f2f5bffe75a350f0dd3345c6adaab66072da1f832df8a602",
    ),
    (
        "COMMIT_REVIEW_REQUIREMENTS",
        "cc9d9d395c42e5a8a1cc10bb17a8e26720a751d915161edd2b3a5e5279396f03",
        3,
        "4aa095e65ecb6280b817896c27142582f46ba8e525db565023e823df1581040d",
    ),
    (
        "COMMIT_MESSAGE_REQUIREMENTS",
        "a949e2df4f46caceb39aa53d3ccb4778f68b8e72020d128e26274df1bcedc5bb",
        4,
        "26d3f6676a06af8549decdd05cbf7ce61710c6503739c09819558e2de7402252",
    ),
];
