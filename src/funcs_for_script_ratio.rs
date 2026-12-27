//! theme: script_ratio
//! Classify tracked scripts and count comparable code lines before applying the configured shell limit.

use std::io::{self, BufRead, BufReader};
use std::path::Path;

use boring_linter::git_worktree::tracked_outside;
use boring_linter::{Diagnostic, Severity};

use crate::funcs_for_script_reuse::{env_program, is_python};

pub(crate) const DEFAULT_LIMIT: u8 = 50;
pub(crate) const SCRIPT_RATIO: &str = "SHELL_SCRIPT_RATIO";
pub(crate) const SCRIPT_RATIO_NUMBER: u16 = 30;

// A clean script set and an absent one have distinct summary behavior.
pub(crate) struct RatioReview {
    pub(crate) applicable: bool,
    pub(crate) finding: Option<Diagnostic<'static>>,
}

const PYTHON_SUFFIX: &str = "py";
const SHELL_NAMES: &[&str] = &["sh", "bash", "dash", "ksh", "zsh", "fish"];
const LINE_END: u8 = b'\n';
const COMMENT: u8 = b'#';
const SHEBANG: &[u8; 2] = b"#!";
const ENV: &str = "env";
const SEPARATOR: char = '/';
const EMPTY: u64 = 0;
const FIRST_LINE: usize = 1;
const PERCENT: u8 = 100;
const REPOSITORY: &str = ".";
const REMEDY: &str =
    "Move engineering logic into Python or set the project's Shell percentage limit.";

// Extension and interpreter discovery feed the same pair of counters.
#[derive(Debug, PartialEq, Eq)]
enum Language {
    Shell,
    Python,
}

pub(crate) fn check_script_ratio(
    root: &Path,
    limit: u8,
    config: &boring_linter::Config,
) -> io::Result<RatioReview> {
    let mut shell = EMPTY;
    let mut python = EMPTY;
    // Git filters untracked entries and pruned directories before any file is opened.
    for path in tracked_outside(root, &config.skip_directories)? {
        // Unsupported extensions need no file I/O.
        let extension = path.extension();
        // boring:reason[25] A non-Unicode extension is still an extension. Only suffixless files use a shebang.
        if extension.is_some_and(|ext| {
            // Match exact supported suffixes before consulting the filesystem.
            ext != PYTHON_SUFFIX && !ext.to_str().is_some_and(|name| SHELL_NAMES.contains(&name))
        }) {
            // Ignore unrelated tracked data even if its contents look executable.
            continue;
        }
        let contextual = |error: io::Error| io::Error::other(format!("{path:?}: {error}"));
        let mut input = BufReader::new(std::fs::File::open(root.join(&path)).map_err(contextual)?);
        // boring:reason[25] Preserve extension priority, including scripts with a conflicting shebang.
        let language = match extension {
            // Python has one recognized suffix.
            // The guard uses the native suffix without lossy conversion.
            Some(ext) if ext == PYTHON_SUFFIX => Some(Language::Python),
            // The extension filter already rejected all non-shell alternatives.
            Some(_) => Some(Language::Shell),
            // The interpreter line is a comment and may be consumed before counting.
            None => read_interpreter(&mut input).map_err(contextual)?,
        };
        // boring:reason[25] Skip unknown programs before consuming their bodies.
        let counter = match language {
            // Credit Python lines to the denominator only.
            Some(Language::Python) => &mut python,
            // Shell lines also contribute to the numerator.
            Some(Language::Shell) => &mut shell,
            // Non-script files cannot affect the ratio.
            None => continue,
        };
        *counter += code_lines(&mut input).map_err(contextual)?;
        // boring:reason[51] Classification and counting share the same cursor until this file is exhausted.
    }
    Ok(review(shell, python, limit))
    // boring:reason[51] Each tracked script can change the ratio until the final file is counted.
}

