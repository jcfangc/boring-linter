use std::io;
use std::path::Path;

use boring_linter::git_worktree::tracked_regular_files;
use boring_linter::{Diagnostic, Severity};

pub(crate) const SCRIPT_RATIO: &str = "SHELL_SCRIPT_RATIO";
pub(crate) const SCRIPT_RATIO_NUMBER: u16 = 30;

pub(crate) fn check_script_ratio(
    root: &Path,
    limit: u8,
) -> io::Result<(bool, Option<Diagnostic<'static>>)> {
    let mut shell = 0_u64;
    let mut python = 0_u64;
    for path in tracked_regular_files(root)? {
        let extension = path.extension().and_then(|suffix| suffix.to_str());
        match extension {
            Some("py" | "sh" | "bash" | "dash" | "ksh" | "zsh" | "fish") | None => {}
            _ => continue,
        }
        let contents = std::fs::read(root.join(&path))
            .map_err(|error| io::Error::other(format!("{path:?}: {error}")))?;
        let language = match extension {
            Some("py") => Some(&mut python),
            Some(_) => Some(&mut shell),
            None => {
                let first = contents
                    .split(|byte| *byte == b'\n')
                    .next()
                    .unwrap_or_default();
                match interpreter(first) {
                    Some("python") => Some(&mut python),
                    Some("shell") => Some(&mut shell),
                    _ => None,
                }
            }
        };
        if let Some(count) = language {
            *count += contents
                .split(|byte| *byte == b'\n')
                .filter(|line| {
                    let mut line = line.iter().skip_while(|byte| byte.is_ascii_whitespace());
                    line.next().is_some_and(|byte| *byte != b'#')
                })
                .count() as u64;
        }
    }
    let total = shell + python;
    let finding = (u128::from(shell) * 100 > u128::from(total) * u128::from(limit)).then(|| Diagnostic {
        rule: SCRIPT_RATIO,
        path: Path::new("."),
        line: 1,
        severity: Severity::Review,
        cause: format!("Shell has {shell} of {total} script lines ({:.1}%, maximum {limit}%); Python has {python}.", 100.0 * shell as f64 / total as f64),
        remedy: "Move engineering logic into Python or set the project's Shell percentage limit.",
        exemption_reason: None,
    });
    Ok((total > 0, finding))
}

fn interpreter(first: &[u8]) -> Option<&'static str> {
    let mut words = std::str::from_utf8(first.strip_prefix(b"#!")?)
        .ok()?
        .split_ascii_whitespace();
    let command = words.next()?.rsplit('/').next()?;
    let command = if command == "env" {
        words.find(|word| !word.starts_with('-') && !word.contains('='))?
    } else {
        command
    };
    match command.rsplit('/').next()? {
        "sh" | "bash" | "dash" | "ksh" | "zsh" | "fish" => Some("shell"),
        "python" | "python2" | "python3" => Some("python"),
        name if name.starts_with("python3.")
            && name[8..].bytes().all(|byte| byte.is_ascii_digit()) =>
        {
            Some("python")
        }
        _ => None,
    }
}
