//! theme: review_workflow_cli
//! Keep scope validation, lock updates and review output consistent across commands.

// boring:reason[110] Review input, scope validation and lock publication form one CLI transaction. Digest comparison already belongs to the stale submodule.
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, BufReader, Write};
use std::path::{Path, PathBuf};

use boring_linter::git_worktree::Worktree;
use boring_linter::{Diagnostic, Severity, rust};
use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::rules::{
    ExemptionPolicy, ExemptionScope, LEGACY, RULES, Rule, by_code, by_number, is_repo_path,
};
use crate::{Format, render, render_with_rules};

/// Legacy workflow commands always operate at repository scope.
#[derive(Args)]
pub(crate) struct ReviewWorkflowArgs {
    /// Select a workflow reminder. Defaults to rule 1.
    #[arg(long, conflicts_with = "exempt")]
    rule: Option<u16>,
    /// Record an exemption for the selected rule number.
    #[arg(long, requires = "reason")]
    exempt: Option<u16>,
    #[arg(long, requires = "exempt")]
    reason: Option<String>,
    /// Reject the write if the rule fingerprint differs.
    #[arg(long, requires = "exempt")]
    fingerprint: Option<String>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

/// Clap enforces mutual exclusion while the caller decides whether omission is legal.
#[derive(Args)]
#[group(multiple = false)]
struct ScopeArgs {
    #[arg(long)]
    repository: bool,
    #[arg(long)]
    directory: Option<PathBuf>,
    #[arg(long)]
    file: Option<PathBuf>,
}

impl ScopeArgs {
    // boring:reason[50] Move the selected path into the scope without cloning it.
    fn into_scope(self) -> Option<ExemptionScope> {
        self.directory
            .map(ExemptionScope::Directory)
            .or_else(|| self.file.map(ExemptionScope::File))
            .or(self.repository.then_some(ExemptionScope::Repository))
    }
}

/// A write names one rule, one explicit scope and a reason.
#[derive(Args)]
pub(crate) struct ExemptArgs {
    number: u16,
    #[command(flatten)]
    scope: ScopeArgs,
    #[arg(long)]
    reason: String,
    #[arg(long)]
    fingerprint: Option<String>,
}

// boring:reason[69] Clap derives a reusable catalog options group that the dispatcher passes intact.
/// The catalog is independent of a project, file selection or a lock.
#[derive(Args)]
pub(crate) struct ListRulesArgs {
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

/// A numeric write and a named read command must never accept each other's arguments.
#[derive(Args)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
pub(crate) struct ExemptionCommand {
    #[command(subcommand)]
    query: Option<Query>,
    number: Option<u16>,
    #[command(flatten)]
    scope: ScopeArgs,
    #[arg(long)]
    reason: Option<String>,
    #[arg(long)]
    fingerprint: Option<String>,
}

/// Querying a scope never creates a writer lock.
#[derive(Subcommand)]
enum Query {
    /// Show active lock approvals, optionally resolved for a repository, directory or file.
    List {
        #[command(flatten)]
        scope: ScopeArgs,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Explain one rule's eligibility, matching reason and exact fingerprint for this scope.
    Explain {
        number: u16,
        #[command(flatten)]
        scope: ScopeArgs,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
}

mod funcs_for_exemption_queries;
use funcs_for_exemption_queries::inspect;
const EXPLICIT_SCOPE: &str = "Select --repository, --directory or --file explicitly.";
const CHOOSE_ACTION: &str = "Use boring exempt list, boring exempt explain NUMBER, or boring exempt NUMBER with a scope and --reason.";

// boring:reason[50] Consume the selector once to pass the chosen path into the query or write.
pub(crate) fn run_exemption(args: ExemptionCommand) -> io::Result<bool> {
    // Each read command is separate from the only path that can update boring.lock.
    match args.query {
        // Unfiltered lists describe approvals at their recorded scopes.
        Some(Query::List { scope, format }) => inspect(None, scope.into_scope(), format),
        // A new pin always needs an explicit scope.
        Some(Query::Explain {
            number,
            scope,
            format,
        }) => inspect(Some(number), scope.into_scope(), format),
        // Preserve numeric writes with their original reason and fingerprint requirements.
        None => run_exempt(ExemptArgs {
            number: args.number.ok_or_else(|| io::Error::other(CHOOSE_ACTION))?,
            scope: args.scope,
            reason: args.reason.ok_or_else(|| io::Error::other(CHOOSE_ACTION))?,
            fingerprint: args.fingerprint,
        }),
    }
}

/// Scoped lock evidence persists the rule inputs used to explain later changes.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Exemption {
    number: u16,
    scope: ExemptionScope,
    fingerprint: String,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    inputs: std::collections::BTreeMap<String, String>,
    reason: String,
}

impl Exemption {
    fn current(&self) -> bool {
        by_number(self.number).is_some_and(|rule| {
            // Both queries and checks reject unsupported or superseded pins.
            self.scope.validate(rule.policy) && self.fingerprint == rule.fingerprint(&self.scope)
        })
    }
}

mod exemption_policy;
mod stale;
use exemption_policy::apply_exemption;

/// The first published workflow locks used aliases and an optional digest.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OldExemption {
    rule: String,
    #[serde(default)]
    fingerprint: Option<String>,
    reason: String,
}

/// Read each published format without accepting mixtures of incompatible records.
#[derive(Deserialize)]
#[serde(untagged)]
enum ExemptionFile {
    Records(Vec<Exemption>),
    OldRecords(Vec<OldExemption>),
    Single(OldExemption),
}

fn select_rule(number: u16) -> io::Result<&'static Rule> {
    by_number(number).ok_or_else(|| {
        // Direct unknown numbers to the catalog supplied by this binary.
        io::Error::other(format!(
            "Unknown rule number {number}; see boring-linter rules"
        ))
    })
}

pub(crate) fn run_review_workflow(args: &ReviewWorkflowArgs) -> io::Result<bool> {
    const WORKFLOW_ONLY: &str =
        "Select a repository workflow rule marked repository_only by boring rules.";
    const ROOT: &str = ".";
    const FIRST_LINE: usize = 1;
    let rule = select_rule(args.exempt.or(args.rule).unwrap_or(ORIGINAL_REVIEWER))?;
    // The compatibility command cannot express file or directory scopes.
    if rule.policy != ExemptionPolicy::RepositoryOnly {
        // Reject broader policy choices before opening the repository.
        return Err(io::Error::other(WORKFLOW_ONLY));
    }
    let root = Worktree::root()?;
    let scope = ExemptionScope::Repository;
    let fingerprint = rule.fingerprint(&scope);
    // Clap requires an explanation only for the explicit write form.
    let records = match args.reason.as_deref() {
        // Show the same snapshot that the writer just committed.
        Some(reason) => record_exemption(&root, rule, scope, reason, args.fingerprint.as_deref())?,
        // A read never migrates the on-disk lock.
        None => read_exemptions(&root)?,
    };
    let previous = records
        .iter()
        .find(|entry| entry.number == rule.number && entry.scope == ExemptionScope::Repository);
    let exemption = previous.filter(|entry| entry.fingerprint == fingerprint);
    let unmet = exemption.is_none();
    let finding = Diagnostic {
        rule: rule.code,
        path: Path::new(ROOT),
        line: FIRST_LINE,
        severity: exemption.map_or(Severity::Review, |_| Severity::Exempt),
        // Explain why an existing decision no longer satisfies the reminder.
        cause: if unmet && previous.is_some() {
            // Keep the previous reason out of the active exemption field.
            format!(
                "{} The rule changed since its exemption was recorded.",
                rule.title
            )
        } else {
            // The catalog title suffices for a new or confirmed rule.
            rule.title.into()
        },
        remedy: rule.requirements,
        exemption_reason: exemption.map(|entry| entry.reason.as_str()),
    };
    render(io::stdout().lock(), args.format, &[finding])?;
    Ok(unmet)
}

// boring:reason[50] Transfer the selected path into the persisted record.
pub(crate) fn run_exempt(args: ExemptArgs) -> io::Result<bool> {
    let scope = args
        .scope
        .into_scope()
        .ok_or_else(|| io::Error::other(EXPLICIT_SCOPE))?;
    let rule = select_rule(args.number)?;
    let root = Worktree::root()?;
    record_exemption(
        &root,
        rule,
        scope,
        &args.reason,
        args.fingerprint.as_deref(),
    )?;
    Ok(false)
}

// boring:reason[94] The catalog writes directly to locked process stdout. check_rule_fingerprints validates the executable output against independently recomputed digests.
// boring:reason[95] The finite catalog and both output modes are fixed. check_scoped_exemptions checks the public JSON and human surfaces.
// boring:reason[50] The parser hands off the small catalog options object once at dispatch.
pub(crate) fn list_rules(args: ListRulesArgs) -> io::Result<bool> {
    let mut output = io::stdout().lock();
    // Keep both formats independent of repository state, including malformed locks.
    match args.format {
        // Serialize public rule fields without any scope-specific fingerprint.
        Format::Json => {
            // Serialize the static slice without cloning or hashing its members.
            serde_json::to_writer(&mut output, RULES)?;
            writeln!(output)?;
        }
        // Human readers can find policy alongside the rule title.
        Format::Human => {
            // Each catalog entry has a fixed policy independent of the selected language.
            for rule in RULES {
                // Include the requirements verbatim to support review before approval.
                writeln!(
                    output,
                    "{}  {}  {}",
                    rule.number,
                    rule.title,
                    rule.policy.label()
                )?;
                writeln!(output, "    {}", rule.requirements)?;
            }
        }
    }
    Ok(false)
    // boring:reason[51] Keep the output guard through the final write.
}

pub(crate) fn render_source(
    // boring:reason[50] The output format is a Copy enum.
    format: Format,
    // boring:reason[50] Move owned diagnostic messages into the final report without duplicating their text.
    findings: Vec<Diagnostic<'_>>,
    base: &Path,
    // boring:reason[50] The optional repository reference is Copy.
    root: Option<&Path>,
) -> io::Result<bool> {
    let records = root.map(read_exemptions).transpose()?.unwrap_or_default();
    render_findings(
        |rows, rules| render_with_rules(io::stdout().lock(), format, rows, rules),
        findings,
        base,
        root,
        &records,
        &[],
        None,
    )
}

pub(crate) fn render_worktree_check(
    // boring:reason[50] The output format is a Copy enum.
    format: Format,
    // boring:reason[50] Move owned diagnostic messages into the final report without duplicating their text.
    findings: Vec<Diagnostic<'_>>,
    root: &Path,
    numbers: &[u16],
    database_tests: &rust::DatabaseTestReview,
) -> io::Result<bool> {
    let records = read_exemptions(root)?;
    render_findings(
        |rows, rules| render_with_rules(io::stdout().lock(), format, rows, rules),
        findings,
        root,
        Some(root),
        &records,
        numbers,
        Some(database_tests),
    )
}

pub(crate) fn render_staged(
    // boring:reason[50] The output format is a Copy enum.
    format: Format,
    // boring:reason[50] Move owned diagnostic messages into the final report without duplicating their text.
    findings: Vec<Diagnostic<'_>>,
    root: &Path,
    // boring:reason[50] The reader consumes one index lookup against the caller’s selected snapshot.
    read: impl FnOnce(&Path) -> io::Result<Option<Vec<u8>>>,
    numbers: &[u16],
) -> io::Result<bool> {
    let records = read(Path::new(LOCK_FILE))?
        .as_deref()
        .map(parse_exemptions)
        .transpose()?
        .unwrap_or_default();
    render_findings(
        |rows, rules| render_with_rules(io::stdout().lock(), format, rows, rules),
        findings,
        root,
        Some(root),
        &records,
        numbers,
        None,
    )
}

fn render_findings(
    // boring:reason[50] Emit one complete report only after every approval has been checked.
    emit: impl FnOnce(&[Diagnostic<'_>], &[u16]) -> io::Result<()>,
    // boring:reason[50] Move owned diagnostic messages into the final report without duplicating their text.
    findings: Vec<Diagnostic<'_>>,
    base: &Path,
    // boring:reason[50] The optional repository reference is Copy.
    root: Option<&Path>,
    records: &[Exemption],
    numbers: &[u16],
    // boring:reason[50] The optional database review borrows the evidence and is Copy.
    database_tests: Option<&rust::DatabaseTestReview>,
) -> io::Result<bool> {
    // boring:reason[26] Iterator partition returns the current and expired halves of one snapshot.
    // boring:reason[24] Index borrowed approvals once per check to avoid hashing every record for every finding.
    let (mut active, expired): (Vec<_>, Vec<_>) = records.iter().partition(|entry| entry.current());
    active.retain(|entry| entry.eligible(database_tests));
    // boring:reason[24] The renderer needs the full diagnostic slice including unsuppressible stale records.
    let findings: Vec<_> = findings
        .into_iter()
        .map(|finding| apply_exemption(finding, &active, base, root))
        .chain(stale::diagnostics(&expired))
        .collect();
    let reported = {
        // boring:reason[24] Deduplicate selected and stale rule numbers for one summary row per rule.
        let mut reported = numbers.to_vec();
        reported.extend(expired.iter().map(|r| r.number));
        reported.sort_unstable();
        reported.dedup();
        reported
        // boring:reason[51] Only the merge and in-place ordering need mutable access to rule numbers.
    };
    emit(&findings, &reported)?;
    Ok(findings
        .iter()
        .any(|finding| !matches!(finding.severity, Severity::Exempt)))
    // boring:reason[51] The active set is filtered against database evidence after splitting out expired approvals.
}

fn validate(record: &Exemption) -> io::Result<()> {
    const BLANK: &str = "boring.lock requires a reason containing a visible letter or number";
    const INVALID: &str =
        "boring.lock requires a positive rule number, normalized scope and SHA-256 fingerprint";
    const HEX_LENGTH: usize = 64;
    const INVALID_NUMBER: u16 = 0;
    const FILLERS: &[char] = &['\u{115f}', '\u{1160}', '\u{3164}', '\u{ffa0}'];
    let visible_reason = record.reason.chars().any(|character| {
        // Unicode classifies Hangul fillers as letters although they render blank.
        character.is_alphanumeric() && !FILLERS.contains(&character)
    });
    // Require a readable explanation even for obsolete and migrated records.
    if !visible_reason {
        // Distinguish a missing explanation from a malformed identity.
        return Err(io::Error::other(BLANK));
    }
    let digest = &record.fingerprint;
    // Unsupported rules must still parse so the review can show how to remove them.
    if record.number == INVALID_NUMBER
        || !record.scope.validate(ExemptionPolicy::SourceScoped)
        || digest.len() != HEX_LENGTH
        || !digest
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    {
        // Never normalize a malformed path or digest into an accepted decision.
        return Err(io::Error::other(INVALID));
    }
    Ok(())
}

const LOCK_FILE: &str = "boring.lock";
const WRITER_LOCK: &str = "boring-review-workflow.lock";
const ORIGINAL_REVIEWER: u16 = 1;

// boring:reason[50] Move the old reason and saved digest into the converted record without duplicating either.
fn migrate(record: OldExemption) -> io::Result<Exemption> {
    const UNKNOWN: &str = "Unknown v0.2.x workflow rule in boring.lock";
    const MISSING: &str = "Missing v0.2.1 workflow rule fingerprint in boring.lock";
    // Never resolve a retired alias against the live catalog.
    let Some(legacy) = LEGACY.iter().find(|entry| entry.alias == record.rule) else {
        // The numeric identity cannot be inferred for an unpublished alias.
        return Err(io::Error::other(UNKNOWN));
    };
    let saved = record
        .fingerprint
        .or_else(|| {
            // Only the first reviewer format predates stored fingerprints.
            (legacy.number == ORIGINAL_REVIEWER).then(|| legacy.old.to_owned())
        })
        .ok_or_else(|| io::Error::other(MISSING))?;
    // Preserve unknown fingerprints for later stale reporting.
    let fingerprint = if saved == legacy.old {
        // Use the conversion frozen at publication without silently approving today's rule.
        legacy.migrated.into()
    } else {
        // A different prior digest cannot claim the known legacy version.
        saved
    };
    Ok(Exemption {
        number: legacy.number,
        scope: ExemptionScope::Repository,
        fingerprint,
        inputs: Default::default(),
        reason: record.reason,
    })
}

pub(crate) fn repository_exempt(root: &Path, rule: &Rule) -> io::Result<bool> {
    Ok(read_exemptions(root)?.iter().any(|entry| {
        // A local scope cannot authorize a repository-wide action.
        entry.number == rule.number
            && entry.scope == ExemptionScope::Repository
            && entry.fingerprint == rule.fingerprint(&entry.scope)
    }))
}

fn read_exemptions(root: &Path) -> io::Result<Vec<Exemption>> {
    const NON_FILE: &str = "boring.lock must be a regular file";
    let path = root.join(LOCK_FILE);
    // Only absence means a new repository. Never read through a symbolic link.
    let metadata = match fs::symlink_metadata(&path) {
        // Check the directory entry before opening the reader.
        Ok(metadata) => metadata,
        // Preserve permission and other metadata errors.
        Err(error) => {
            // A user may not have recorded any approvals yet.
            if error.kind() == io::ErrorKind::NotFound {
                // No allocation is needed until the first record is added.
                return Ok(Default::default());
            }
            return Err(error);
        }
    };
    // Reject directories, symlinks and device files before reading.
    if !metadata.is_file() {
        // A lock is always a repository-owned regular file.
        return Err(io::Error::other(NON_FILE));
    }
    parse_exemptions(BufReader::new(File::open(path)?))
}

/// Borrow all components so duplicate detection needs no path or reason copies.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct DecisionKey<'a> {
    number: u16,
    kind: &'static str,
    path: &'a Path,
}

// boring:reason[50] The parser consumes a reader or borrowed index slice exactly once.
fn parse_exemptions(input: impl io::Read) -> io::Result<Vec<Exemption>> {
    const DUPLICATE: &str = "boring.lock repeats a rule and scope";
    // Decode one homogeneous format before validating the complete snapshot.
    let records = match serde_json::from_reader(input)? {
        // Current locks already contain scoped records.
        ExemptionFile::Records(records) => records,
        // boring:reason[24] Retain all migrated records for validation and preserve their serialized order.
        ExemptionFile::OldRecords(records) => records
            .into_iter()
            .map(migrate)
            .collect::<io::Result<_>>()?,
        // boring:reason[24] Normalize the original one-record format into the same owned result as array files.
        ExemptionFile::Single(record) => vec![migrate(record)?],
    };
    {
        // boring:reason[24] One borrowed key per record detects even nonadjacent duplicates in O(n log n) time.
        let mut seen = BTreeSet::new();
        records.iter().try_for_each(|record| {
            // Check normalized paths before comparing their components.
            validate(record)?;
            let scope = record.scope.parts();
            let key = DecisionKey {
                number: record.number,
                kind: scope.kind,
                path: scope.path,
            };
            // Ambiguous approvals must not depend on which row was listed first.
            if !seen.insert(key) {
                // Reject even identical explanations for a repeated identity.
                return Err(io::Error::other(DUPLICATE));
            }
            Ok(())
        })?;
        // boring:reason[51] The duplicate index must span all rows but can be dropped before transferring the records.
    }
    Ok(records)
}

fn record_exemption(
    root: &Path,
    rule: &Rule,
    // boring:reason[50] The persisted record takes ownership of the selected path.
    scope: ExemptionScope,
    reason: &str,
    // boring:reason[50] Copy the optional borrowed pin into the guarded update without allocating a digest.
    expected: Option<&str>,
) -> io::Result<Vec<Exemption>> {
    const FORBIDDEN: &str = "This rule does not allow exemptions.";
    const FILE_REQUIRED: &str =
        "This rule requires --file with a normalized repository-relative path.";
    const INVALID_SCOPE: &str =
        "This rule requires a repository exemption, or the scope path is not normalized.";
    const MISSING_TEST: &str = "Only an existing test with unverified wiring can be exempted. Use the file path reported by check.";
    // Reject unsupported scopes before touching Git or the lock.
    if !scope.validate(rule.policy) {
        // Tell the caller which policy prevented this write.
        let message = match rule.policy {
            // The rule has no override mechanism.
            ExemptionPolicy::Unavailable => FORBIDDEN,
            // Only the precise diagnostic owner can be approved.
            ExemptionPolicy::FileOnly => FILE_REQUIRED,
            // Either the scope kind or the path failed normalization.
            _ => INVALID_SCOPE,
        };
        return Err(io::Error::other(message));
    }
    let fingerprint = rule.fingerprint(&scope);
    let record = Exemption {
        number: rule.number,
        scope,
        fingerprint,
        inputs: stale::snapshot(rule.number),
        reason: reason.trim().into(),
    };
    validate(&record)?;
    // Database tests require evidence at the actual diagnostic owner.
    if rust::DATABASE_TEST_RULES.contains(&rule.number) {
        // Share the same test wiring check as explain before accepting the approval.
        let review = funcs_for_exemption_queries::database_review(root, &[rule.number])?;
        // Only unresolved wiring for a present test can be waived.
        if !record.eligible(Some(&review)) {
            // Missing tests remain obligations.
            return Err(io::Error::other(MISSING_TEST));
        }
    }
    // Keep the writer guard through atomic replacement, including the fresh read.
    let lock_path = Worktree::git_dir(root)?.join(WRITER_LOCK);
    // A competing creator owns the lock file contents. We need only a handle to lock.
    let guard = match File::create_new(&lock_path) {
        // Retain the newly created file through the guarded merge.
        Ok(file) => file,
        // Only an existing lock permits reopening.
        // Acquire no write access to the existing file.
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => File::open(&lock_path)?,
        // Preserve creation failures unrelated to contention.
        Err(error) => return Err(error),
    };
    guard.lock()?;
    let records = {
        // Another writer may have updated the decision while this process waited.
        let mut records = read_exemptions(root)?;
        // Repeating an identical command must not change the file or its timestamps.
        if !merge_decision(&mut records, record, expected)? {
            // Return the authoritative snapshot without serializing it again.
            return Ok(records);
        }
        records
        // boring:reason[51] Only the guarded merge modifies the newly read snapshot.
    };
    let pending = {
        // A temporary file in the same directory makes the final rename atomic.
        let mut pending = NamedTempFile::new_in(root)?;
        serde_json::to_writer_pretty(&mut pending, &records)?;
        writeln!(pending)?;
        pending
        // boring:reason[51] The JSON encoder and final newline are the only writers.
    };
    pending.as_file().sync_all()?;
    pending
        .persist(root.join(LOCK_FILE))
        .map_err(|error| error.error)?;
    Ok(records)
}

fn merge_decision(
    records: &mut Vec<Exemption>,
    // boring:reason[50] Transfer the checked evidence and reason directly into the chosen record.
    record: Exemption,
    // boring:reason[50] The optional borrowed pin is Copy and must match the record before any mutation.
    expected: Option<&str>,
) -> io::Result<bool> {
    const CONFLICT: &str = "boring.lock already has a different reason for this rule and scope; remove that exemption first";
    const PIN_CHANGED: &str =
        "Fingerprint changed; use boring exempt explain for the selected rule and scope.";
    // A supplied pin applies to initial writes as well as renewals.
    if expected.is_some_and(|value| value != record.fingerprint) {
        // Recompute the pin for the exact scope before retrying.
        return Err(io::Error::other(PIN_CHANGED));
    }
    // A new scope cannot replace a different approval, even for the same rule.
    let Some(existing) = records
        .iter_mut()
        .find(|entry| entry.number == record.number && entry.scope == record.scope)
    else {
        // This is a first decision and no previous pin is required.
        records.push(record);
        return Ok(true);
    };
    // A current approval is immutable until explicitly removed.
    if existing.fingerprint == record.fingerprint {
        // Only an identical reason can make a repeated write idempotent.
        return (existing.reason == record.reason)
            .then_some(false)
            .ok_or_else(|| io::Error::new(io::ErrorKind::AlreadyExists, CONFLICT));
    }
    // Reconfirm an expired decision only with a validated current fingerprint.
    if expected.is_none() {
        // Provide the scope-specific pin without applying it on the caller's behalf.
        return Err(io::Error::other(format!(
            "Stale exemption. Review boring exempt explain for the same rule and scope and supply --fingerprint {} with an explicit --reason for this scope.",
            record.fingerprint
        )));
    }
    *existing = record;
    Ok(true)
}

#[cfg(test)]
mod test_support_for_exemption;

#[cfg(test)]
mod tests_for_merge_decision;

#[cfg(test)]
mod tests_for_parse_exemptions;

#[cfg(test)]
mod tests_for_migrate;

#[cfg(test)]
mod tests_for_validate;

#[cfg(test)]
mod tests_for_read_exemptions;

#[cfg(test)]
mod tests_for_into_scope;

#[cfg(test)]
mod tests_for_select_rule;

#[cfg(test)]
mod tests_for_run_review_workflow;

#[cfg(test)]
mod tests_for_run_exempt;

#[cfg(test)]
mod tests_for_repository_exempt;

#[cfg(test)]
mod tests_for_record_exemption;

#[cfg(test)]
mod tests_for_render_staged;

#[cfg(test)]
mod tests_for_render_worktree_check;

#[cfg(test)]
mod tests_for_render_findings;

#[cfg(test)]
mod tests_for_render_source;

#[cfg(test)]
mod tests_for_current;
#[cfg(test)]
mod tests_for_run_exemption;
