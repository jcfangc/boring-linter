//! theme: native_type_policy
//! Select the native checker for each language and interpret its positive and negative controls together.

use std::path::Path;
use std::process::Command;

use boring_linter::{Diagnostic, Severity};

const NATIVE_POLICY_PROBE: &str = include_str!("../scripts/check_native_policy.py");

use std::io;
const PYTHON: &str = "python3";
const SKIP_FILE: usize = 1;
const ISOLATED_PYTHON: &str = "-I";
const COMPLETED: &str = "Native lint policy probes passed.";
const PATH_INPUT: &str = "--source-list";
const RUN: &str = "-c";
const ANY_ONLY: &str = "--any-only";
const RUFF_ENV: &str = "BORING_LINTER_CHECK_RUFF";
const RUFF_FLAG: &str = "--ruff";
const MISMATCH: i32 = 3;
const NO_DETAILS: &str = "Missing native policy comparison details.";
const ROOT: &str = ".";
const CONFIG_LINE: usize = 1;

/// Keep each language’s discovery criteria with its diagnostic and repair advice.
struct Policy {
    number: u16,
    extension: &'static str,
    language: &'static str,
    configs: &'static [&'static str],
    rule: &'static str,
    remedy: &'static str,
}

const POLICIES: &[Policy] = &[
    Policy {
        number: 10,
        extension: "rs",
        language: "rust",
        configs: &["Cargo.toml"],
        rule: "RUST_ANY_TYPE",
        remedy: "Enable Clippy disallowed_types for core::any::Any.",
    },
    Policy {
        number: 11,
        extension: "py",
        language: "python",
        configs: &[".ruff.toml", "ruff.toml", "pyproject.toml"],
        rule: "PYTHON_ANY_TYPE",
        remedy: "Enable Ruff ANN401.",
    },
];

/// Preserve the rule number even when its positive and negative controls pass.
pub(crate) struct ProbeResult {
    pub(crate) number: u16,
    pub(crate) finding: Option<Diagnostic<'static>>,
}

pub(crate) fn native_type_policy(
    root: &Path,
    paths: &[&Path],
    rules: &[u16],
    // boring:reason[24] The worker returns at most one result per language to the joining thread.
) -> io::Result<Vec<ProbeResult>> {
    // boring:reason[24] Join at most two language results atomically so a failed probe cannot leak partial findings.
    POLICIES
        .iter()
        .filter_map(|policy| {
            // Use the first configured filename as the diagnostic location.
            let config = policy
                .configs
                .iter()
                .copied()
                .find(|name| root.join(name).is_file());
            let selected = rules.contains(&policy.number)
                || (rules.is_empty()
                    && (config.is_some()
                        || paths.iter().any(|path| {
                            // Check nested configurations only for retained sources in this language.
                            path.extension().is_some_and(|ext| ext == policy.extension)
                                && path.ancestors().skip(SKIP_FILE).any(|parent| {
                                    // A child directory can independently activate a checker without a root configuration.
                                    policy
                                        .configs
                                        .iter()
                                        .any(|name| root.join(parent).join(name).is_file())
                                })
                        }))
                    && paths
                        .iter()
                        .any(|path| path.extension().is_some_and(|ext| ext == policy.extension)));
            selected.then(|| probe(root, policy, config.unwrap_or(ROOT), paths))
        })
        .collect()
}

fn probe(
    root: &Path,
    policy: &Policy,
    config: &'static str,
    paths: &[&Path],
) -> io::Result<ProbeResult> {
    let output = {
        // Run the embedded probe from the selected snapshot, including staged configuration.
        let mut command = Command::new(PYTHON);
        command.current_dir(root).args([
            ISOLATED_PYTHON,
            RUN,
            NATIVE_POLICY_PROBE,
            ANY_ONLY,
            policy.language,
        ]);
        // Match the Ruff installation selected for the rest of this check.
        if let Some(ruff) = std::env::var_os(RUFF_ENV) {
            // Pass the executable separately to preserve spaces in its path.
            command.arg(RUFF_FLAG).arg(ruff);
        }
        // Stream selected paths as JSON lines so argument limits never truncate a repository.
        let mut child = command
            .arg(PATH_INPUT)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;
        let mut input = child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other(NO_DETAILS))?;
        let sent = paths
            .iter()
            .filter(|path| path.extension().is_some_and(|ext| ext == policy.extension))
            .try_for_each(|path| {
                // Preserve spaces, newlines and platform path separators unambiguously.
                use std::io::Write;
                // A trailing newline frames the entire serialized path.
                writeln!(input, "{}", serde_json::to_string(path)?)
            });
        drop(input);
        let result = child.wait_with_output()?;
        sent?;
        result
        // boring:reason[51] Command construction and execution both borrow the builder mutably until output is captured.
    };
    let stderr = String::from_utf8_lossy(&output.stderr);
    // Only the embedded comparator can attest that its positive and negative controls finished.
    if output.status.success() && String::from_utf8_lossy(&output.stdout).trim() != COMPLETED {
        // An early interpreter exit has no policy evidence.
        return Err(io::Error::other(NO_DETAILS));
    }
    interpret(policy, config, output.status.code(), stderr.trim())
}

fn interpret(
    policy: &Policy,
    config: &'static str,
    // boring:reason[50] The optional numeric exit status is Copy and has no process lifetime.
    code: Option<i32>,
    stderr: &str,
) -> io::Result<ProbeResult> {
    const SUCCESS: i32 = 0;
    // An empty response cannot explain which controls failed.
    if code == Some(MISMATCH) && stderr.is_empty() {
        // Reject a truncated protocol response before interpreting its status.
        return Err(io::Error::other(NO_DETAILS));
    }
    // Only the dedicated comparison failure can become a reviewable project diagnostic.
    let finding = match code {
        // Both controls matched the native tool output.
        Some(SUCCESS) => None,
        // Require evidence from the comparator before offering an exemption.
        Some(MISMATCH) => Some(Diagnostic {
            rule: policy.rule,
            path: Path::new(config),
            line: CONFIG_LINE,
            severity: Severity::Review,
            cause: stderr.to_owned(),
            remedy: policy.remedy,
            exemption_reason: None,
        }),
        // Crashes, signals and malformed responses cannot establish a policy mismatch.
        _ => {
            // Preserve the tool trace so callers can repair the environment.
            return Err(io::Error::other(format!(
                "{} policy probe failed ({code:?}): {stderr}",
                policy.language
            )));
        }
    };
    Ok(ProbeResult {
        number: policy.number,
        finding,
    })
}

#[cfg(test)]
mod tests_for_interpret;
#[cfg(test)]
mod tests_for_native_type_policy;
#[cfg(test)]
mod tests_for_probe;
