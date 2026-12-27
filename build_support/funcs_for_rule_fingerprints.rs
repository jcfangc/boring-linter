// Construct the immutable rule digest from explicit source dependencies.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SourceSpec {
    pub(crate) group: &'static str,
    pub(crate) applicability: &'static str,
    pub(crate) by_default: bool,
    pub(crate) rust: &'static str,
    pub(crate) python: &'static str,
}

#[derive(Clone, Copy)]
pub(crate) struct Rule {
    pub(crate) number: u16,
    pub(crate) code: &'static str,
    pub(crate) title: &'static str,
    pub(crate) requirements: &'static str,
    pub(crate) policy: &'static str,
    pub(crate) sources: &'static [&'static str],
    pub(crate) source_check: Option<SourceSpec>,
    pub(crate) init: &'static str,
}

// The catalog itself contains registrations. Hash the shared interpretation of
// a rule, its scopes and source selection, and each rule's own declaration.
const SHARED_SOURCE: &[&str] = &[
    "build.rs",
    "build_support/funcs_for_rule_fingerprints.rs",
    "build_support/rule_catalog.rs",
    "src/rules.rs",
    "src/funcs_for_review_workflow_cli.rs",
    "src/git_worktree.rs",
    "src/git_worktree/staged.rs",
    "src/lib.rs",
    "src/main.rs",
];

fn part(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_be_bytes());
    hash.update(bytes);
}

#[cfg(test)]
pub(crate) fn scoped_digest(digest: &str, kind: &str, path: &str) -> String {
    let mut hash = Sha256::new();
    for value in [digest, kind, path] {
        part(&mut hash, value.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

// Cargo features can be unified between dependencies. Use the complete
// dependency resolution of this crate as a conservative shared input. Exclude
// the linter's own version, so a version-only release does not revoke reasons.
fn dependency_digest(manifest: &[u8], lock: &[u8]) -> io::Result<[u8; 32]> {
    let parse = |bytes: &[u8]| -> io::Result<toml::Value> {
        let text = std::str::from_utf8(bytes).map_err(io::Error::other)?;
        toml::from_str(text).map_err(io::Error::other)
    };
    let mut manifest = parse(manifest)?;
    let mut lock = parse(lock)?;
    let package = manifest
        .get_mut("package")
        .and_then(toml::Value::as_table_mut)
        .ok_or_else(|| io::Error::other("Cargo.toml has no package table"))?;
    let name = package
        .get("name")
        .and_then(toml::Value::as_str)
        .ok_or_else(|| io::Error::other("Cargo.toml has no package name"))?
        .to_owned();
    package.remove("version");
    let packages = lock
        .get_mut("package")
        .and_then(toml::Value::as_array_mut)
        .ok_or_else(|| io::Error::other("Cargo.lock has no packages"))?;
    let local = packages
        .iter_mut()
        .find(|package| {
            package.get("name").and_then(toml::Value::as_str) == Some(name.as_str())
                && package.get("source").is_none()
        })
        .ok_or_else(|| io::Error::other("Cargo.lock has no local linter package"))?;
    local.as_table_mut().unwrap().remove("version");
    let mut hash = Sha256::new();
    // Canonical maps retain declared features, dependency sources, versions,
    // resolved dependencies and checksums without TOML formatting or comments.
    for document in [manifest, lock] {
        part(
            &mut hash,
            &serde_json::to_vec(&document).map_err(io::Error::other)?,
        );
    }
    Ok(hash.finalize().into())
}

fn check_catalog(rules: &[Rule]) -> io::Result<()> {
    let mut numbers = BTreeSet::new();
    let mut codes = BTreeSet::new();
    if let Some(rule) = rules
        .iter()
        .find(|rule| rule.number == 0 || !numbers.insert(rule.number) || !codes.insert(rule.code))
    {
        return Err(io::Error::other(format!(
            "Duplicate or invalid rule number/code: {}",
            rule.number
        )));
    }
    let mut groups = BTreeMap::new();
    let mut checks = rules.iter().filter_map(|rule| rule.source_check);
    if let Some(check) = checks.find(|check| {
        groups
            .insert(check.group, *check)
            .is_some_and(|previous| previous != *check)
    }) {
        return Err(io::Error::other(format!(
            "Inconsistent source check group: {}",
            check.group
        )));
    }
    Ok(())
}

fn hash_definition(rule: &Rule, dependencies: &[u8; 32]) -> Sha256 {
    let mut hash = Sha256::new();
    for text in ["boring-rule-v2", rule.title, rule.requirements, rule.policy, rule.init] {
        part(&mut hash, text.as_bytes());
    }
    if let Some(check) = rule.source_check {
        let inputs = [
            check.group,
            check.applicability,
            if check.by_default {
                "default"
            } else {
                "explicit"
            },
            check.rust,
            check.python,
        ];
        inputs
            .iter()
            .for_each(|text| part(&mut hash, text.as_bytes()));
    }
    part(&mut hash, dependencies);
    hash
}

pub(crate) fn compute(
    rules: &[Rule],
    mut read: impl FnMut(&str) -> io::Result<Vec<u8>>,
) -> io::Result<BTreeMap<u16, String>> {
    check_catalog(rules)?;
    let dependencies = dependency_digest(&read("Cargo.toml")?, &read("Cargo.lock")?)?;
    // Read/hash each dependency file once, even when several rules use it.
    let all_sources: BTreeSet<_> = SHARED_SOURCE
        .iter()
        .copied()
        .chain(rules.iter().flat_map(|rule| rule.sources.iter().copied()))
        .collect();
    let files = all_sources
        .into_iter()
        .map(|source| Ok((source, <[u8; 32]>::from(Sha256::digest(read(source)?)))))
        .collect::<io::Result<BTreeMap<_, _>>>()?;
    Ok(rules
        .iter()
        .map(|rule| (rule.number, rule_digest(rule, &dependencies, &files)))
        .collect())
}

fn rule_digest(rule: &Rule, dependencies: &[u8; 32], files: &BTreeMap<&str, [u8; 32]>) -> String {
    let mut hash = hash_definition(rule, dependencies);
    let sources: BTreeSet<_> = SHARED_SOURCE.iter().chain(rule.sources).copied().collect();
    for source in sources {
        part(&mut hash, source.as_bytes());
        part(&mut hash, &files[source]);
    }
    format!("{:x}", hash.finalize())
}
