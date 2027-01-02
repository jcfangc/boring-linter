// boring:reason[110] Keep the single snapshot acquisition, worker joins and final status calculation auditable in dispatch order.
//! theme: check_cli
//! Coordinate independent project and source checks against one Git snapshot before rendering.

use crate::funcs_for_native_type_policy::native_type_policy;
use crate::funcs_for_pytest::run_pytest;
use crate::funcs_for_review_workflow_cli::{render_staged, render_worktree_check};
use crate::funcs_for_script_ratio::{SCRIPT_RATIO_NUMBER, check_script_ratio};
use crate::funcs_for_source_scan::{applicable_rules, scan_sources};
use std::fs;
use std::io;
use std::path::PathBuf;

use crate::check_config::load;
use boring_linter::git_worktree::{
    MigrationHistoryReview, StagedFiles, Worktree, check_migration_history,
};
use boring_linter::{Diagnostic, Severity, rust};

use crate::{Format, validate_file};

use crate::database::ScanReport;
use crate::funcs_for_native_type_policy::ProbeResult;
use boring_linter::consts::{RUNNER_NUMBER, SHARED_WRITES_TEST_RULE};

const MAX_PERCENT: u8 = 100;
const INVALID_PERCENT: &str = "max_shell_percent must be between 0 and 100";
const HISTORY: u16 = 80;
const OFFLINE: u16 = 75;
const PYTEST: u16 = 29;
const OWNER: u16 = 27;
const ROLES: u16 = 45;
const RUST_UNIT: u16 = 94;
const RUST_PROPERTIES: u16 = 95;
const DATABASE_PROJECT: &[u16] = &[67, 72, OFFLINE, 76, 79, RUNNER_NUMBER];
const WORKTREE_ONLY: &[u16] = &[
    10,
    11,
    OWNER,
    28,
    PYTEST,
    SCRIPT_RATIO_NUMBER,
    52,
    74,
    106,
    107,
    boring_linter::consts::SINGLE_ENTRY,
];
const PROJECT_RULES: std::ops::RangeInclusive<u16> = 31..=49;
const INVALID_HISTORY: &str =
    "Rule 80 needs the complete repository snapshot. Run without file selectors.";
const INVALID_OFFLINE: &str = "Rule 75 needs the complete worktree. Run without file selectors.";
const NATIVE_PANIC: &str = "native policy worker panicked";
const OWNERSHIP_PANIC: &str = "module ownership worker panicked";
const HISTORY_PANIC: &str = "migration history worker panicked";
const MANIFEST: &str = "Cargo.toml";
const FIRST_LINE: usize = 1;

// Keep ownership failures visible as per-rule findings alongside completed workers.
struct WorktreeResults<'a> {
    source: ScanReport<'a>,
    native: Vec<ProbeResult>,
    ownership: io::Result<Option<Vec<rust::OwnerModuleFinding>>>,
    history: MigrationHistoryReview,
}

