use std::io::{self, Write};
use std::path::PathBuf;

use boring_linter::git_worktree::ReviewSnapshot;
use clap::Args;

#[derive(Args)]
pub(crate) struct ReviewSnapshotArgs {
    /// Compare against a saved review-snapshot JSON record.
    #[arg(long)]
    verify: Option<PathBuf>,
    /// Compare the actual commit instead of the current index.
    #[arg(long, requires = "verify")]
    commit: Option<String>,
}

pub(crate) fn run_review_snapshot(args: ReviewSnapshotArgs) -> io::Result<bool> {
    let expected = args
        .verify
        .as_deref()
        .map(ReviewSnapshot::read_record)
        .transpose()?;
    let actual = match args.commit.as_deref() {
        Some(commit) => ReviewSnapshot::read_commit(commit)?,
        None => ReviewSnapshot::read_index()?,
    };
    let mut output = io::stdout().lock();
    serde_json::to_writer(&mut output, &actual)?;
    writeln!(output)?;

    let mismatch = expected.is_some_and(|expected| expected != actual);
    if mismatch {
        eprintln!("Current Git snapshot differs from the saved review record.");
    }
    Ok(mismatch)
}
