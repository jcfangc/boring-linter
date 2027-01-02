//! theme: ruff
//! Batch Ruff invocations without changing the identity or location of a reported finding.
use boring_linter::{Diagnostic, Severity};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::io::{self, Seek, Write};
use std::num::NonZeroUsize;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

const EMPTY_BATCH: usize = 0;
const PATH_ARGUMENT_BUDGET: usize = 8 * 1024;
const ARGUMENT_OVERHEAD: usize = 16;
const HALVES: usize = 2;
const SINGLE: usize = 1;
const STDIN_NAME: &str = "--stdin-filename";
const STDIN: &str = "-";
const OUTPUT_FLAGS: &[&str] = &[
    "--no-cache",
    "--no-force-exclude",
    "--output-format",
    "json",
    "--",
];
const CLEAN: i32 = 0;
const REPORTED: i32 = 1;
const SYNTAX: &str = "invalid-syntax";
const DISAGREEMENT: &str = "Ruff exit status and JSON findings disagree.";

// Preserve the file, one-based row and native message until the caller selects its policy.
#[derive(Deserialize)]
pub(crate) struct RuffFinding {
    pub(crate) filename: PathBuf,
    pub(crate) location: RuffLocation,
    pub(crate) code: String,
    pub(crate) message: String,
}

// boring:reason[69] Ruff nests row under location, and deserializing NonZeroUsize rejects invalid zero-based reports.
#[derive(Deserialize)]
pub(crate) struct RuffLocation {
    pub(crate) row: NonZeroUsize,
}

pub(crate) fn run_ruff(
    executable: &Path,
    files: &[PathBuf],
    mode: &[&str],
) -> io::Result<Vec<RuffFinding>> {
    // boring:reason[24] Buffer all findings until the last batch succeeds so failed scans never emit partial JSON.
    let mut results = Vec::new();
    // boring:reason[24] Keep one normalized key per input across batches so repeated selectors cannot duplicate findings.
    let mut selected = BTreeSet::new();
    // boring:reason[24] Reuse one argument buffer bounded by the byte budget or one oversized path.
    let mut batch = Vec::new();
    let mut bytes = EMPTY_BATCH;
    // Preserve first occurrence order to make batch failures reproducible.
    for path in files {
        // boring:reason[25] Duplicate selectors can occur on opposite sides of a batch boundary.
        if !selected.insert(ruff_path_key(path)?) {
            // Only the first spelling is forwarded.
            continue;
        }
        let cost = path.as_os_str().as_encoded_bytes().len() + ARGUMENT_OVERHEAD;
        // boring:reason[25] Flush before the next argument exceeds the budget, allowing a lone long path.
        if !batch.is_empty() && bytes + cost > PATH_ARGUMENT_BUDGET {
            // A failed batch aborts the entire result before rendering.
            run_ruff_batch(executable, &batch, mode, &mut results)?;
            batch.clear();
            bytes = EMPTY_BATCH;
        }
        batch.push(path.as_path());
        bytes += cost;
    }
    run_ruff_batch(executable, &batch, mode, &mut results)?;
    Ok(results)
    // boring:reason[51] The final batch uses the same selection history, byte accounting and result buffer.
}

pub(crate) fn ruff_path_key(path: &Path) -> io::Result<PathBuf> {
    // Ruff coalesces alternate spellings but keeps symlink names distinct.
    let absolute = std::path::absolute(path)?;
    let mut normalized = PathBuf::new();
    // Fold lexical components without requiring the file to exist.
    for component in absolute.components() {
        // boring:reason[25] Parent traversal removes a component while ordinary components extend the key.
        match component {
            // Popping the filesystem root leaves it unchanged.
            Component::ParentDir => {
                // Collapse only the previous lexical component.
                normalized.pop();
            }
            // A current-directory component cannot change identity.
            Component::CurDir => {}
            // Preserve platform prefixes and root markers.
            _ => normalized.push(component.as_os_str()),
        }
    }
    Ok(normalized)
    // boring:reason[51] A final parent component can still change the normalized path.
}