fn review(shell: u64, python: u64, limit: u8) -> RatioReview {
    let total = u128::from(shell) + u128::from(python);
    // Compare integers before rounding for display. An empty input never enters the formatter.
    let exceeds = u128::from(shell) * u128::from(PERCENT) > total * u128::from(limit);
    let finding = exceeds.then(|| Diagnostic {
        rule: SCRIPT_RATIO,
        path: Path::new(REPOSITORY),
        line: FIRST_LINE,
        severity: Severity::Review,
        cause: format!(
            "Shell has {shell} of {total} script lines ({:.1}%, maximum {limit}%); Python has {python}.",
            f64::from(PERCENT) * shell as f64 / total as f64
        ),
        remedy: REMEDY,
        exemption_reason: None,
    });
    RatioReview {
        applicable: total != u128::from(EMPTY),
        finding,
    }
}

fn code_lines(input: &mut impl BufRead) -> io::Result<u64> {
    let mut count = EMPTY;
    // Inspect only the first non-whitespace byte, then skip the rest without allocating a line.
    loop {
        // Whitespace can span any number of buffer boundaries and blank lines.
        let chunk = input.fill_buf()?;
        // boring:reason[25] EOF may occur without a final newline.
        if chunk.is_empty() {
            // A preceding unterminated line has already contributed its count.
            return Ok(count);
        }
        let whitespace = chunk
            .iter()
            .take_while(|byte| byte.is_ascii_whitespace())
            .count();
        // boring:reason[25] Skip a whitespace-only chunk without discarding the next line's first token.
        let Some(first) = chunk.get(whitespace) else {
            // Refill before classifying the next non-blank line.
            input.consume(whitespace);
            continue;
        };
        count += u64::from(*first != COMMENT);
        input.consume(whitespace);
        input.skip_until(LINE_END)?;
    }
    // boring:reason[51] Every chunk may contribute another code line before EOF.
}

fn read_interpreter(input: &mut impl BufRead) -> io::Result<Option<Language>> {
    let mut prefix: [u8; SHEBANG.len()] = Default::default();
    // Short extensionless files cannot contain a command. Other read failures must surface.
    match input.read_exact(&mut prefix) {
        // A recognized prefix warrants decoding the remainder of the command.
        // Compare both bytes before reading a potentially long extensionless binary.
        Ok(()) if &prefix == SHEBANG => {}
        // Reject other file types without scanning their bodies.
        Ok(()) => return Ok(None),
        // Fewer than two bytes cannot introduce a shebang.
        // Treat only a short read as an absent interpreter.
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        // Preserve filesystem failures for the path-aware caller.
        Err(error) => return Err(error),
    }
    // boring:reason[24] Shell tokenization needs the complete interpreter line, never the script body.
    let mut command = Vec::new();
    input.read_until(LINE_END, &mut command)?;
    Ok(interpreter(&command))
    // boring:reason[51] Both the fixed prefix and the first line are frozen before tokenization.
}

fn interpreter(command: &[u8]) -> Option<Language> {
    let tokens = shell_words::split(std::str::from_utf8(command).ok()?).ok()?;
    let mut words = tokens.iter().map(String::as_str);
    let executable = words.next()?.rsplit(SEPARATOR).next()?;
    // env options and assignments may precede the actual interpreter.
    let program = if executable == ENV {
        // Consume option operands with the same parser as the CI checks.
        env_program(&mut words)?.program.rsplit(SEPARATOR).next()?
    } else {
        // Direct invocations use the executable basename.
        executable
    };
    // A Python version suffix is accepted only by the shared interpreter predicate.
    if is_python(program) {
        // Preserve versioned Python scripts in the denominator.
        return Some(Language::Python);
    }
    SHELL_NAMES.contains(&program).then_some(Language::Shell)
    // boring:reason[51] The same word iterator resolves the executable and any env wrapper.
}

#[cfg(test)]
mod tests_for_check_script_ratio;

#[cfg(test)]
mod tests_for_code_lines;

#[cfg(test)]
mod tests_for_read_interpreter;

#[cfg(test)]
mod tests_for_interpreter;

#[cfg(test)]
mod tests_for_review;
