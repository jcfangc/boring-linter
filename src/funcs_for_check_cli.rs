use crate::funcs_for_review_workflow_cli::{render_staged, render_worktree_check};
use crate::funcs_for_script_probes::{RUFF_PROBES, probe_script_policy};
use crate::funcs_for_script_ratio::{SCRIPT_RATIO_NUMBER, check_script_ratio};
use crate::funcs_for_script_reuse::script_calls;
use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};
use std::process::Command;

use boring_linter::general::{IntentBoundaries, SourceReview};
use boring_linter::git_worktree::{StagedFiles, Worktree};
use boring_linter::{Config, Diagnostic, Severity, python, rust};

use crate::{Format, human_path, validate_file};

pub(crate) fn run_check(
    mut files: Vec<PathBuf>,
    config: Option<PathBuf>,
    format: Format,
    staged: bool,
    rules: &[u16],
    mut max_shell_percent: Option<u8>,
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
    for &number in rules {
        if rust::DATABASE_TEST_RULES.contains(&number) || number == 67 {
            if staged {
                return Err(io::Error::other(format!(
                    "Rule {number} needs the database project worktree. Run check without --staged."
                )));
            }
            continue;
        }
        if matches!(
            number,
            10 | 11 | 27 | 28 | 29 | SCRIPT_RATIO_NUMBER | 31..=49 | 52
        ) && !staged
        {
            continue;
        }
        if !crate::database::RULES.contains(&number)
            && !CHECKS.iter().any(|check| check.rules.contains(&number))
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
        let (diagnostics, database) = scan_sources(&paths, rules, |position| {
            String::from_utf8(index.read(&index.sources[position])?).map_err(io::Error::other)
        })?;
        render_staged(
            format,
            diagnostics,
            &root,
            &index,
            &applicable_rules(&paths, rules, database.sql),
        )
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
        let (mut diagnostics, database, native, ownership) = std::thread::scope(|scope| {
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
            let (diagnostics, database) = scan_sources(&paths, rules, |position| {
                let full_path = worktree.root.join(paths[position]);
                validate_file(&full_path)?;
                fs::read_to_string(full_path)
            })?;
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
            ))
        })?;
        let mut numbers = applicable_rules(&paths, rules, database.sql);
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
        let database_tests =
            if rules.is_empty() || rules.iter().any(|n| rust::DATABASE_TEST_RULES.contains(n)) {
                rust::check_database_tests(&worktree, restrict, rules)?
            } else {
                rust::DatabaseTestReview::default()
            };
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

