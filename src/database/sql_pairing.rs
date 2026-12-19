//! Review explicit SQLx static queries and the source file they reference.
use std::collections::HashSet;
use std::path::Path;

use boring_linter::{
    general::LineReasons,
    rust::{self, SqlxFileReference, SqlxSources},
};

use super::{Review, Site, operation_path::references_companion};

pub(super) const RULE: u16 = 73;

impl<'a> Review<'a, '_> {
    pub(super) fn orphan_sql(&mut self, path: &'a Path) {
        // SQL comments are tokenized by the normal SQL scanner. For a
        // file-level missing counterpart use the existing scoped exemption.
        let reasons = LineReasons::default();
        let site = Site {
            path,
            inline: None,
            reasons: &reasons,
        };
        self.report(
            &site,
            1,
            RULE,
            "The SQL operation has no same-directory, same-stem Rust implementation.".into(),
        );
    }

    pub(super) fn sql_pairing(
        &mut self,
        path: &'a Path,
        source: &str,
        sqlx: &SqlxSources,
        root: Option<&Path>,
        companions: &HashSet<&Path>,
    ) {
        if sqlx.literals.is_empty() && sqlx.external.is_empty() {
            return;
        }
        let reasons = LineReasons::new(source, rust::line_comments(source).map(|(line, _)| line));
        let site = Site {
            path,
            inline: None,
            reasons: &reasons,
        };
        for (line, _) in &sqlx.literals {
            self.report(
                &site,
                *line,
                RULE,
                "Inline static SQL must be moved to the matching SQL file.".into(),
            );
        }
        // Missing counterparts can only be established with a complete worktree.
        if let Some(root) = root {
            for (line, reference) in &sqlx.external {
                if !references_companion(root, path, reference, companions) {
                    let filename = match reference {
                        SqlxFileReference::SourceRelative(file)
                        | SqlxFileReference::CrateRelative(file) => file,
                    };
                    self.report(&site, *line, RULE, format!("Cannot confirm SQL file reference {filename:?} resolves to the discovered same-directory, same-stem companion."));
                }
            }
        }
    }
}
