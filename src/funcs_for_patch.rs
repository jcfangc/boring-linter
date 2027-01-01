//! theme: patch
//! Resolve Git post-image ranges for the staged and working tree checkers.
use std::{
    collections::BTreeMap,
    io,
    ops::RangeInclusive,
    path::{Path, PathBuf},
    process::Command,
};
const GIT: &str = "git";
const INDEX: &str = "--cached";
const HEAD: &str = "HEAD";
const HUNK: &str = "@@ -";
const PLUS: &str = " +";
const INVALID: &str = "Invalid Git patch range";
const FIRST: usize = 1;

fn range(header: &str) -> io::Result<RangeInclusive<usize>> {
    let field = header
        .split_once(PLUS)
        .and_then(|pair| pair.1.split_whitespace().next())
        .ok_or_else(|| io::Error::other(INVALID))?;
    let mut parts = field.split(COMMA);
    let start = parts
        .next()
        .ok_or_else(|| io::Error::other(INVALID))?
        .parse::<usize>()
        .map_err(io::Error::other)?;
    let length = parts
        .next()
        .map(str::parse::<usize>)
        .transpose()
        .map_err(io::Error::other)?
        .unwrap_or(FIRST);
    // Git locates a deletion after the last surviving preceding line.
    let first = if length == EMPTY {
        // Git already gives the preceding line.
        start
    } else {
        // Include the preceding line for insertions.
        start.saturating_sub(FIRST)
    };
    Ok(first.max(FIRST)..=start.saturating_add(length.max(FIRST)))
    // boring:reason[51] The range cursor is consumed only while decoding one header.
}

pub(crate) fn discover(
    root: &Path,
    staged: bool,
) -> io::Result<BTreeMap<PathBuf, Vec<RangeInclusive<usize>>>> {
    let diff = || {
        // Each invocation needs a fresh argument list.
        let mut cmd = Command::new(GIT);
        cmd.current_dir(root).args(FLAGS);
        // Git compares an unborn index against an empty tree by default.
        if staged {
            // Read only the index against its parent.
            cmd.arg(INDEX);
        } else {
            // Include staged and unstaged edits together.
            cmd.arg(HEAD);
        }
        cmd
        // boring:reason[51] Return the configured command once both snapshot options are settled.
    };
    let names = diff().args(NAMES).output()?;
    // Never convert a failed diff into an empty passing check.
    if !names.status.success() {
        // Preserve the original Git diagnostic.
        return Err(io::Error::other(
            String::from_utf8_lossy(&names.stderr).into_owned(),
        ));
    }
    // boring:reason[24] Index one range list per changed path for lookup across independent rule workers.
    let mut result = BTreeMap::new();
    // NUL framing keeps embedded spaces and newlines intact.
    for bytes in names
        .stdout
        .split(|byte| *byte == NUL)
        .filter(|part| !part.is_empty())
    {
        // Decode one repository-relative path before passing it to Git.
        let path = PathBuf::from(std::str::from_utf8(bytes).map_err(io::Error::other)?);
        let output = diff().args(OPTIONS).arg(&path).output()?;
        // Each path is interpreted literally even if it contains Git metacharacters.
        // boring:reason[25] A failed per-file diff would silently hide all its diagnostics.
        if !output.status.success() {
            // Keep the error attached to the failing command.
            return Err(io::Error::other(
                String::from_utf8_lossy(&output.stderr).into_owned(),
            ));
        }
        // boring:reason[24] Each changed file retains one range per hunk for repeated line lookups.
        let ranges = output
            .stdout
            .split(|byte| *byte == LF)
            .filter(|line| line.starts_with(HUNK.as_bytes()))
            .map(|line| range(&String::from_utf8_lossy(line)))
            .collect::<io::Result<Vec<_>>>()?;
        result.insert(path, ranges);
    }
    Ok(result)
    // boring:reason[51] Finish collecting all hunks before exposing the immutable snapshot.
}

const FLAGS: &[&str] = &[
    "--literal-pathspecs",
    "diff",
    "--no-ext-diff",
    "--no-textconv",
    "--no-color",
    "--no-renames",
    "--diff-filter=AMT",
];

const NAMES: &[&str] = &["--name-only", "-z"];

const OPTIONS: &[&str] = &["--unified=0", "--"];
const COMMA: char = ',';
const EMPTY: usize = 0;
const LF: u8 = b'\n';
const NUL: u8 = 0;
#[cfg(test)]
mod tests_for_discover;
#[cfg(test)]
mod tests_for_range;
