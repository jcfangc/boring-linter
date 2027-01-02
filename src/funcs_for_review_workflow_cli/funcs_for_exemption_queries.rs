//! theme: exemption_queries
//! Resolve read-only lock evidence for list and explain without creating the writer guard.
use super::{
    Exemption, ExemptionPolicy, ExemptionScope, Format, Rule, Worktree, read_exemptions, rust,
    select_rule,
};
use serde::Serialize;
use std::{
    io::{self, Write},
    path::Path,
};

const EXPLAIN_SCOPE: &str = "Explain requires one target: --repository, --directory or --file.";
const BAD_PATH: &str = "Use a normalized repository-relative scope path.";
const NONE: &str = "No active exemptions in boring.lock for this selection.";
const DENIED: &str = "This policy does not permit an exemption at the selected scope.";
const WIRING: &str =
    "Only a present database test with unresolved wiring can be exempted for this file.";
const LABEL: &str = "Effective";
const STALE: &str = "Stale";

// Borrow only public lock fields. The internal dependency snapshot is never dumped by a query.
#[derive(Serialize)]
struct Decision<'a> {
    number: u16,
    scope: &'a ExemptionScope,
    reason: &'a str,
    fingerprint: &'a str,
}

impl<'a> From<&'a Exemption> for Decision<'a> {
    // boring:reason[94] This borrowed projection has no independent decision. check_scoped_exemptions compares every exposed field across list and explain.
    // boring:reason[95] The projection copies references verbatim. Generated selector cases exercise the decisions before projection.
    fn from(entry: &'a Exemption) -> Self {
        Self {
            number: entry.number,
            scope: &entry.scope,
            reason: &entry.reason,
            fingerprint: &entry.fingerprint,
        }
    }
}

// Requested scope and inherited evidence have separate identities, especially when updating stale entries.
#[derive(Serialize)]
struct Explanation<'a> {
    #[serde(flatten)]
    rule: &'static Rule,
    scope: &'a ExemptionScope,
    can_exempt: bool,
    restriction: Option<&'static str>,
    fingerprint: Option<String>,
    effective: Option<Decision<'a>>,
    stale: Option<Decision<'a>>,
}

// boring:reason[94] The Cargo project inspection needs real Git files. check_database_tests exercises absent, conditional and confirmed tests via the public command.
// boring:reason[95] The finite database fixture matrix varies feature guards and test ownership independently of the Cargo metadata reader.
pub(super) fn database_review(
    root: &Path,
    numbers: &[u16],
) -> io::Result<rust::DatabaseTestReview> {
    let config = crate::check_config::load(root, None, false)?;
    let skip = &config.skip_directories;
    let tree = Worktree::discover_outside(root.to_owned(), None, skip)?;
    rust::DatabaseTestReview::inspect(&tree, false, numbers, skip)
}

impl Exemption {
    // boring:reason[50] Scope filtering borrows a selector and copies only the optional reference.
    fn covers(&self, selector: Option<&ExemptionScope>) -> bool {
        // No filter lists each approval where it was originally made.
        let Some(target) = selector else {
            // The complete inventory includes project reminders and sibling files.
            return true;
        };
        let Some(rule) = super::by_number(self.number) else {
            // An unknown rule cannot discharge an obligation.
            return false;
        };
        // A repository reminder cannot appear as a file-level approval.
        if !target.validate(rule.policy) {
            // The selector must support this rule before inheritance is considered.
            return false;
        }
        // Directories inherit only from broader directories and the repository.
        self.scope == *target
            || !matches!(self.scope, ExemptionScope::File(_))
                && self.scope.rank(target.parts().path).is_some()
    }
}

