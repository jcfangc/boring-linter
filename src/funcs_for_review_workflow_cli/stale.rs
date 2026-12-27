//! Compare recorded evidence with the compiled dependency graph, even for silent rules.
use super::{Exemption, RULES, by_number};
use crate::rules::{ScopeParts, fingerprint, inputs};
use boring_linter::{Diagnostic, LockEvidence, Severity};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const DEFINITION: &str = "definition";
const DEFINITION_LABEL: &str = "rule definition";
const REMOVED: &str = "removed";
const ADDED: &str = "added";
const CHANGED: &str = "changed";
const SINGLE_OWNER: usize = 1;
const SOURCE_PREFIX: &str = "src/";
const SEPARATOR: &str = ", ";
const UNKNOWN_RULE: &str = "UNKNOWN_LOCK_RULE";
const LOCK_FILE: &str = "boring.lock";
const FIRST_LINE: usize = 1;
const UNVERIFIED: &str = "Cannot verify prior inputs. Review scope and requirements.";
const OBSOLETE: &str = "Rule or scope no longer supported.";
const REMOVE: &str = "Remove this obsolete entry from boring.lock.";
const RENEW: &str = "Review the current requirement. Renew this scope with boring exempt --fingerprint and --reason, or remove the entry.";
const REVIEW_SHARED: &str = "Consider extracting rule-specific logic from shared files, then recheck. Preserve real dependencies. For intentional changes, review and renew this scope with boring exempt --fingerprint and --reason, or remove the entry.";

pub(super) fn snapshot(number: u16) -> BTreeMap<String, String> {
    // boring:reason[24] The lock persists the full ordered input map of this one rule for future comparisons.
    inputs(number)
        .iter()
        // boring:reason[26] BTreeMap's FromIterator contract requires a key and value pair.
        .map(|input| (input.name.into(), input.value.into()))
        .collect()
}

// Preserve absence of trustworthy evidence separately from a verified empty diff.
#[derive(Default)]
struct Changes {
    entries: Option<Vec<String>>,
    shared: bool,
}

fn changes(record: &Exemption) -> Changes {
    let ScopeParts { kind, path } = record.scope.parts();
    let digest = fingerprint(
        record
            .inputs
            .iter()
            // boring:reason[26] BTreeMap yields paired key and value references in digest order.
            .flat_map(|(key, value)| [key.as_str(), value.as_str()]),
    );
    // Old lock formats and edited scopes have no trustworthy per-file baseline.
    if record.inputs.is_empty()
        || fingerprint([&digest, kind, path.to_str().unwrap_or_default()]) != record.fingerprint
    {
        // Do not attribute changes to individual inputs without a verified prior scope.
        return Changes::default();
    }
    let current = inputs(record.number);
    // The generated slice is sorted by key. Borrow existing hashes for this comparison.
    let lookup = |key: &str| {
        // Look up borrowed evidence without cloning a full map per stale scope.
        current
            .binary_search_by(|input| input.name.cmp(key))
            .ok()
            .map(|index| current[index].value)
    };
    let prior = &record.inputs;
    // boring:reason[24] Sort only changed names to keep the lock report deterministic, bounded by both input lists.
    let changed: BTreeSet<_> = current
        .iter()
        .filter(|input| prior.get(input.name).map(String::as_str) != Some(input.value))
        .map(|input| input.name)
        .chain(
            prior
                .keys()
                .map(String::as_str)
                .filter(|key| lookup(key).is_none()),
        )
        .collect();
    let mut shared = false;
    // boring:reason[24] JSON evidence requires one owned description per changed key, also reused for human output.
    let entries = changed
        .into_iter()
        .map(|key| {
            // The definition has no source path and cannot be factored into a smaller module.
            if key == DEFINITION {
                // Name the policy itself instead of suggesting an implementation change.
                return DEFINITION_LABEL.to_owned();
            }
            let consumers = RULES
                .iter()
                .filter(|rule| {
                    // Count only rules that still consume the changed input.
                    inputs(rule.number)
                        .binary_search_by(|input| input.name.cmp(key))
                        .is_ok()
                })
                .count();
            // Classify the key by which version still contains it.
            let action = if !prior.contains_key(key) {
                // Newly declared dependencies enlarge the reviewed scope.
                ADDED
            } else if lookup(key).is_none() {
                // The previous lock still names an input no longer read.
                REMOVED
            } else {
                // Both versions name this input and the digests differ.
                CHANGED
            };
            shared |= consumers > SINGLE_OWNER && key.starts_with(SOURCE_PREFIX);
            format!("{key:?} {action} ({consumers} current rule consumers)")
        })
        .collect();
    Changes {
        entries: Some(entries),
        shared,
    }
    // boring:reason[51] Accumulate shared ownership during the single formatting pass until its last entry.
}

