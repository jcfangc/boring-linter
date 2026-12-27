// Construct the immutable rule digest from explicit source dependencies.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use sha2::{Digest, Sha256};

// Applicability and language defaults affect what an exemption covers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SourceSpec {
    pub(crate) group: &'static str,
    pub(crate) applicability: &'static str,
    pub(crate) by_default: bool,
    pub(crate) rust: &'static str,
    pub(crate) python: &'static str,
}

// Numeric selectors identify catalog rows independently of their content digest.
#[derive(Clone, Copy)]
pub(crate) struct Rule {
    pub(crate) number: u16,
    pub(crate) code: &'static str,
    pub(crate) title: &'static str,
    pub(crate) requirements: &'static str,
    pub(crate) policy: &'static str,
    pub(crate) sources: &'static [&'static str],
    pub(crate) source_check: Option<SourceSpec>,
}

const GROUP_PREFIX: char = '@';
const DIGEST_BYTES: usize = 32;
const PACKAGE: &str = "package";
const NAME: &str = "name";
const VERSION: &str = "version";
const SOURCE: &str = "source";
const MANIFEST: &str = "Cargo.toml";
const LOCK: &str = "Cargo.lock";
const NO_PACKAGE: &str = "Cargo.toml has no package table";
const NO_NAME: &str = "Cargo.toml has no package name";
const NO_PACKAGES: &str = "Cargo.lock has no packages";
const NO_LOCAL: &str = "Cargo.lock has no local linter package";
const RESERVED_NUMBER: u16 = 0;
const SCHEMA: &str = "boring-rule-v3";
const DEFAULT: &str = "default";
const EXPLICIT: &str = "explicit";
const COMMON_SOURCES: [&str; 2] = [
    "src/rules/scope.rs",
    "src/funcs_for_review_workflow_cli/exemption_policy.rs",
];
const DEFINITION: &str = "definition";
const RESOLUTION: &str = "Cargo.toml + Cargo.lock";

// Group names are organizational. Only the resolved leaves bind an exemption.
struct Group {
    name: &'static str,
    children: &'static [&'static str],
}
const GROUPS: &[Group] = &[
    Group {
        name: "@worktree",
        children: &["src/git_worktree.rs", "src/check_config.rs", "src/config.rs"],
    },
    Group {
        name: "@snapshot",
        children: &["@worktree", "src/git_worktree/staged.rs"],
    },
    Group {
        name: "@scripts",
        children: &["@worktree", "src/check_scripts.rs"],
    },
    Group {
        name: "@reminders",
        children: &["@worktree", "src/check_reminders.rs"],
    },
];

fn expand(
    name: &'static str,
    stack: &mut BTreeSet<&'static str>,
    result: &mut BTreeSet<&'static str>,
) -> io::Result<()> {
    // Ordinary leaves are read once even if reachable through multiple groups.
    if !name.starts_with(GROUP_PREFIX) {
        // Deduplicate files shared by nested dependency groups.
        result.insert(name);
        return Ok(());
    }
    // Only a repeated ancestor indicates a cycle in the current expansion.
    if !stack.insert(name) {
        // Reject the catalog before publishing incomplete evidence.
        return Err(io::Error::other(format!("Cyclic dependency {name}")));
    }
    let group = GROUPS
        .iter()
        .find(|group| group.name == name)
        .ok_or_else(|| io::Error::other(format!("Unknown dependency {name}")))?;
    // Resolve transitive dependencies before popping this ancestor.
    for child in group.children {
        // Keep the current ancestry for recursive cycle detection.
        expand(child, stack, result)?;
    }
    stack.remove(name);
    Ok(())
}

fn part(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_be_bytes());
    hash.update(bytes);
}

#[cfg(test)]
pub(crate) fn scoped_digest(digest: &str, kind: &str, path: &str) -> String {
    let mut hash = Sha256::new();
    // Use the same field order as the runtime scope encoder.
    for value in [digest, kind, path] {
        // Prefix each field with its byte length to distinguish adjacent values.
        part(&mut hash, value.as_bytes());
    }
    format!("{:x}", hash.finalize())
} // boring:reason[51] Each field updates one streaming digest until finalize consumes it.

