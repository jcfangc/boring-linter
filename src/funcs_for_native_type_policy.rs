use std::path::Path;
use std::process::Command;

use boring_linter::{Diagnostic, Severity};

const NATIVE_POLICY_PROBE: &str = include_str!("../scripts/check_native_policy.py");

pub(crate) fn native_type_policy(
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