pub(super) fn diagnostics(records: &[&Exemption]) -> Vec<Diagnostic<'static>> {
    let count = records.len();
    // boring:reason[24] Deduplicate rule numbers across scopes to count affected rules once per stale batch.
    let rules = records
        .iter()
        .map(|r| r.number)
        .collect::<BTreeSet<_>>()
        .len();
    // boring:reason[24] Return one diagnostic per stale entry for the caller's combined findings list.
    records
        .iter()
        .map(|record| diagnostic(record, count, rules))
        .collect()
}

fn diagnostic(record: &Exemption, count: usize, rules: usize) -> Diagnostic<'static> {
    let number = record.number;
    let rule = by_number(number);
    let ScopeParts { kind, path } = record.scope.parts();
    // The root approval is encoded with no path.
    let scope = if path.as_os_str().is_empty() {
        // Avoid displaying a fictitious empty filename.
        kind.into()
    } else {
        // Preserve quotes around paths containing spaces.
        format!("{kind} {path:?}")
    };
    let supported = rule.filter(|r| record.scope.validate(r.policy));
    let changes = supported.map(|_| changes(record)).unwrap_or_default();
    let current = supported.map(|r| r.fingerprint(&record.scope));
    // A removed rule or scope has no valid replacement fingerprint.
    let detail = supported.zip(current.as_ref()).map_or_else(
        || OBSOLETE.to_owned(),
        // boring:reason[26] Option::zip supplies the supported rule and its corresponding fingerprint together.
        |(supported_rule, pin)| {
            // Only verified prior input lists can explain individual changes.
            let evidence = changes
                .entries
                .as_ref()
                .map_or_else(|| UNVERIFIED.to_owned(), |list| list.join(SEPARATOR));
            format!(
                "{evidence} Current fingerprint {}. {}",
                pin, supported_rule.requirements
            )
        },
    );
    // Give advice only for scopes which the current rule can still accept.
    let remedy = if supported.is_none() {
        // A fresh reason cannot rescue an obsolete scope.
        REMOVE
    } else if changes.shared {
        // Explain the structural alternative to repeated confirmation.
        REVIEW_SHARED
    } else {
        // Ordinary changes need review of this individual decision.
        RENEW
    };
    let info = LockEvidence {
        number,
        kind,
        path: path.to_owned(),
        recorded: record.fingerprint.clone(),
        current,
        stale_entries: count,
        affected_rules: rules,
        changed_inputs: changes.entries,
    };
    Diagnostic {
        rule: rule.map_or(UNKNOWN_RULE, |r| r.code),
        path: Path::new(LOCK_FILE),
        line: FIRST_LINE,
        severity: Severity::Stale(Box::new(info)),
        cause: format!(
            "{count} stale exemptions across {rules} rules. Rule {number}, {scope}, recorded {}. {detail}",
            record.fingerprint
        ),
        remedy,
        exemption_reason: None,
    }
}

#[cfg(test)]
mod test_support_for_stale;
#[cfg(test)]
mod tests_for_changes;
#[cfg(test)]
mod tests_for_diagnostic;
#[cfg(test)]
mod tests_for_diagnostics;
#[cfg(test)]
mod tests_for_snapshot;