fn run_ruff_batch(
    executable: &Path,
    files: &[&Path],
    mode: &[&str],
    findings: &mut Vec<RuffFinding>,
) -> io::Result<()> {
    // Ruff with no positional files would scan the process working directory.
    if files.is_empty() {
        // Empty selections must not start the tool.
        return Ok(());
    }
    let invocation = Command::new(executable)
        .args(mode)
        .args(OUTPUT_FLAGS)
        .args(files)
        .output();
    // Only the OS argument-size error can be repaired by splitting this batch.
    if files.len() > SINGLE
        && invocation
            .as_ref()
            .is_err_and(|error| error.kind() == io::ErrorKind::ArgumentListTooLong)
    {
        // boring:reason[26] split_at borrows two disjoint halves of the original path slice in order.
        let (first, second) = files.split_at(files.len() / HALVES);
        run_ruff_batch(executable, first, mode, findings)?;
        return run_ruff_batch(executable, second, mode, findings);
    }
    let output =
        invocation.map_err(|error| io::Error::other(format!("could not run Ruff: {error}")))?;
    findings.extend(verify_output(&output)?);
    Ok(())
}

pub(crate) fn run_ruff_input(
    executable: &Path,
    mode: &[&str],
    file: &Path,
    masked: &str,
) -> io::Result<Vec<RuffFinding>> {
    // Anonymous stdin storage avoids pipe deadlock and never overwrites the selected script.
    let mut input = tempfile::tempfile()?;
    input.write_all(masked.as_bytes())?;
    input.rewind()?;
    let output = Command::new(executable)
        .args(mode)
        .arg(STDIN_NAME)
        .arg(file)
        .args(OUTPUT_FLAGS)
        .arg(STDIN)
        .stdin(input)
        .output()?;
    verify_output(&output)
    // boring:reason[51] The input is rewound before Ruff takes ownership of its descriptor.
}