fn explain<'a>(
    rule: &'static Rule,
    scope: &'a ExemptionScope,
    records: &'a [Exemption],
    // boring:reason[50] The optional reviewer reference is Copy and shared by the entire read.
    db: Option<&rust::DatabaseTestReview>,
) -> Explanation<'a> {
    let supported = scope.validate(rule.policy);
    let needs_test = rust::DATABASE_TEST_RULES.contains(&rule.number);
    let can_exempt = supported
        && (!needs_test
            || db.is_some_and(|review| review.allows_exemption(rule.number, scope.parts().path)));
    // Restrict the operation at the first unsupported boundary.
    let restriction = if !supported {
        // This rule does not support the requested scope.
        Some(DENIED)
    } else if !can_exempt {
        // File-only database rules additionally require unresolved wiring.
        Some(WIRING)
    } else {
        // A supported target can be approved with a new reason.
        None
    };
    // Only a pin stored at this boundary can require exact renewal.
    let exact = records
        .iter()
        .find(|r| r.number == rule.number && r.scope == *scope);
    // Prefer the deepest matching live decision among eligible ancestors.
    let effective = records
        .iter()
        .filter(|r| {
            // A stale approval must not obscure a live parent.
            r.number == rule.number && r.covers(Some(scope)) && r.current() && r.eligible(db)
        })
        .max_by_key(|r| r.scope.parts().path.components().count());
    // The requested pin and the inherited evidence may describe different scopes.
    Explanation {
        rule,
        scope,
        can_exempt,
        restriction,
        fingerprint: can_exempt.then(|| rule.fingerprint(scope)),
        effective: effective.map(Decision::from),
        stale: exact.filter(|entry| !entry.current()).map(Decision::from),
    }
}

impl Decision<'_> {
    // boring:reason[94] The CLI acceptance suite compares human output with actual lock reasons and scopes at the binary boundary.
    // boring:reason[95] The writer presents already resolved fields. The scope-resolution property belongs to explain.
    fn display(&self, out: &mut impl Write, label: &str) -> io::Result<()> {
        let scope = self.scope.parts();
        writeln!(
            out,
            "{label} #{}  {} {}  {:?}  {}",
            self.number,
            scope.kind,
            scope.path.display(),
            self.reason,
            self.fingerprint
        )
    }
}
impl Explanation<'_> {
    // boring:reason[94] The CLI acceptance suite compares human output with actual lock reasons and scopes at the binary boundary.
    // boring:reason[95] The writer presents already resolved fields. The scope-resolution property belongs to explain.
    fn display(&self, out: &mut impl Write) -> io::Result<()> {
        let rule = self.rule;
        let requested = self.scope.parts();
        writeln!(
            out,
            "#{}  {}  {}",
            rule.number,
            rule.title,
            rule.policy.label()
        )?;
        writeln!(out, "{}", rule.requirements)?;
        writeln!(
            out,
            "Requested scope: {} {}",
            requested.kind,
            requested.path.display()
        )?;
        // Show the exact requested digest even when an inherited approval already resolves this path.
        if let Some(pin) = &self.fingerprint {
            // The selector is bound to this scope alone.
            writeln!(out, "Fingerprint: {pin}")?;
        }
        // The policy can prohibit approval without invalidating this read request.
        if let Some(message) = self.restriction {
            // Clarify why this request has no usable fingerprint.
            writeln!(out, "{message}")?;
        }
        // A stale exact decision may coexist with a valid broader fallback.
        if let Some(stale) = &self.stale {
            // Never conflate historical reasons with accepted ones.
            stale.display(out, STALE)?;
        }
        // Only the most specific current decision supplies a reason.
        match &self.effective {
            // Print the approving scope, which can differ from the requested scope.
            Some(row) => row.display(out, LABEL),
            // Keep absence explicit when the rule is merely eligible.
            None => writeln!(out, "{NONE}"),
        }
    }
}

