use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Write};
use std::path::{Path, PathBuf};

use boring_linter::git_worktree::{StagedFiles, Worktree};
use boring_linter::{Diagnostic, Severity, rust};
use clap::Args;
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::rules::{
    ExemptionPolicy, ExemptionScope, LEGACY, RULES, Rule, by_code, by_number, is_repo_path,
};
use crate::{Format, render, render_with_rules};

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
    fn into_scope(self) -> ExemptionScope {
        match (self.directory, self.file) {
            (Some(path), _) => ExemptionScope::Directory(path),
            (_, Some(path)) => ExemptionScope::File(path),
            _ => ExemptionScope::Repository,
        }
    }
}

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

#[derive(Args)]
pub(crate) struct ListRulesArgs {
    #[command(flatten)]
    scope: ScopeArgs,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Exemption {
    number: u16,
    scope: ExemptionScope,
    fingerprint: String,
    reason: String,
}

impl Exemption {
    fn eligible(&self, database_tests: Option<&rust::DatabaseTestReview>) -> bool {
        !rust::DATABASE_TEST_RULES.contains(&self.number)
            || database_tests
                .is_some_and(|review| review.allows_exemption(self.number, self.scope.parts().1))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OldExemption {
    rule: String,
    #[serde(default)]
    fingerprint: Option<String>,
    reason: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ExemptionFile {
    Records(Vec<Exemption>),
    OldRecords(Vec<OldExemption>),
    Single(OldExemption),
}

fn select_rule(number: u16) -> io::Result<&'static Rule> {
    by_number(number).ok_or_else(|| {
        io::Error::other(format!(
            "Unknown rule number {number}; see boring-linter rules"
        ))
    })
}

pub(crate) fn run_review_workflow(args: ReviewWorkflowArgs) -> io::Result<bool> {
    let root = Worktree::root()?;
    let rule = select_rule(args.exempt.or(args.rule).unwrap_or(1))?;
    if rule.policy != ExemptionPolicy::RepositoryOnly {
        return Err(io::Error::other(
            "Select a repository workflow rule marked repository_only by boring rules.",
        ));
    }
    let scope = ExemptionScope::Repository;
    let fingerprint = rule.fingerprint(&scope);
    let records = match args.reason {
        Some(reason) => record_exemption(&root, rule, scope, reason, args.fingerprint.as_deref())?,
        None => read_exemptions(&root)?,
    };
    let previous = records
        .iter()
        .find(|entry| entry.number == rule.number && entry.scope == ExemptionScope::Repository);
    let exemption = previous.filter(|entry| entry.fingerprint == fingerprint);
    let unmet = exemption.is_none();
    let finding = Diagnostic {
        rule: rule.code,
        path: Path::new("."),
        line: 1,
        severity: if unmet {
            Severity::Review
        } else {
            Severity::Exempt
        },
        cause: if unmet && previous.is_some() {
            format!(
                "{} The rule changed since its exemption was recorded.",
                rule.title
            )
        } else {
            rule.title.into()
        },
        remedy: rule.requirements,
        exemption_reason: exemption.map(|entry| entry.reason.as_str()),
    };
    render(io::stdout().lock(), args.format, &[finding])?;
    Ok(unmet)
}

pub(crate) fn run_exempt(args: ExemptArgs) -> io::Result<bool> {
    if !args.scope.repository && args.scope.directory.is_none() && args.scope.file.is_none() {
        return Err(io::Error::other(
            "Select --repository, --directory or --file explicitly.",
        ));
    }
    let root = Worktree::root()?;
    let rule = select_rule(args.number)?;
    let scope = args.scope.into_scope();
    record_exemption(&root, rule, scope, args.reason, args.fingerprint.as_deref())?;
    Ok(false)
}

pub(crate) fn list_rules(args: ListRulesArgs) -> io::Result<bool> {
    #[derive(Serialize)]
    struct ListedRule<'a> {
        #[serde(flatten)]
        rule: &'a Rule,
        fingerprint: Option<String>,
    }
    let catalog =
        !args.scope.repository && args.scope.directory.is_none() && args.scope.file.is_none();
    let scope = args.scope.into_scope();
    if !scope.validate(ExemptionPolicy::SourceScoped) {
        return Err(io::Error::other(
            "Use a normalized repository-relative scope path.",
        ));
    }
    let rules: Vec<_> = RULES
        .iter()
        .filter(|rule| catalog || scope.validate(rule.policy))
        .map(|rule| ListedRule {
            rule,
            fingerprint: scope
                .validate(rule.policy)
                .then(|| rule.fingerprint(&scope)),
        })
        .collect();
    let mut output = io::stdout().lock();
    match args.format {
        Format::Json => {
            serde_json::to_writer(&mut output, &rules)?;
            writeln!(output)?;
        }
        Format::Human => {
            for item in rules {
                writeln!(
                    output,
                    "{}  {}  {}  {}",
                    item.rule.number,
                    item.rule.title,
                    item.rule.policy.label(),
                    item.fingerprint
                        .as_deref()
                        .unwrap_or(match item.rule.policy {
                            ExemptionPolicy::FileOnly => "use --file",
                            _ => "-",
                        })
                )?;
                writeln!(output, "    {}", item.rule.requirements)?;
            }
        }
    }
    Ok(false)
}

pub(crate) fn render_source(
    format: Format,
    findings: Vec<Diagnostic<'_>>,
    base: &Path,
    root: Option<&Path>,
) -> io::Result<bool> {
    let records = root.map(read_exemptions).transpose()?.unwrap_or_default();
    render_findings(format, findings, base, root, &records, &[], None)
}

pub(crate) fn render_worktree_check(
    format: Format,
    findings: Vec<Diagnostic<'_>>,
    root: &Path,
    numbers: &[u16],
    database_tests: &rust::DatabaseTestReview,
) -> io::Result<bool> {
    let records = read_exemptions(root)?;
    render_findings(
        format,
        findings,
        root,
        Some(root),
        &records,
        numbers,
        Some(database_tests),
    )
}

pub(crate) fn render_staged(
    format: Format,
    findings: Vec<Diagnostic<'_>>,
    root: &Path,
    index: &StagedFiles,
    numbers: &[u16],
) -> io::Result<bool> {
    let records = index
        .read_regular_file(root, Path::new("boring.lock"))?
        .as_deref()
        .map(parse_exemptions)
        .transpose()?
        .unwrap_or_default();
    render_findings(format, findings, root, Some(root), &records, numbers, None)
}

fn render_findings(
    format: Format,
    findings: Vec<Diagnostic<'_>>,
    base: &Path,
    root: Option<&Path>,
    records: &[Exemption],
    numbers: &[u16],
    database_tests: Option<&rust::DatabaseTestReview>,
) -> io::Result<bool> {
    // Hash each lock entry once, independent of the number of diagnostics.
    let active: Vec<_> = records
        .iter()
        .filter(|entry| {
            by_number(entry.number).is_some_and(|rule| {
                entry.scope.validate(rule.policy)
                    && entry.fingerprint == rule.fingerprint(&entry.scope)
                    && entry.eligible(database_tests)
            })
        })
        .collect();
    let findings: Vec<_> = findings
        .into_iter()
        .map(|finding| apply_exemption(finding, &active, base, root))
        .collect();
    render_with_rules(io::stdout().lock(), format, &findings, numbers)?;
    Ok(findings
        .iter()
        .any(|finding| !matches!(finding.severity, Severity::Exempt)))
}

fn apply_exemption<'a>(
    mut finding: Diagnostic<'a>,
    active: &[&'a Exemption],
    base: &Path,
    root: Option<&Path>,
) -> Diagnostic<'a> {
    let Some(root) = root else { return finding };
    let Some(rule) = by_code(finding.rule) else {
        return finding;
    };
    let path = base.join(finding.path);
    let Ok(relative) = path.strip_prefix(root) else {
        return finding;
    };
    if !(is_repo_path(relative) || (base == root && finding.path == Path::new("."))) {
        return finding;
    }
    let exemption = active
        .iter()
        .filter(|entry| entry.number == rule.number)
        .filter_map(|entry| entry.scope.rank(relative).map(|rank| (rank, entry)))
        .max_by_key(|(rank, _)| *rank);
    if let Some((_, entry)) = exemption {
        finding.severity = Severity::Exempt;
        finding.exemption_reason = Some(&entry.reason);
    }
    finding
}

fn validate(record: &Exemption) -> io::Result<()> {
    let visible_reason = record.reason.chars().any(|character| {
        // Unicode classifies Hangul fillers as letters although they render blank.
        character.is_alphanumeric()
            && !matches!(character, '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}')
    });
    if !visible_reason {
        return Err(io::Error::other(
            "boring.lock requires a reason containing a visible letter or number",
        ));
    }
    if record.number == 0
        || !record.scope.validate(ExemptionPolicy::SourceScoped)
        || record.fingerprint.len() != 64
        || !record
            .fingerprint
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
    {
        return Err(io::Error::other(
            "boring.lock requires a positive rule number, normalized scope and SHA-256 fingerprint",
        ));
    }
    Ok(())
}

fn migrate(record: OldExemption) -> io::Result<Exemption> {
    let Some((_, old, number, new)) = LEGACY.iter().find(|(id, ..)| *id == record.rule) else {
        return Err(io::Error::other(
            "Unknown v0.2.x workflow rule in boring.lock",
        ));
    };
    let fingerprint = match record.fingerprint {
        Some(saved) if &saved == old => (*new).into(),
        Some(saved) => saved,
        None if *number == 1 => (*new).into(),
        None => {
            return Err(io::Error::other(
                "Missing v0.2.1 workflow rule fingerprint in boring.lock",
            ));
        }
    };
    Ok(Exemption {
        number: *number,
        scope: ExemptionScope::Repository,
        fingerprint,
        reason: record.reason,
    })
}

pub(crate) fn repository_exempt(root: &Path, rule: &Rule) -> io::Result<bool> {
    Ok(read_exemptions(root)?.iter().any(|entry| {
        entry.number == rule.number
            && entry.scope == ExemptionScope::Repository
            && entry.fingerprint == rule.fingerprint(&entry.scope)
    }))
}

fn read_exemptions(root: &Path) -> io::Result<Vec<Exemption>> {
    let path = root.join("boring.lock");
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Err(io::Error::other("boring.lock must be a regular file")),
        Err(error) => return Err(error),
    }
    parse_exemptions(BufReader::new(File::open(&path)?))
}