// Cargo features can be unified between dependencies. Use the complete
// dependency resolution of this crate as a conservative shared input. Exclude
// the linter's own version, so a version-only release does not revoke reasons.
fn dependency_digest(manifest: &[u8], lock: &[u8]) -> io::Result<[u8; DIGEST_BYTES]> {
    let parse = |bytes: &[u8]| -> io::Result<toml::Value> {
        // Decode both files strictly so malformed metadata cannot produce a valid pin.
        let text = std::str::from_utf8(bytes).map_err(io::Error::other)?;
        toml::from_str(text).map_err(io::Error::other)
    };
    let mut manifest = parse(manifest)?;
    let mut lock = parse(lock)?;
    let package = manifest
        .get_mut(PACKAGE)
        .and_then(toml::Value::as_table_mut)
        .ok_or_else(|| io::Error::other(NO_PACKAGE))?;
    let name = package
        .get(NAME)
        .and_then(toml::Value::as_str)
        .ok_or_else(|| io::Error::other(NO_NAME))?
        .to_owned();
    package.remove(VERSION);
    let packages = lock
        .get_mut(PACKAGE)
        .and_then(toml::Value::as_array_mut)
        .ok_or_else(|| io::Error::other(NO_PACKAGES))?;
    let local = packages
        .iter_mut()
        .find(|package| {
            // External packages may have the same name but carry a source URL.
            package.get(NAME).and_then(toml::Value::as_str) == Some(name.as_str())
                && package.get(SOURCE).is_none()
        })
        .ok_or_else(|| io::Error::other(NO_LOCAL))?;
    local.as_table_mut().unwrap().remove(VERSION);
    let mut hash = Sha256::new();
    // Canonical maps retain declared features, dependency sources, versions,
    // resolved dependencies and checksums without TOML formatting or comments.
    for document in [manifest, lock] {
        // Preserve the boundary between the manifest and lockfile.
        part(
            &mut hash,
            &serde_json::to_vec(&document).map_err(io::Error::other)?,
        );
    }
    Ok(hash.finalize().into())
} // boring:reason[51] Normalize the two package versions before consuming both documents into the same digest.

fn check_catalog(rules: &[Rule]) -> io::Result<()> {
    // boring:reason[24] Track previously seen selectors to reject duplicate numbers in one catalog pass.
    let mut numbers = BTreeSet::new();
    // boring:reason[24] Codes have a separate uniqueness constraint even when numbers differ.
    let mut codes = BTreeSet::new();
    // Stop at the first ambiguous selector before deriving any fingerprints.
    if let Some(rule) = rules.iter().find(|rule| {
        // Reject either collision even when the other selector is still unique.
        rule.number == RESERVED_NUMBER || !numbers.insert(rule.number) || !codes.insert(rule.code)
    }) {
        // Identify the offending row in the build error.
        return Err(io::Error::other(format!(
            "Duplicate or invalid rule number/code: {}",
            rule.number
        )));
    }
    // boring:reason[24] Store one source specification per group to compare later registrations.
    let mut groups = BTreeMap::new();
    let mut checks = rules.iter().filter_map(|rule| rule.source_check);
    // A shared detector must have consistent activation settings across its rules.
    if let Some(check) = checks.find(|check| {
        // Compare the prior registration before replacing it.
        groups
            .insert(check.group, *check)
            .is_some_and(|previous| previous != *check)
    }) {
        // Name the detector group so both registrations can be reviewed.
        return Err(io::Error::other(format!(
            "Inconsistent source check group: {}",
            check.group
        )));
    }
    Ok(())
} // boring:reason[51] The validation indexes grow only during catalog traversal and never escape.

fn selection_mode(check: &SourceSpec) -> &'static str {
    // Activation changes invalidate the prior decision even for identical detector code.
    if check.by_default {
        // Included by a plain repository scan.
        DEFAULT
    } else {
        // Requires an explicit rule selector.
        EXPLICIT
    }
}

fn hash_definition(rule: &Rule) -> String {
    let mut hash = Sha256::new();
    // Preserve the v3 field order across catalog renumbering.
    for text in [SCHEMA, rule.title, rule.requirements, rule.policy] {
        // Keep the literal bytes of every requirement, including whitespace.
        part(&mut hash, text.as_bytes());
    }
    // Only source checks have language activation settings.
    if let Some(check) = &rule.source_check {
        // Bind all settings that can change which sources a rule inspects.
        let inputs = [
            check.group,
            check.applicability,
            selection_mode(check),
            check.rust,
            check.python,
        ];
        inputs
            .iter()
            .for_each(|text| part(&mut hash, text.as_bytes()));
    }
    format!("{:x}", hash.finalize())
} // boring:reason[51] Each field updates one streaming digest until finalize consumes it.

