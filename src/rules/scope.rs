//! Match lock scopes against normalized repository paths and order overlapping approvals.
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

const REPOSITORY_ONLY: &str = "repository_only";
const FILE_ONLY: &str = "file_only";
const UNAVAILABLE: &str = "unavailable";
const SOURCE_SCOPED: &str = "source_scoped";
const DIRECTORY: &str = "directory";
const FILE: &str = "file";
const REPOSITORY: &str = "repository";
const NUL: char = char::MIN;
const NO_PATH: &str = "";

// Each catalog entry declares which forms of confirmation it accepts.
#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ExemptionPolicy {
    RepositoryOnly,
    FileOnly,
    Unavailable,
    SourceScoped,
}

impl ExemptionPolicy {
    pub(crate) fn label(&self) -> &'static str {
        // Preserve the public snake_case spelling used in the serialized catalog.
        match self {
            // This decision applies to the complete project.
            Self::RepositoryOnly => REPOSITORY_ONLY,
            // The finding must identify a single owner.
            Self::FileOnly => FILE_ONLY,
            // Missing evidence cannot always be waived.
            Self::Unavailable => UNAVAILABLE,
            // The caller can choose the narrowest applicable source boundary.
            Self::SourceScoped => SOURCE_SCOPED,
        }
    }
}

// The tagged representation rejects stray fields when loading a lock.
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

// Borrow paths so rendering and fingerprinting share the same representation.
pub(crate) struct ScopeParts<'a> {
    pub(crate) kind: &'static str,
    pub(crate) path: &'a Path,
}

// Derived ordering selects the most specific applicable explanation.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Specificity {
    Repository,
    Directory(usize),
    File,
}

impl ExemptionScope {
    pub(crate) fn parts(&self) -> ScopeParts<'_> {
        // The fingerprint encodes kind and path separately to distinguish equal names.
        match self {
            // The repository has no path component in the lock format.
            Self::Repository => ScopeParts {
                kind: REPOSITORY,
                path: Path::new(NO_PATH),
            },
            // Keep the literal directory spelling used at confirmation time.
            Self::Directory(path) => ScopeParts {
                kind: DIRECTORY,
                path,
            },
            // The same spelling may identify a file in another revision.
            Self::File(path) => ScopeParts { kind: FILE, path },
        }
    }

    // boring:reason[50] ExemptionPolicy is a Copy enum carried by the static catalog.
    pub(crate) fn validate(&self, policy: ExemptionPolicy) -> bool {
        // Apply current policy even when reading a previously valid lock.
        match policy {
            // No scope can authorize a mandatory finding.
            ExemptionPolicy::Unavailable => false,
            // A partial approval cannot discharge a project decision.
            ExemptionPolicy::RepositoryOnly => matches!(self, Self::Repository),
            // File approvals must be tied to an unambiguous relative name.
            ExemptionPolicy::FileOnly => matches!(self, Self::File(path) if is_repo_path(path)),
            // The repository is the only scope with no path.
            ExemptionPolicy::SourceScoped => {
                // File and directory approvals must both survive path normalization.
                matches!(self, Self::Repository) || is_repo_path(self.parts().path)
            }
        }
    }

    pub(crate) fn rank(&self, path: &Path) -> Option<Specificity> {
        // Exclude nonmatches before comparing specificity.
        match self {
            // A repository decision is the fallback for every path.
            Self::Repository => Some(Specificity::Repository),
            // Only strict descendants inherit the directory decision.
            Self::Directory(directory) => (path.starts_with(directory) && path != directory)
                .then(|| Specificity::Directory(directory.components().count())),
            // A file decision never covers children or siblings.
            Self::File(file) => (path == file).then_some(Specificity::File),
        }
    }
}

pub(crate) fn is_repo_path(path: &Path) -> bool {
    // Compare the original spelling with the normalized components without allocating a path.
    path.to_str().is_some_and(|text| {
        // Git cannot address NUL bytes, and JSON permits them in strings.
        !text.contains(NUL)
            && text
                .split(std::path::MAIN_SEPARATOR)
                .map(std::ffi::OsStr::new)
                .eq(path.components().map(|part| part.as_os_str()))
            && path
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
    })
}

#[cfg(test)]
mod tests_for_is_repo_path;
#[cfg(test)]
mod tests_for_label;
#[cfg(test)]
mod tests_for_parts;
#[cfg(test)]
mod tests_for_rank;
#[cfg(test)]
mod tests_for_validate;