fn parse_exemptions(input: impl io::Read) -> io::Result<Vec<Exemption>> {
    let records = match serde_json::from_reader(input)? {
        ExemptionFile::Records(records) => records,
        ExemptionFile::OldRecords(records) => records
            .into_iter()
            .map(migrate)
            .collect::<io::Result<_>>()?,
        ExemptionFile::Single(record) => vec![migrate(record)?],
    };
    for (index, record) in records.iter().enumerate() {
        validate(record)?;
        if records[..index]
            .iter()
            .any(|earlier| earlier.number == record.number && earlier.scope == record.scope)
        {
            return Err(io::Error::other("boring.lock repeats a rule and scope"));
        }
    }
    Ok(records)
}

fn record_exemption(
    root: &Path,
    rule: &Rule,
    scope: ExemptionScope,
    reason: String,
    expected: Option<&str>,
) -> io::Result<Vec<Exemption>> {
    if !scope.validate(rule.policy) {
        if rule.policy == ExemptionPolicy::Unavailable {
            return Err(io::Error::other("This rule does not allow exemptions."));
        }
        if rule.policy == ExemptionPolicy::FileOnly {
            return Err(io::Error::other(
                "This rule requires --file with a normalized repository-relative path.",
            ));
        }
        return Err(io::Error::other(
            "This rule requires a repository exemption, or the scope path is not normalized.",
        ));
    }
    let fingerprint = rule.fingerprint(&scope);
    if expected.is_some_and(|value| value != fingerprint) {
        return Err(io::Error::other(
            "Fingerprint changed; use boring-linter rules to review the current requirement and scope.",
        ));
    }
    let record = Exemption {
        number: rule.number,
        scope,
        fingerprint,
        reason: reason.trim().into(),
    };
    validate(&record)?;
    if rust::DATABASE_TEST_RULES.contains(&rule.number) {
        let worktree = Worktree::discover_at(root.to_owned(), None)?;
        let review = rust::check_database_tests(&worktree, false, &[rule.number])?;
        if !record.eligible(Some(&review)) {
            return Err(io::Error::other(
                "Only an existing test with unverified wiring can be exempted. Use the file path reported by check.",
            ));
        }
    }
    // Serialize writers in Git metadata before replacing the repository lock atomically.
    let guard = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(Worktree::git_dir(root)?.join("boring-review-workflow.lock"))?;
    guard.lock()?;
    let mut records = read_exemptions(root)?;
    if let Some(existing) = records
        .iter_mut()
        .find(|entry| entry.number == record.number && entry.scope == record.scope)
    {
        if existing.fingerprint == record.fingerprint {
            if existing.reason == record.reason {
                return Ok(records);
            }
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "boring.lock already has a different reason for this rule and scope; remove that exemption first",
            ));
        }
        *existing = record;
    } else {
        records.push(record);
    }
    let mut pending = NamedTempFile::new_in(root)?;
    serde_json::to_writer_pretty(&mut pending, &records)?;
    writeln!(pending)?;
    pending.as_file().sync_all()?;
    pending
        .persist(root.join("boring.lock"))
        .map_err(|error| error.error)?;
    Ok(records)
}
