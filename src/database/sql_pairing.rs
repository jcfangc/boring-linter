//! Review explicit SQLx static queries and the source file they reference.
use std::collections::HashSet;
use std::path::Path;

use boring_linter::{
    general::LineReasons,
    rust::{SqlxFileReference, SqlxSources},
};

use super::{Review, Site, operation_path::references_companion};

pub(super) use boring_linter::consts::SQL_PAIRING_RULE as RULE;

const FIRST: usize = 1;
const MISSING: &str = "The SQL operation has no same-directory, same-stem Rust implementation.";
const INLINE: &str = "Inline static SQL must be moved to the matching SQL file.";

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
        self.report(&site, FIRST, RULE, MISSING.into());
    }

    pub(super) fn sql_pairing(
        &mut self,
        site: &Site<'a, '_>,
        sqlx: &SqlxSources,
        // boring:reason[50] The optional Copy root distinguishes complete and partial selections.
        root: Option<&Path>,
        companions: &HashSet<&Path>,
    ) {
        // Each inline literal needs an independent move or explanation.
        for literal in &sqlx.literals {
            // Use the Rust argument line, including for multiline SQL.
            self.report(site, literal.0, RULE, INLINE.into());
        }
        // Missing counterparts can only be established with a complete worktree.
        let Some(root) = root else {
            // A missing file may be outside a partial selection.
            return;
        };
        // Compare resolved paths, never just the requested basename.
        for reference in sqlx.external.iter().filter(|entry| {
            // Discard verified companions before rendering diagnostics.
            !references_companion(root, site.path, &entry.1, companions)
        }) {
            // boring:reason[25] Extract the literal filename from either representation for this failed reference.
            let filename = match &reference.1 {
                // Preserve the literal spelling when path resolution fails.
                SqlxFileReference::SourceRelative(file)
                | SqlxFileReference::CrateRelative(file) => file,
            };
            self.report(site, reference.0, RULE, format!("Cannot confirm SQL file reference {filename:?} resolves to the discovered same-directory, same-stem companion."));
        }
    }
}
#[cfg(test)]
mod tests_for_orphan_sql;
#[cfg(test)]
mod tests_for_sql_pairing;
