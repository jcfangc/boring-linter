//! Build independent review state for tests of traversal and obligation matching.
use super::{LineReasons, Review, Scope, Worktree};
use std::path::Path;
const BOTH: &[u16] = &[94, 95];
const FILE: &str = "src/lib.rs";
const DIR: &str = "src";
impl<'a> Review<'a> {
    pub(super) fn fixture(tree: &'a Worktree) -> Self {
        Self {
            tree,
            rules: BOTH,
            findings: Default::default(),
            seen: Default::default(),
        }
    }
}
pub(super) fn scope(reasons: &LineReasons) -> Scope<'_> {
    Scope {
        path: Path::new(FILE),
        dir: Path::new(DIR),
        reasons,
        wired: true,
    }
}
pub(super) fn tree() -> Worktree {
    Worktree {
        root: Default::default(),
        sources: Default::default(),
    }
}