fn run_pytest(root: &Path) -> io::Result<()> {
    let output = Command::new("python3")
        .current_dir(root)
        .args(["-m", "pytest"])
        .output()
        .map_err(|error| io::Error::other(format!("Could not start python3 -m pytest: {error}")))?;
    if output.status.success() {
        return Ok(());
    }
    Err(io::Error::other(format!(
        "python3 -m pytest failed ({}):\n{}{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    )))
}

const NATIVE_POLICY_PROBE: &str = include_str!("../scripts/check_native_policy.py");

fn native_type_policy(
    root: &Path,
    paths: &[&Path],
    rules: &[u16],
) -> Vec<(u16, Option<Diagnostic<'static>>)> {
    let rust_config = ["Cargo.toml"]
        .into_iter()
        .find(|name| root.join(name).is_file());
    let python_config = [".ruff.toml", "ruff.toml", "pyproject.toml"]
        .into_iter()
        .find(|name| root.join(name).is_file());
    [
        (
            10,
            "rs",
            "rust",
            rust_config,
            "RUST_ANY_TYPE",
            "Enable Clippy disallowed_types for core::any::Any.",
        ),
        (
            11,
            "py",
            "python",
            python_config,
            "PYTHON_ANY_TYPE",
            "Enable Ruff ANN401.",
        ),
    ]
    .into_iter()
    .filter(|(number, extension, _, config, _, _)| {
        rules.contains(number)
            || (rules.is_empty()
                && config.is_some()
                && paths
                    .iter()
                    .any(|path| path.extension().is_some_and(|ext| ext == *extension)))
    })
    .map(|(number, _, language, config, rule, remedy)| {
        let mut command = Command::new("python3");
        command
            .current_dir(root)
            .args(["-c", NATIVE_POLICY_PROBE, "--any-only", language]);
        if let Some(ruff) = std::env::var_os("BORING_LINTER_CHECK_RUFF") {
            command.arg("--ruff").arg(ruff);
        }
        let cause = match command.output() {
            Ok(output) if output.status.success() => None,
            Ok(output) => Some(String::from_utf8_lossy(&output.stderr).trim().to_owned()),
            Err(error) => Some(format!("Cannot start native policy probe: {error}")),
        };
        (
            number,
            cause.map(|cause| Diagnostic {
                rule,
                path: Path::new(config.unwrap_or(".")),
                line: 1,
                severity: Severity::Review,
                cause: cause
                    .lines()
                    .last()
                    .unwrap_or("Native policy probe failed.")
                    .to_owned(),
                remedy,
                exemption_reason: None,
            }),
        )
    })
    .collect()
}

type Scan = for<'a> fn(&'a Path, &str) -> io::Result<Vec<Diagnostic<'a>>>;

struct Check {
    rules: &'static [u16],
    rust: Option<Scan>,
    python: Option<Scan>,
}

const CHECKS: &[Check] = &[
    Check {
        rules: &[5, 7],
        rust: Some(|path, source| {
            rust::review_string_matches(path, source, 3).map_err(io::Error::other)
        }),
        python: Some(|path, source| {
            python::review_string_matches(path, source, 3).map_err(io::Error::other)
        }),
    },
    Check {
        rules: &[6],
        rust: Some(|path, source| crate::funcs_for_nesting_cli::source_nesting(path, source, 2)),
        python: Some(|path, source| crate::funcs_for_nesting_cli::source_nesting(path, source, 2)),
    },
    Check {
        rules: &[8, 9],
        rust: Some(|path, source| {
            rust::check_result_tuples(path, source).map_err(io::Error::other)
        }),
        python: Some(|path, source| {
            python::check_result_tuples(path, source).map_err(io::Error::other)
        }),
    },
    Check {
        rules: &[12, 13, 14],
        rust: Some(rust::check_type_layout),
        python: None,
    },
    Check {
        rules: &[64],
        rust: Some(rust::check_module_paths),
        python: None,
    },
    Check {
        rules: &[68, 69],
        rust: Some(|path, source| {
            rust::review_thin_wrappers(path, source).map_err(io::Error::other)
        }),
        python: None,
    },
    Check {
        rules: &[16, 65, 66],
        rust: Some(|path, source| {
            rust::review_sqlx_queries(path, source).map_err(io::Error::other)
        }),
        python: None,
    },
    Check {
        rules: &[17, 18],
        rust: Some(|path, source| {
            rust::check_intent_comments(path, source, &intent_boundaries(true))
                .map_err(io::Error::other)
        }),
        python: Some(|path, source| {
            python::check_intent_comments(path, source, &intent_boundaries(false))
                .map_err(io::Error::other)
        }),
    },
    Check {
        rules: &[22, 23],
        rust: Some(|path, source| rust::review_literals(path, source).map_err(io::Error::other)),
        python: Some(|path, source| {
            python::review_literals(path, source).map_err(io::Error::other)
        }),
    },
    Check {
        rules: &[24, 25],
        rust: Some(|path, source| {
            rust::review_source(path, source, SourceReview::Loops).map_err(io::Error::other)
        }),
        python: Some(|path, source| {
            python::review_source(path, source, SourceReview::Loops).map_err(io::Error::other)
        }),
    },
    Check {
        rules: &[26],
        rust: Some(|path, source| {
            rust::review_source(path, source, SourceReview::Tuples).map_err(io::Error::other)
        }),
        python: Some(|path, source| {
            python::review_source(path, source, SourceReview::Tuples).map_err(io::Error::other)
        }),
    },
    Check {
        rules: &[50],
        rust: Some(|path, source| {
            rust::review_source(path, source, SourceReview::BorrowParameters)
                .map_err(io::Error::other)
        }),
        python: None,
    },
    Check {
        rules: &[51],
        rust: Some(|path, source| {
            rust::review_mutable_scopes(path, source).map_err(io::Error::other)
        }),
        python: None,
    },
];

fn intent_boundaries(rust: bool) -> IntentBoundaries {
    IntentBoundaries {
        blank_line: true,
        brace: rust,
        indentation: true,
        keywords: if rust {
            &["struct", "enum", "trait"][..]
        } else {
            &["class"][..]
        }
        .iter()
        .map(|word| (*word).into())
        .collect(),
        brace_depth: 2.try_into().unwrap(),
        indent_depth: 2.try_into().unwrap(),
        indent_width: 4.try_into().unwrap(),
    }
}

fn enabled(check: &Check, selected: &[u16]) -> bool {
    if selected.is_empty() {
        check.rules != [6]
    } else {
        check.rules.iter().any(|rule| selected.contains(rule))
    }
}

fn applicable_rules(paths: &[&Path], selected: &[u16], has_sql: bool) -> Vec<u16> {
    let has_python = paths
        .iter()
        .any(|path| path.extension().is_some_and(|ext| ext == "py"));
    let has_rust = paths
        .iter()
        .any(|path| path.extension().is_some_and(|ext| ext == "rs"));
    let has_owner = paths.iter().any(|path| rust::is_type_owner(path));
    crate::rules::RULES
        .iter()
        .filter(|rule| {
            if crate::database::RULES.contains(&rule.number) {
                return has_sql && (selected.is_empty() || selected.contains(&rule.number));
            }
            let applies = match rule.number {
                7 | 9 | 18 | 23 => has_python,
                5 | 8 | 16 | 17 | 22 | 50 | 51 | 64..=66 | 68 | 69 => has_rust,
                12..=14 => has_owner,
                _ => has_python || has_rust,
            };
            applies
                && CHECKS.iter().any(|check| {
                    enabled(check, selected)
                        && check.rules.contains(&rule.number)
                        && (selected.is_empty() || selected.contains(&rule.number))
                })
        })
        .map(|rule| rule.number)
        .collect()
}

fn scan_sources<'a>(
    paths: &[&'a Path],
    selected: &[u16],
    read: impl Fn(usize) -> io::Result<String> + Sync,
) -> io::Result<(Vec<Diagnostic<'a>>, crate::database::DatabaseSources)> {
    let mut diagnostics = Vec::new();
    let database = std::thread::scope(|scope| {
        let sql_worker =
            if selected.is_empty() || selected.iter().any(|n| crate::database::RULES.contains(n)) {
                // SQL expressions can refer to a definition seen in an earlier file.
                Some(
                    std::thread::Builder::new()
                        .stack_size(16 * 1024 * 1024)
                        .spawn_scoped(scope, || crate::database::scan(paths, selected, &read))?,
                )
            } else {
                None
            };
        let mut workers = Vec::new();
        for check in CHECKS.iter().filter(|check| enabled(check, selected)) {
            let read = &read;
            workers.push(scope.spawn(move || -> io::Result<_> {
                let mut findings = Vec::new();
                for (position, &path) in paths.iter().enumerate() {
                    if boring_linter::git_worktree::is_sql(path) {
                        continue;
                    }
                    let scan = if path.extension().is_some_and(|ext| ext == "py") {
                        check.python
                    } else {
                        check.rust
                    };
                    if let Some(scan) = scan {
                        let result = read(position).and_then(|source| scan(path, &source));
                        findings.extend(result.map_err(|error| {
                            io::Error::other(format!("{}: {error}", human_path(path)))
                        })?);
                    }
                }
                if !selected.is_empty() {
                    findings.retain(|item| {
                        crate::rules::by_code(item.rule)
                            .is_some_and(|rule| selected.contains(&rule.number))
                    });
                }
                Ok(findings)
            }));
        }
        for worker in workers {
            diagnostics.extend(
                worker
                    .join()
                    .map_err(|_| io::Error::other("source check worker panicked"))??,
            );
        }
        let Some(worker) = sql_worker else {
            return Ok::<_, io::Error>(crate::database::DatabaseSources::default());
        };
        let (sql_findings, sources) = worker
            .join()
            .map_err(|_| io::Error::other("SQL worker panicked"))??;
        diagnostics.extend(sql_findings);
        Ok(sources)
    })?;
    diagnostics.sort_by(|a, b| (a.path, a.line, a.rule).cmp(&(b.path, b.line, b.rule)));
    Ok((diagnostics, database))
}