fn validate_rule(number: u16, staged: bool, restrict: bool) -> io::Result<()> {
    // Test modules can live outside the selected file or index delta.
    if matches!(number, RUST_UNIT | RUST_PROPERTIES) {
        // Mixing snapshots could let an uncommitted test satisfy a staged function.
        if staged || restrict {
            // Explain both ways a caller may have narrowed discovery.
            return Err(io::Error::other(format!(
                "Rule {number} needs the complete Cargo worktree. Run without --staged or file selectors."
            )));
        }
        return Ok(());
    }
    // Migration history can compare an entire index against a commit.
    if number == HISTORY {
        // A selector could hide a deleted migration.
        if restrict {
            // The index itself remains a supported snapshot.
            return Err(io::Error::other(INVALID_HISTORY));
        }
        return Ok(());
    }
    // Reject incomplete concurrency requests before any project command runs.
    if number == SHARED_WRITES_TEST_RULE && (staged || restrict) {
        // Test coverage depends on the complete set of writers.
        return Err(io::Error::other(format!(
            "Rule {number} needs the complete worktree. Run without --staged or file selectors."
        )));
    }
    // These checks read Cargo targets, companion tests or project settings.
    if rust::DATABASE_TEST_RULES.contains(&number) || DATABASE_PROJECT.contains(&number) {
        // An index delta cannot stand in for project metadata.
        if staged {
            // Name the incompatible rule even in a multi-rule invocation.
            return Err(io::Error::other(format!(
                "Rule {number} needs the database project worktree. Run check without --staged."
            )));
        }
        // A partial source list cannot prove a cache entry is orphaned.
        if number == OFFLINE && restrict {
            // Require all query sources before reporting stale metadata.
            return Err(io::Error::other(INVALID_OFFLINE));
        }
        return Ok(());
    }
    // Project tools and reminders are available only on a worktree.
    if !staged && (WORKTREE_ONLY.contains(&number) || PROJECT_RULES.contains(&number)) {
        // Their runners are independent of the source visitor catalog.
        return Ok(());
    }
    // An unsupported selection must never produce an empty success.
    if !crate::database::RULES.contains(&number)
        && crate::rules::by_number(number).is_none_or(|rule| rule.source_check.is_none())
    {
        // Unknown numbers and incompatible snapshots both prevent dispatch.
        return Err(io::Error::other(format!(
            "Rule {number} is not a built-in source check"
        )));
    }
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "Keep the CLI snapshot flags together with the existing check arguments"
)]
pub(crate) fn run_check(
    // boring:reason[50] Reuse the caller's owned file list when merging configured selectors.
    files: Vec<PathBuf>,
    // boring:reason[50] Consume the optional CLI path once while resolving the selected configuration.
    config: Option<PathBuf>,
    // boring:reason[50] Format is Copy and goes to exactly one renderer.
    format: Format,
    staged: bool,
    patch_only: bool,
    rules: &[u16],
    // boring:reason[50] The optional percentage is Copy and overrides the configured value.
    max_shell_percent: Option<u8>,
    // boring:reason[50] Copy the optional borrowed ref into the selected history worker.
    migration_base: Option<&str>,
) -> io::Result<bool> {
    // Reject CLI-incompatible snapshots before looking up project files.
    rules
        .iter()
        .try_for_each(|&number| validate_rule(number, staged, !files.is_empty()))?;
    let root = Worktree::root()?;
    let loaded = load(&root, config.as_deref(), staged)?;
    let files_from_config_only = files.is_empty() && loaded.files.is_some();
    let restrict = patch_only || !files.is_empty() || loaded.files.is_some();
    let configured_files = loaded.files;
    let config = boring_linter::Config {
        files: None,
        ..loaded
    };
    let files = {
        // Reuse the CLI allocation while consuming the configuration's path list.
        let mut combined = files;
        combined.extend(configured_files.into_iter().flatten());
        combined
        // boring:reason[51] Only the merge needs a mutable vector. Both snapshots borrow the finished list.
    };
    let max_shell_percent = max_shell_percent.or(config.max_shell_percent);
    let limit = max_shell_percent.unwrap_or(crate::funcs_for_script_ratio::DEFAULT_LIMIT);
    // CLI and JSON thresholds have the same inclusive upper bound.
    if limit > MAX_PERCENT {
        // Reject malformed configuration before invoking any tools.
        return Err(io::Error::other(INVALID_PERCENT));
    }
    let patch = patch_only
        .then(|| crate::funcs_for_patch::discover(&root, staged))
        .transpose()?;
    // Explicit selectors and configuration can only narrow the Git delta.
    let selected = (!files.is_empty() || files_from_config_only).then_some(files.as_slice());
    let changed = patch
        .as_ref()
        .filter(|_| selected.is_none())
        // boring:reason[24] Discovery needs a contiguous slice containing at most one selector per changed file.
        .map(|delta| delta.keys().map(|path| root.join(path)).collect::<Vec<_>>());
    let selectors = selected.or(changed.as_deref());
    let migration_history_enabled = !restrict && (rules.is_empty() || rules.contains(&HISTORY));
    // An explicit configuration may turn a whole-project request into a partial one.
    if files_from_config_only {
        // Revalidate only when the effective selection changed.
        rules
            .iter()
            .try_for_each(|&number| validate_rule(number, staged, restrict))?;
    }
    // The index branch never consults worktree contents for selected sources.
    if staged {
        // Read configuration and source blobs from the same Git snapshot.
        let index = StagedFiles::discover_outside(selectors, &config.skip_directories)?;
        // boring:reason[24] Share an ordered path index with all workers and the staged blob reader.
        let paths: Vec<_> = index
            .sources
            .iter()
            .map(|entry| entry.path.as_path())
            .collect();
        let ScanReport {
            mut diagnostics,
            database,
        } = scan_sources(
            &paths,
            rules,
            None,
            |path| {
                // The selected index owns the package facts even during a partial commit.
                Ok(StagedFiles::read_config(&root, path)?.is_some())
            },
            |position| {
                // The original position selects the corresponding staged object ID.
                String::from_utf8(index.read(&index.sources[position])?).map_err(io::Error::other)
            },
        )?;
        // A full index supports history checks even when only changed sources are parsed.
        let history = if migration_history_enabled {
            // Use the index for the proposed migration tree.
            check_migration_history(
                &root,
                &paths,
                true,
                migration_base,
                rules.contains(&HISTORY),
                &config.skip_directories,
            )?
        } else {
            // Partial file selections carry no migration history evidence.
            MigrationHistoryReview::default()
        };
        let mut numbers = applicable_rules(&paths, rules, &database);
        // A project without migrations needs no default history status.
        if history.applicable {
            // Keep history findings attached to their own rule.
            numbers.push(HISTORY);
            diagnostics.extend(history.diagnostics());
        }
        numbers.sort_unstable();
        // Drop findings outside the selected hunks before resolving exemptions.
        if let Some(delta) = &patch {
            // Diagnostics use repository-relative paths in both snapshots.
            diagnostics.retain(|item| {
                // The index owns the post-image line numbers.
                delta
                    .get(item.path)
                    .is_some_and(|ranges| ranges.iter().any(|range| range.contains(&item.line)))
            });
        }
        diagnostics.sort_by(|a, b| {
            // Keep source and project findings in the same path, line and rule order.
            a.path
                .cmp(b.path)
                .then_with(|| a.line.cmp(&b.line))
                .then_with(|| a.rule.cmp(b.rule))
        });
        render_staged(
            format,
            diagnostics,
            &root,
            |path| index.read_regular_file(&root, path),
            &numbers,
        )
        // boring:reason[51] Index diagnostics and numbers require history evidence until the staged report is emitted.
    } else {
        // Worktree checks can consult project tools and files outside the source list.
        let mut worktree = Worktree::discover_outside(root, selectors, &config.skip_directories)?;
        // Narrow explicit file lists before parsing.
        if let Some(delta) = &patch {
            // A clean file cannot contribute a patch finding.
            worktree.sources.retain(|path| delta.contains_key(path));
        }
        // boring:reason[24] Share one borrowed path slice across all workers without copying path data.
        let paths: Vec<_> = worktree.sources.iter().map(PathBuf::as_path).collect();
        // Executing user tests requires an explicit selection and a valid request.
        if rules.contains(&PYTEST) {
            // Abort on test failure before issuing any lint report.
            run_pytest(&worktree.root)?;
        }
        let rust_project = rust::can_check_owner_modules(&worktree.root, &paths);
        let crate::rust_selection::Selection {
            check_ownership,
            check_roles,
            shared_rules,
            function_tests,
        } = crate::rust_selection::select(rules, rust_project, restrict);
        let WorktreeResults {
            source:
                ScanReport {
                    mut diagnostics,
                    database,
                },
            native,
            ownership,
            history,
        } = std::thread::scope(|scope| {
            // Start independent project checks before parsing source files.
            let history = scope.spawn(|| {
                // Omit historical comparison for a partial source list.
                if migration_history_enabled {
                    // Resolve the comparison base against worktree contents.
                    check_migration_history(
                        &worktree.root,
                        &paths,
                        false,
                        migration_base,
                        rules.contains(&HISTORY),
                        &config.skip_directories,
                    )
                } else {
                    // No historical evidence was requested.
                    Ok(MigrationHistoryReview::default())
                }
            });
            let ownership = (check_ownership || !shared_rules.is_empty()).then(|| {
                // Share one analyzer session among all selected ownership checks.
                scope.spawn(|| {
                    // Keep the explicit owner flag separate from shared-item rules.
                    rust::check_owner_modules(
                        &worktree.root,
                        &paths,
                        check_ownership,
                        &shared_rules,
                    )
                })
            });
            let probe = scope.spawn(|| native_type_policy(&worktree.root, &paths, rules));
            let source = scan_sources(
                &paths,
                rules,
                (!restrict).then_some(worktree.root.as_path()),
                |manifest| {
                    // Only a regular worktree manifest establishes a package boundary.
                    Ok(worktree
                        .root
                        .join(manifest)
                        .symlink_metadata()
                        .is_ok_and(|meta| meta.is_file()))
                },
                |position| {
                    // Validate path encoding and file kind before opening each source.
                    let full_path = worktree.root.join(paths[position]);
                    validate_file(&full_path)?;
                    fs::read_to_string(full_path)
                },
            )?;
            Ok::<_, io::Error>(WorktreeResults {
                source,
                native: probe.join().map_err(|_| io::Error::other(NATIVE_PANIC))??,
                ownership: ownership
                    .map(|worker| {
                        // Distinguish worker failure from a regular analyzer diagnostic.
                        worker
                            .join()
                            .map_err(|_| io::Error::other(OWNERSHIP_PANIC))?
                    })
                    .transpose(),
                history: history
                    .join()
                    .map_err(|_| io::Error::other(HISTORY_PANIC))??,
            })
        })?;
        let mut numbers = applicable_rules(&paths, rules, &database);
        // History is applicable only with evidence or an explicit request.
        if history.applicable {
            // Include deleted files even if source discovery no longer sees them.
            numbers.push(HISTORY);
            diagnostics.extend(history.diagnostics());
        }
        // Each native probe reports its rule even when the negative control passes.
        for result in native {
            // Keep the status and optional failure together.
            numbers.push(result.number);
            diagnostics.extend(result.finding);
        }
        // Shared-item checks can run without owner-module checks.
        if check_ownership {
            // Only report ownership when it was selected.
            numbers.push(OWNER);
        }
        numbers.extend(&shared_rules);
        // A failed analyzer cannot certify any of its consumers.
        let mut ownership = match ownership {
            // No requested analyzer work yields no ownership findings.
            Ok(ownership) => ownership.unwrap_or_default(),
            // A single analyzer failure needs a diagnostic for each affected rule.
            // boring:reason[24] Retain at most one manifest finding per selected ownership rule for rendering.
            Err(error) => std::iter::once(OWNER)
                .filter(|_| check_ownership)
                .chain(shared_rules.iter().copied())
                .map(|number| rust::OwnerModuleFinding {
                    rule: crate::rules::by_number(number).unwrap().code,
                    path: PathBuf::from(MANIFEST),
                    line: FIRST_LINE,
                    cause: format!("Cannot verify Rust crate layout: {error}"),
                })
                .collect(),
        };
        // Role checks inspect workspace membership independently of the analyzer.
        if check_roles {
            // Record the role check even for a single compliant member.
            numbers.push(ROLES);
            ownership.extend(rust::check_workspace_roles(&worktree.root)?);
        }
        // Both obligations use the same module graph and independent exemptions.
        if !function_tests.is_empty() {
            // Collect both test obligations from the same Cargo graph.
            ownership.extend(rust::check_function_tests(&worktree, &function_tests)?);
            numbers.extend(function_tests);
        }
        let database_tests = crate::database_selection::review(
            &worktree,
            restrict,
            rules,
            &config.skip_directories,
        )?;
        // Runner configuration matters only for a SQLx project.
        if crate::runner_check::enabled(database_tests.sqlx_dependency, rules) {
            // Report the runner rule even when all templates match.
            numbers.push(RUNNER_NUMBER);
            diagnostics.extend(crate::runner_check::check(&worktree.root)?);
        }
        numbers.extend(&database_tests.enabled);
        diagnostics.extend(
            ownership
                .iter()
                .chain(&database_tests.findings)
                .map(|finding| Diagnostic {
                    rule: finding.rule,
                    path: &finding.path,
                    line: finding.line,
                    severity: Severity::Review,
                    cause: finding.cause.clone(),
                    remedy: crate::rules::by_code(finding.rule).unwrap().requirements,
                    exemption_reason: None,
                }),
        );
        // Repository reminders have independent applicability and approval scopes.
        for number in crate::check_reminders::enabled(
            &worktree,
            &paths,
            rules,
            restrict,
            rust_project,
            &database,
            &database_tests,
        ) {
            // Include accepted reminders in the status list too.
            numbers.push(number);
            diagnostics.push(crate::check_reminders::finding(number));
        }
        // Pytest has already succeeded if execution reached this point.
        if rules.contains(&PYTEST) {
            // Count an explicitly requested test run once.
            numbers.push(PYTEST);
        }
        // A partial check counts all tracked scripts only with an explicit ratio request.
        if rules.contains(&SCRIPT_RATIO_NUMBER)
            || rules.is_empty() && (!restrict || max_shell_percent.is_some())
        {
            // Compare shares using the effective configuration threshold.
            let crate::funcs_for_script_ratio::RatioReview {
                applicable,
                finding,
            } = check_script_ratio(&worktree.root, limit, &config)?;
            // An explicit selection still reports success for an empty script set.
            if applicable || rules.contains(&SCRIPT_RATIO_NUMBER) {
                // An implicit empty script set has no ratio to display.
                numbers.push(SCRIPT_RATIO_NUMBER);
            }
            diagnostics.extend(finding);
        }
        let reuse = crate::check_scripts::discover(&worktree.root, restrict, rules, &config)?;
        crate::check_scripts::check(
            &worktree.root,
            &paths,
            restrict,
            rules,
            reuse.as_ref(),
            &mut numbers,
            &mut diagnostics,
        )?;
        numbers.sort_unstable();
        // Drop findings outside the selected hunks before resolving exemptions.
        if let Some(delta) = &patch {
            // Diagnostics use repository-relative paths in both snapshots.
            diagnostics.retain(|item| {
                // Use worktree coordinates for the final report.
                delta
                    .get(item.path)
                    .is_some_and(|ranges| ranges.iter().any(|range| range.contains(&item.line)))
            });
        }
        diagnostics.sort_by(|a, b| {
            // Keep source and project findings in the same path, line and rule order.
            a.path
                .cmp(b.path)
                .then_with(|| a.line.cmp(&b.line))
                .then_with(|| a.rule.cmp(b.rule))
        });
        render_worktree_check(
            format,
            diagnostics,
            &worktree.root,
            &numbers,
            &database_tests,
        )
        // boring:reason[51] Project diagnostics borrow paths from joined results through the final render.
    }
}

#[cfg(test)]
mod tests_for_run_check;
#[cfg(test)]
mod tests_for_validate_rule;