pub(crate) type Inputs = BTreeMap<&'static str, String>;

pub(crate) fn inputs(
    rules: &[Rule],
    // boring:reason[50] Own the reader callback for one catalog build so it can count or track file reads.
    mut read: impl FnMut(&str) -> io::Result<Vec<u8>>,
) -> io::Result<BTreeMap<u16, Inputs>> {
    check_catalog(rules)?;
    let dependencies = dependency_digest(&read(MANIFEST)?, &read(LOCK)?)?;
    let resolution = format!("{:x}", Sha256::digest(dependencies));
    // boring:reason[24] Cache each input digest once across rules, without retaining any source bytes.
    let mut files = BTreeMap::new();
    // boring:reason[24] The build emits both the digest and evidence lookup from a single ordered catalog.
    let mut result = BTreeMap::new();
    // Each rule gets its own transitive inputs plus the shared scope policy.
    for rule in rules {
        // Share the file cache but never carry evidence over from a previous rule.
        let evidence = rule_inputs(rule, &resolution, &mut files, &mut read)?;
        result.insert(rule.number, evidence);
    }
    Ok(result)
} // boring:reason[51] The reader and file cache span all consumers so shared inputs are read exactly once.

fn rule_inputs(
    rule: &Rule,
    resolution: &str,
    files: &mut Inputs,
    read: &mut impl FnMut(&str) -> io::Result<Vec<u8>>,
) -> io::Result<Inputs> {
    // boring:reason[24] Merge shared and rule-specific paths before hashing so overlapping groups contribute once.
    let mut sources = BTreeSet::from(COMMON_SOURCES);
    // Expand each root with an independent ancestry stack.
    for name in rule.sources {
        // boring:reason[24] Cycle detection needs only the groups on the active recursion path.
        expand(name, &mut BTreeSet::new(), &mut sources)?;
    }
    // boring:reason[24] The lock records individual input digests to explain precisely which dependencies changed.
    let mut evidence = Inputs::new();
    evidence.insert(DEFINITION, hash_definition(rule));
    evidence.insert(RESOLUTION, resolution.to_owned());
    // Keep cache access separate from each rule’s ordered evidence.
    for name in sources {
        // Resolve each path once even when several detectors consume the file.
        evidence.insert(name, cached_digest(name, files, read)?);
    }
    Ok(evidence)
} // boring:reason[51] Finish expanding the source set and recording its digests before returning immutable evidence.

fn cached_digest(
    name: &'static str,
    files: &mut Inputs,
    read: &mut impl FnMut(&str) -> io::Result<Vec<u8>>,
) -> io::Result<String> {
    use std::collections::btree_map::Entry;
    // Avoid a second lookup while retaining the original reader error on cache misses.
    match files.entry(name) {
        // Each rule owns its copy so the build cache can be dropped independently.
        Entry::Occupied(slot) => Ok(slot.get().clone()),
        // A failed read must leave the cache empty for this path.
        Entry::Vacant(slot) => {
            // Discard source bytes as soon as their digest is available.
            let digest = format!("{:x}", Sha256::digest(read(name)?));
            Ok(slot.insert(digest).clone())
        }
    }
}

pub(crate) fn digest(inputs: &Inputs) -> String {
    let mut hash = Sha256::new();
    // Traverse sorted keys so source declaration order cannot affect the digest.
    for name in inputs.keys() {
        // Bind each input path before its corresponding digest.
        part(&mut hash, name.as_bytes());
        part(&mut hash, inputs[name].as_bytes());
    }
    format!("{:x}", hash.finalize())
} // boring:reason[51] The final digest depends on every path and value in order.

#[cfg(test)]
pub(crate) fn compute(
    rules: &[Rule],
    // boring:reason[50] Transfer the one-shot test reader to the same evidence builder used by the production catalog.
    read: impl FnMut(&str) -> io::Result<Vec<u8>>,
) -> io::Result<BTreeMap<u16, String>> {
    let evidence = inputs(rules, read)?;
    // boring:reason[24] Regression tests compare complete before and after maps by numeric selector.
    let mut digests = BTreeMap::new();
    // Recompute from the supplied evidence so test readers can simulate edits independently.
    for number in evidence.keys() {
        // Preserve the selector for cross-catalog comparisons.
        digests.insert(*number, digest(&evidence[number]));
    }
    Ok(digests)
} // boring:reason[51] Return the map only after the last selector has been inserted.
