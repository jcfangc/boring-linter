use crate::funcs_for_native_type_policy::native_type_policy;
use crate::funcs_for_pytest::run_pytest;
use crate::funcs_for_review_workflow_cli::{render_staged, render_worktree_check};
use crate::funcs_for_script_probes::{RUFF_PROBES, probe_script_policy};
use crate::funcs_for_script_ratio::{SCRIPT_RATIO_NUMBER, check_script_ratio};
use crate::funcs_for_script_reuse::script_calls;
use crate::funcs_for_source_scan::{applicable_rules, scan_sources};
use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

use boring_linter::git_worktree::{
    MigrationHistoryReview, StagedFiles, Worktree, check_migration_history,
};
use boring_linter::{Config, Diagnostic, Severity, python, rust};

use crate::{Format, human_path, validate_file};

pub(crate) fn run_check(
    mut files: Vec<PathBuf>,
    config: Option<PathBuf>,
    format: Format,
    staged: bool,
    rules: &[u16],
    mut max_shell_percent: Option<u8>,
    migration_base: Option<&str>,
) -> io::Result<bool> {
    let mut restrict = !files.is_empty();
    if let Some(path) = config {
        let config: Config = serde_json::from_reader(BufReader::new(File::open(&path)?))
            .map_err(|error| io::Error::other(format!("{}: {error}", human_path(&path))))?;
        let base = path.parent().unwrap_or(Path::new(""));
        if let Some(configured) = config.files {
            restrict = true;
            files.extend(configured.into_iter().map(|file| base.join(file)));
        }
        max_shell_percent = max_shell_percent.or(config.max_shell_percent);
    }
    let limit = max_shell_percent.unwrap_or(50);
    if limit > 100 {
        return Err(io::Error::other(
            "max_shell_percent must be between 0 and 100",
        ));
    }
    let selectors = restrict.then_some(files.as_slice());
    let migration_history_enabled = !restrict && (rules.is_empty() || rules.contains(&80));
    for &number in rules {
        // Test modules can live outside the selected file or index delta.
        if matches!(number, 94 | 95) {
            // Mixing snapshots could make an uncommitted test satisfy a staged function.
            if staged || restrict {
                return Err(io::Error::other(format!(
                    "Rule {number} needs the complete Cargo worktree. Run without --staged or file selectors."
                )));
            }
            continue;
        }
        if number == 80 {
            if restrict {
                return Err(io::Error::other(
                    "Rule 80 needs the complete repository snapshot. Run without file selectors.",
                ));
            }
            continue;
        }
        if rust::DATABASE_TEST_RULES.contains(&number)
            || matches!(number, 67 | 72 | 75 | 76 | 79 | 97)
        {
            if staged {
                return Err(io::Error::other(format!(
                    "Rule {number} needs the database project worktree. Run check without --staged."
                )));
            }
            if number == 75 && restrict {
                return Err(io::Error::other(
                    "Rule 75 needs the complete worktree. Run without file selectors.",
                ));
            }
            continue;
        }
        if matches!(
            number,
            10 | 11 | 27 | 28 | 29 | SCRIPT_RATIO_NUMBER | 31..=49 | 52 | 74
        ) && !staged
        {
            continue;
        }
        if !crate::database::RULES.contains(&number)
            && crate::rules::by_number(number).is_none_or(|rule| rule.source_check.is_none())
        {
            return Err(io::Error::other(format!(
                "Rule {number} is not a built-in source check"
            )));
        }
    }
    if staged {
        let index = StagedFiles::discover(selectors)?;
        let root = Worktree::root()?;
        let paths: Vec<_> = index
            .sources
            .iter()
            .map(|entry| entry.path.as_path())
            .collect();
        let (mut diagnostics, database) = scan_sources(&paths, rules, None, |position| {
            String::from_utf8(index.read(&index.sources[position])?).map_err(io::Error::other)
        })?;
        let history = if migration_history_enabled {
            check_migration_history(&root, &paths, true, migration_base, rules.contains(&80))?
        } else {
            MigrationHistoryReview::default()
        };
        let mut numbers = applicable_rules(&paths, rules, &database);
        if history.applicable {
            numbers.push(80);
            diagnostics.extend(history.diagnostics());
        }
        diagnostics.sort_by(|a, b| (a.path, a.line, a.rule).cmp(&(b.path, b.line, b.rule)));
        render_staged(format, diagnostics, &root, &index, &numbers)
    } else {
        let worktree = Worktree::discover(selectors)?;
        let paths: Vec<_> = worktree.sources.iter().map(PathBuf::as_path).collect();
        if rules.contains(&29) {
            run_pytest(&worktree.root)?;
        }
        let review_properties = rules.contains(&28)
            || (rules.is_empty()
                && worktree.root.join("pyproject.toml").is_file()
                && paths
                    .iter()
                    .any(|path| path.extension().is_some_and(|extension| extension == "py")));
        let rust_project = rust::can_check_owner_modules(&worktree.root, &paths);
        let check_ownership = rules.contains(&27) || rules.is_empty() && rust_project;
        let check_roles = rules.contains(&45) || rules.is_empty() && rust_project;
        let shared_rules: Vec<_> = (46..=48)
            .filter(|number| rules.contains(number) || rules.is_empty() && rust_project)
            .collect();
        let (mut diagnostics, database, native, ownership, history) =
            std::thread::scope(|scope| {
                let history = scope.spawn(|| {
                    if migration_history_enabled {
                        check_migration_history(
                            &worktree.root,
                            &paths,
                            false,
                            migration_base,
                            rules.contains(&80),
                        )
                    } else {
                        Ok(MigrationHistoryReview::default())
                    }
                });
                let ownership = (check_ownership || !shared_rules.is_empty()).then(|| {
                    scope.spawn(|| {
                        rust::check_owner_modules(
                            &worktree.root,
                            &paths,
                            check_ownership,
                            &shared_rules,
                        )
                    })
                });
                let probe = scope.spawn(|| native_type_policy(&worktree.root, &paths, rules));
                let (diagnostics, database) = scan_sources(
                    &paths,
                    rules,
                    (!restrict).then_some(worktree.root.as_path()),
                    |position| {
                        let full_path = worktree.root.join(paths[position]);
                        validate_file(&full_path)?;
                        fs::read_to_string(full_path)
                    },
                )?;
                Ok::<_, io::Error>((
                    diagnostics,
                    database,
                    probe
                        .join()
                        .map_err(|_| io::Error::other("native policy worker panicked"))?,
                    ownership
                        .map(|worker| {
                            worker
                                .join()
                                .map_err(|_| io::Error::other("module ownership worker panicked"))?
                        })
                        .transpose(),
                    history
                        .join()
                        .map_err(|_| io::Error::other("migration history worker panicked"))??,
                ))
            })?;
        let mut numbers = applicable_rules(&paths, rules, &database);
        if history.applicable {
            numbers.push(80);
            diagnostics.extend(history.diagnostics());
        }
        for (number, finding) in native {
            numbers.push(number);
            diagnostics.extend(finding);
        }
        if check_ownership {
            numbers.push(27);
        }
        numbers.extend(&shared_rules);
        let mut ownership = match ownership {
            Ok(ownership) => ownership.unwrap_or_default(),
            Err(error) => std::iter::once(27)
                .filter(|_| check_ownership)
                .chain(shared_rules.iter().copied())
                .map(|number| rust::OwnerModuleFinding {
                    rule: crate::rules::by_number(number).unwrap().code,
                    path: PathBuf::from("Cargo.toml"),
                    line: 1,
                    cause: format!("Cannot verify Rust crate layout: {error}"),
                })
                .collect(),
        };
        if check_roles {
            numbers.push(45);
            ownership.extend(rust::check_workspace_roles(&worktree.root)?);
        }
        let function_tests: Vec<_> = [94, 95]
            .into_iter()
            .filter(|number| {
                rules.contains(number) || rules.is_empty() && !restrict && rust_project
            })
            .collect();
        // Both obligations use the same module graph and independent exemptions.
        if !function_tests.is_empty() {
            ownership.extend(rust::check_function_tests(&worktree, &function_tests)?);
            numbers.extend(function_tests);
        }
        let database_tests = if rules.is_empty()
            || rules
                .iter()
                .any(|n| rust::DATABASE_TEST_RULES.contains(n) || matches!(*n, 72 | 76 | 79 | 97))
        {
            rust::check_database_tests(&worktree, restrict, rules)?
        } else {
            rust::DatabaseTestReview::default()
        };
        // Runner checks only inspect local files. Initialization is an explicit command.
        if database_tests.sqlx_dependency && (rules.is_empty() || rules.contains(&97)) {
            numbers.push(97);
            diagnostics.extend(crate::funcs_for_init::check(&worktree.root)?);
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
        let review_test_placement = rules.contains(&44) || (rules.is_empty() && check_ownership);
        let review_rust_properties = rules.contains(&49) || (rules.is_empty() && rust_project);
        let review_rust_streaming = rules.contains(&52) || (rules.is_empty() && rust_project);
        // A call-site reason never settles the project's testing and deployment responsibilities.
        let review_database_isolation = rules.contains(&67)
            || (rules.is_empty()
                && (database.sql || database.sqlx || !database_tests.enabled.is_empty()));
        for (number, enabled) in [
            (28, review_properties),
            (44, review_test_placement),
            (49, review_rust_properties),
            (52, review_rust_streaming),
            (67, review_database_isolation),
            (
                72,
                database_tests.sqlx_dependency && (rules.is_empty() || rules.contains(&72)),
            ),
            (74, rules.contains(&74) || (rules.is_empty() && !restrict)),
            (
                76,
                database_tests.sqlx_dependency && (rules.is_empty() || rules.contains(&76)),
            ),
            (
                79,
                database_tests.sqlx_migrations && (rules.is_empty() || rules.contains(&79)),
            ),
        ] {
            if !enabled {
                continue;
            }
            let rule = crate::rules::by_number(number).unwrap();
            numbers.push(rule.number);
            diagnostics.push(Diagnostic {
                rule: rule.code,
                path: Path::new("."),
                line: 1,
                severity: Severity::Review,
                cause: rule.title.into(),
                remedy: rule.requirements,
                exemption_reason: None,
            });
        }
        if rules.contains(&29) {
            numbers.push(29);
        }
        if rules.contains(&SCRIPT_RATIO_NUMBER)
            || rules.is_empty() && (!restrict || max_shell_percent.is_some())
        {
            let (applicable, finding) = check_script_ratio(&worktree.root, limit)?;
            if applicable || rules.contains(&SCRIPT_RATIO_NUMBER) {
                numbers.push(SCRIPT_RATIO_NUMBER);
            }
            diagnostics.extend(finding);
        }
        let discover_scripts = !restrict
            && (rules.is_empty() || rules.iter().any(|rule| matches!(rule, 31 | 34..=43)));
        let reuse = if discover_scripts || rules.contains(&32) || rules.contains(&33) {
            Some(script_calls(&worktree.root)?)
        } else {
            None
        };
        if let Some((ci, hook)) = &reuse {
            for (number, primary, other, cause) in [
                (
                    32,
                    ci,
                    hook,
                    "Found a call in CI. No resolvable call found in pre-commit.",
                ),
                (
                    33,
                    hook,
                    ci,
                    "Found a call in pre-commit. No resolvable call found in CI.",
                ),
            ] {
                if rules.contains(&number)
                    || rules.is_empty() && !(ci.is_empty() && hook.is_empty())
                {
                    numbers.push(number);
                    let rule = crate::rules::by_number(number).unwrap();
                    diagnostics.extend(primary.difference(other).map(|path| Diagnostic {
                        rule: rule.code,
                        path,
                        line: 1,
                        severity: Severity::Review,
                        cause: cause.into(),
                        remedy: rule.requirements,
                        exemption_reason: None,
                    }));
                }
            }
        }
        let explicitly_selected_scripts =
            restrict && rules.iter().any(|rule| matches!(rule, 31 | 34..=43));
        let scripts: Vec<_> = paths
            .iter()
            .copied()
            .filter(|path| {
                path.extension().is_some_and(|ext| ext == "py")
                    && (explicitly_selected_scripts
                        || path.starts_with("scripts")
                        || reuse
                            .as_ref()
                            .is_some_and(|(ci, hook)| ci.contains(*path) || hook.contains(*path)))
            })
            .collect();
        if rules.contains(&31) || rules.is_empty() && !scripts.is_empty() {
            numbers.push(31);
            for path in &scripts {
                let source = fs::read_to_string(worktree.root.join(path))?;
                diagnostics.extend(
                    python::review_variable_annotations(path, &source)
                        .map_err(|error| io::Error::other(format!("{path:?}: {error}")))?,
                );
            }
        }
        let probes: Vec<_> = RUFF_PROBES
            .iter()
            .map(|(number, _)| *number)
            .filter(|number| rules.contains(number) || rules.is_empty() && !scripts.is_empty())
            .collect();
        if !probes.is_empty() {
            for path in scripts {
                diagnostics.extend(probe_script_policy(&worktree.root, path, &probes)?);
            }
            numbers.extend(probes);
        }
        numbers.sort_unstable();
        diagnostics.sort_by(|a, b| (a.path, a.line, a.rule).cmp(&(b.path, b.line, b.rule)));
        render_worktree_check(
            format,
            diagnostics,
            &worktree.root,
            &numbers,
            &database_tests,
        )
    }
}