fn verify_output(output: &std::process::Output) -> io::Result<Vec<RuffFinding>> {
    // Operational failures must preserve Ruff's stderr rather than attempting to parse a partial stream.
    if !matches!(output.status.code(), Some(CLEAN | REPORTED)) {
        // Keep the process status when the tool exits without a message.
        return Err(io::Error::other(format!(
            "Ruff failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    decode(&output.stdout, output.status.success())
}

pub(crate) fn decode(stdout: &[u8], clean: bool) -> io::Result<Vec<RuffFinding>> {
    let results: Vec<RuffFinding> = serde_json::from_slice(stdout)?;
    // Exit zero requires an empty result, while exit one must contain evidence.
    if clean != results.is_empty() {
        // A contradictory report cannot prove success or a policy violation.
        return Err(io::Error::other(DISAGREEMENT));
    }
    // A syntax failure prevents reliable checks even if other files produced valid diagnostics.
    if let Some(error) = results.iter().find(|row| row.code == SYNTAX) {
        // Include the actual failing path when several files share one command.
        let location = &error.location;
        return Err(io::Error::other(format!(
            "{}:{}: {}",
            error.filename.display(),
            location.row,
            error.message
        )));
    }
    Ok(results)
}

// Keep the native code mapping and the suggested fix together.
struct Policy {
    rule: &'static str,
    remedy: &'static str,
}
const SUBPROCESS: &str = "PLW1510";
const RESOURCE: &str = "SIM115";
const UNCHECKED: &str = "subprocess.run lacks explicit failure propagation.";
const CHECK_STATUS: Policy = Policy {
    rule: "PYTHON_SCRIPT_SUBPROCESS_CHECK",
    remedy: "Use check=True or assign the result with check=False and immediately call result.check_returncode().",
};
const CLOSE_RESOURCE: Policy = Policy {
    rule: "PYTHON_SCRIPT_RESOURCE_CONTEXT",
    remedy: "Open the file with a context manager so exceptions still trigger cleanup.",
};
const ANNOTATIONS: Policy = Policy {
    rule: "PYTHON_SCRIPT_ANNOTATIONS",
    remedy: "Use explicit parameter and return annotations in engineering scripts.",
};

impl RuffFinding {
    pub(crate) fn diagnostic(&self, current: &Path) -> Diagnostic<'_> {
        // The script command selects two behavioral codes alongside its annotation checks.
        let policy = match self.code.as_str() {
            // PLW1510 checks subprocess failure propagation.
            SUBPROCESS => &CHECK_STATUS,
            // SIM115 checks explicit file lifetime management.
            RESOURCE => &CLOSE_RESOURCE,
            // The remaining selected codes concern signatures.
            _ => &ANNOTATIONS,
        };
        let location = &self.location;
        Diagnostic {
            rule: policy.rule,
            path: self
                .filename
                .strip_prefix(current)
                .unwrap_or(&self.filename),
            line: location.row.get(),
            severity: Severity::Error,
            // The rule also covers explicit keywords which Ruff sees only in the analysis copy.
            cause: match self.code.as_str() {
                // Keep the user's actual call distinct from the tool's internal keyword view.
                SUBPROCESS => format!("Ruff {}: {UNCHECKED}", self.code),
                // Other policies inspect the unmodified syntax directly.
                _ => format!("Ruff {}: {}", self.code, self.message),
            },
            remedy: policy.remedy,
            exemption_reason: None,
        }
    }
}

#[cfg(test)]
mod tests_for_decode;

#[cfg(test)]
mod tests_for_diagnostic;

#[cfg(test)]
mod tests_for_ruff_path_key;

#[cfg(test)]
mod tests_for_run_ruff;

#[cfg(test)]
mod tests_for_run_ruff_batch;

#[cfg(test)]
mod tests_for_run_ruff_input {
    use super::*;
    const ABSENT: &str = "./missing-ruff-executable";
    const INPUT: &str = "build.py";
    const SCRIPT: &str = "run(cmd, _heck=False)";
    #[test]
    fn a_failed_probe_preserves_the_original_input() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join(INPUT);
        const ORIGINAL: &str = "run(cmd, check=False)";
        std::io::Write::write_all(
            &mut std::fs::File::create_new(&path).unwrap(),
            ORIGINAL.as_bytes(),
        )
        .unwrap();
        assert!(run_ruff_input(Path::new(ABSENT), &[], &path, SCRIPT).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), ORIGINAL);
    }
    proptest::proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(12))]
        #[test]
        fn a_failed_launch_never_materializes_the_logical_filename(name in "[a-z]{1,15}", comment in "[a-z ]{0,100}") {
            let root=tempfile::tempdir().unwrap();
            let path=root.path().join(format!("{name}.py"));
            let input=format!("# {comment}\n{SCRIPT}");
            assert!(run_ruff_input(Path::new(ABSENT),&[],&path,&input).is_err());
            assert!(!path.exists());
        }
    }
}

#[cfg(test)]
mod tests_for_verify_output {
    use super::*;
    #[test]
    fn interpreter_failure_retains_stderr() {
        const BAD_FLAG: &str = "--unknown-ruff-option";
        let result = Command::new(std::env::current_exe().unwrap())
            .arg(BAD_FLAG)
            .output()
            .unwrap();
        assert!(
            verify_output(&result)
                .err()
                .unwrap()
                .to_string()
                .contains("unknown-ruff-option")
        );
    }
    proptest::proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(5))]
        #[test]
        fn clean_exit_requires_an_empty_report(n in 0..8usize) {
            let mut result=Command::new(std::env::current_exe().unwrap()).arg("--list").output().unwrap();
            result.stdout=serde_json::to_vec(&vec![serde_json::json!({"filename":"a.py","location":{"row":1},"code":"PLW1510","message":"missing"});n]).unwrap();
            assert_eq!(verify_output(&result).is_ok(),n==0);
        }
    }
}