pub(super) fn inspect(
    // boring:reason[50] The optional rule selector is Copy.
    number: Option<u16>,
    // boring:reason[50] Take ownership of the selector originally parsed from the command line.
    selector: Option<ExemptionScope>,
    // boring:reason[50] Format is a Copy enum.
    format: Format,
) -> io::Result<bool> {
    let selected = number.map(select_rule).transpose()?;
    // Validate even a read that happens to resolve to no current reason.
    if selector
        .as_ref()
        .is_some_and(|scope| !scope.validate(ExemptionPolicy::SourceScoped))
    {
        // Ambiguous paths must not yield a usable pin.
        return Err(io::Error::other(BAD_PATH));
    }
    // Missing scope is appropriate only for an unfiltered inventory.
    if selected.is_some() && selector.is_none() {
        // Do not imply a repository approval.
        return Err(io::Error::other(EXPLAIN_SCOPE));
    }
    let root = Worktree::root()?;
    let records = read_exemptions(&root)?;
    // boring:reason[24] At most three distinct database rules require one shared project inspection for this query.
    let database: Vec<_> = rust::DATABASE_TEST_RULES
        .filter(|n| {
            // Skip Cargo entirely for ordinary rules or locks without relevant test files.
            selected.map_or_else(
                || {
                    // Inspect only database obligations with active candidate approvals.
                    records
                        .iter()
                        .any(|e| e.number == *n && e.covers(selector.as_ref()) && e.current())
                },
                |rule| {
                    // Avoid inspecting a database for a rejected scope.
                    rule.number == *n
                        && selector
                            .as_ref()
                            .is_some_and(|scope| scope.validate(rule.policy))
                },
            )
        })
        .collect();
    let review = (!database.is_empty())
        .then(|| database_review(&root, &database))
        .transpose()?;
    let mut out = io::stdout().lock();
    // Return one object for a named rule and an array for an inventory.
    if let Some(rule) = selected {
        // The explicit scope was validated before reading Git.
        let info = explain(rule, selector.as_ref().unwrap(), &records, review.as_ref());
        // Keep presentation separate from the scope resolution above.
        match format {
            // An explanation includes current requirements and effective evidence.
            Format::Human => info.display(&mut out)?,
            // Include null for unavailable pins so automation can distinguish policy from absence.
            Format::Json => serde_json::to_writer(&mut out, &info)?,
        }
    } else {
        // boring:reason[24] Retain only the public fields of the bounded lock inventory until one complete output is ready.
        // Select the winning scope only when a target was requested.
        let rows: Vec<_> = match selector.as_ref() {
            // Materialize one winner per catalog number, matching check precedence.
            // boring:reason[24] Collect at most one winner per compiled rule for one JSON output.
            Some(scope) => super::RULES
                .iter()
                .filter_map(|rule| explain(rule, scope, &records, review.as_ref()).effective)
                .collect(),
            // The unfiltered inventory lists active decisions at their recorded boundaries.
            // boring:reason[24] The unfiltered JSON array has at most one borrowed row per lock entry.
            None => records
                .iter()
                .filter(|e| e.current() && e.eligible(review.as_ref()))
                .map(Decision::from)
                .collect(),
        };
        // Keep an empty scope distinct from listing all theoretically available rules.
        match format {
            // An empty JSON list is a valid result.
            Format::Json => serde_json::to_writer(&mut out, &rows)?,
            // Help a first-time user distinguish no records from a failed query.
            // Explicitly report an empty inventory to interactive callers.
            Format::Human if rows.is_empty() => write!(out, "{NONE}")?,
            // Use one human explanation per active scope.
            Format::Human => {
                // Rows retain the rule number and original reason.
                for row in rows {
                    // The first record already identifies the requested scope kind.
                    row.display(&mut out, LABEL)?;
                }
                return Ok(false);
            }
        }
    }
    writeln!(out)?;
    Ok(false)
    // boring:reason[51] The stdout guard protects the whole selected JSON object or table through the final newline.
}

#[cfg(test)]
mod tests_for_covers;
#[cfg(test)]
mod tests_for_explain;
#[cfg(test)]
mod tests_for_inspect;
