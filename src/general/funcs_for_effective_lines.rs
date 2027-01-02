//! theme: effective_lines
//! Stream disjoint code spans and emit a single review at the first line of substantive code.
use crate::consts::{FILE_REVIEW_LIMIT, FILE_SPLIT_ACTION, FILE_SPLIT_LIMIT, ONE_LINE};
use crate::{Diagnostic, Severity};
use std::path::Path;

const LF: u8 = b'\n';
const RULE: &str = "LENGTH";
const NUMBER: &str = "110";
const REVIEW_ACTION: &str = "Review whether the file owns one responsibility. Explain an intentional exception in its header with boring:reason[110].";

// Advance monotonically so a line shared by many tokens contributes at most once.
#[derive(Default)]
pub(crate) struct Counter {
    offset: usize,
    row: usize,
    first: Option<usize>,
    last: usize,
    total: usize,
    approved: bool,
}
impl Counter {
    pub(crate) fn header(&mut self, comment: &str) {
        // Only a standalone explanation before the first code token applies to the file.
        self.approved |=
            self.total == usize::default() && super::reason_number(comment) == Some(NUMBER);
    }
    pub(crate) fn code(&mut self, source: &str, start: usize, end: usize) {
        // Skip gaps lexically, including entire comments and Python documentation strings.
        self.row += source.as_bytes()[self.offset..start]
            .iter()
            .filter(|&&b| b == LF)
            .count();
        self.offset = end;
        // One token may contain multiple lines of a raw string or SQL statement.
        for part in source[start..end].split_inclusive(char::from(LF)) {
            // Blank literal lines do not contribute and other tokens may share this line.
            // boring:reason[25] The line may have been counted earlier by another token.
            if !part.trim().is_empty() && self.last != self.row + ONE_LINE {
                // Remember the first code line for a stable file-level diagnostic.
                self.last = self.row + ONE_LINE;
                self.total += ONE_LINE;
                self.first.get_or_insert(self.last);
                // boring:reason[51] Both counters advance only on a new nonblank source line.
            }
            self.row += usize::from(part.ends_with(char::from(LF)));
        }
    }
    pub(crate) fn report<'a>(&self, path: &'a Path, source: &str) -> Vec<Diagnostic<'a>> {
        // One file contributes at most one actionable tier.
        if self.total <= FILE_REVIEW_LIMIT || self.approved {
            // Files at the boundary and explained exceptions need no review.
            // boring:reason[24] The result type has a zero-allocation empty case.
            return Vec::new();
        }
        let physical = source.lines().count();
        // Prefer the stronger suggestion only above the upper inclusive boundary.
        let remedy = if self.total > FILE_SPLIT_LIMIT {
            // Reconsider how to separate responsibilities before adding more code.
            FILE_SPLIT_ACTION
        } else {
            // File ownership is the only question for the lower tier.
            REVIEW_ACTION
        };
        // boring:reason[24] The source visitor returns one finding at most for this path.
        vec![Diagnostic {
            rule: RULE,
            path,
            line: self.first.unwrap_or(ONE_LINE),
            severity: Severity::Review,
            cause: format!("{} effective lines, {physical} physical lines.", self.total),
            remedy,
            exemption_reason: None,
        }]
    }
}

#[cfg(test)]
mod tests_for_code;
#[cfg(test)]
mod tests_for_header;
#[cfg(test)]
mod tests_for_report;
