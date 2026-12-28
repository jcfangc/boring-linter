use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::Path;
mod scope;
pub(crate) use scope::{ExemptionPolicy, ExemptionScope, ScopeParts, is_repo_path};

// The catalog exposes policy and instructions while keeping runtime dispatch internal.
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
        let ScopeParts { kind, path } = scope.parts();
        fingerprint([self.digest, kind, path.to_str().unwrap_or_default()])
    }
}

// boring:reason[50] Consume the iterator once so streamed lock inputs need no temporary collection.
pub(crate) fn fingerprint<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    // Lengths count UTF-8 bytes and preserve empty fields in the lock format.
    let hash = parts.into_iter().fold(Sha256::new(), |hash, part| {
        // Prefix each input with its fixed-width length before feeding the payload.
        hash.chain_update((part.len() as u64).to_be_bytes())
            .chain_update(part.as_bytes())
    });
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

// Project-level ownership checks have different inputs from per-language scans.
#[derive(Clone, Copy)]
pub(crate) enum SourceLanguage {
    Rust,
    Python,
    Both,
    Owner,
}

// A rule may share a scan with other findings in the same group.
#[derive(Clone, Copy)]
pub(crate) struct SourceCheck {
    pub(crate) group: &'static str,
    pub(crate) applicability: SourceLanguage,
    pub(crate) by_default: bool,
    pub(crate) rust: Option<Scan>,
    pub(crate) python: Option<Scan>,
}

// The build script emits one sorted slice of named evidence per rule.
pub(crate) struct RuleInput {
    pub(crate) name: &'static str,
    pub(crate) value: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/", env!("BORING_RULE_DIGESTS")));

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
pub(crate) struct LegacyRule {
    pub(crate) alias: &'static str,
    pub(crate) old: &'static str,
    pub(crate) number: u16,
    pub(crate) migrated: &'static str,
}

pub(crate) const LEGACY: &[LegacyRule] = &[
    LegacyRule {
        alias: "REVIEWER_REQUIREMENTS",
        old: "117c943521a5b69090b66031da14469497b2032377bb0b4a65f068f31dd544d5",
        number: 1,
        migrated: "ac2123a752c68cf7f2f5bffe75a350f0dd3345c6adaab66072da1f832df8a602",
    },
    LegacyRule {
        alias: "COMMIT_REVIEW_REQUIREMENTS",
        old: "cc9d9d395c42e5a8a1cc10bb17a8e26720a751d915161edd2b3a5e5279396f03",
        number: 3,
        migrated: "4aa095e65ecb6280b817896c27142582f46ba8e525db565023e823df1581040d",
    },
    LegacyRule {
        alias: "COMMIT_MESSAGE_REQUIREMENTS",
        old: "a949e2df4f46caceb39aa53d3ccb4778f68b8e72020d128e26274df1bcedc5bb",
        number: 4,
        migrated: "26d3f6676a06af8549decdd05cbf7ce61710c6503739c09819558e2de7402252",
    },
];

#[cfg(test)]
mod tests_for_by_code;
#[cfg(test)]
mod tests_for_by_number;
#[cfg(test)]
mod tests_for_fingerprint;
#[cfg(test)]
mod tests_for_rule_fingerprint;
