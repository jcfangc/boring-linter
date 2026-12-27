//! Scope matching and precedence affect every exemption.
use super::{Diagnostic, Exemption, Path, Severity, by_code, is_repo_path, rust};

const REPOSITORY: &str = ".";

impl Exemption {
    // boring:reason[50] The optional review reference implements Copy and borrows the existing evidence.
    pub(super) fn eligible(&self, database_tests: Option<&rust::DatabaseTestReview>) -> bool {
        !rust::DATABASE_TEST_RULES.contains(&self.number)
            || database_tests
                .is_some_and(|review| review.allows_exemption(self.number, self.scope.parts().path))
    }
}

pub(super) fn apply_exemption<'a>(
    // boring:reason[50] Consume the diagnostic to return its owned cause unchanged without copying it.
    finding: Diagnostic<'a>,
    active: &[&'a Exemption],
    base: &Path,
    // boring:reason[50] An optional reference to the project root is Copy.
    root: Option<&Path>,
) -> Diagnostic<'a> {
    // Lock paths are meaningful only within a known repository.
    let Some(root) = root else {
        // A standalone scan cannot establish scope ownership.
        return finding;
    };
    // External tool diagnostics may have no catalog number.
    let Some(rule) = by_code(finding.rule) else {
        // Unknown codes cannot be covered by a numbered approval.
        return finding;
    };
    let path = base.join(finding.path);
    // Translate a finding from its scan base into lock coordinates.
    let Ok(relative) = path.strip_prefix(root) else {
        // Another project owns paths outside this checkout.
        return finding;
    };
    // Only repository reminders may resolve to the root itself.
    if !(is_repo_path(relative) || (base == root && finding.path == Path::new(REPOSITORY))) {
        // Reject unresolved traversal even when a repository approval exists.
        return finding;
    }
    let exemption = active
        .iter()
        .filter(|entry| entry.number == rule.number)
        .max_by_key(|entry| entry.scope.rank(relative))
        .filter(|entry| entry.scope.rank(relative).is_some());
    // A nonempty candidate list may still contain no matching paths.
    let Some(entry) = exemption else {
        // Keep both the original severity and the diagnostic evidence.
        return finding;
    };
    Diagnostic {
        severity: Severity::Exempt,
        exemption_reason: Some(&entry.reason),
        ..finding
    }
}

#[cfg(test)]
mod test_support_for_exemption_policy;
#[cfg(test)]
mod tests_for_apply_exemption;
#[cfg(test)]
mod tests_for_eligible;
