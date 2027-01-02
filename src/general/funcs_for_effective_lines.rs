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
mod tests_for_header {
    use super::*;
    const REASON: &str = "// boring:reason[110] The protocol table must preserve field ordering.";
    const TEXT: &str = "x";
    const START: usize = 0;
    #[test]
    fn late_approvals_do_not_hide_prior_code() {
        let mut counter = Counter::default();
        counter.code(TEXT, START, TEXT.len());
        counter.header(REASON);
        assert!(!counter.approved);
        // boring:reason[51] The final header attempt verifies that scanning code closed the reason window.
    }
    proptest::proptest! {
        #[test]
        fn only_the_length_reason_applies(number in 1u16..200) {
            let mut counter=Counter::default();
            counter.header(&format!("# boring:reason[{number}] One owner."));
            assert_eq!(counter.approved,number==110);
        }
    }
}
#[cfg(test)]
mod tests_for_code {
    use super::*;
    const START: usize = 0;
    const FIRST_END: usize = 1;
    const SECOND: usize = 2;
    const TEXT: &str = "a b\n\n\tc\nd";
    #[test]
    fn multiline_fragments_do_not_double_count_the_opening_line() {
        let mut counter = Counter::default();
        counter.code(TEXT, START, FIRST_END);
        counter.code(TEXT, SECOND, TEXT.len());
        assert_eq!(counter.total, 3);
        // boring:reason[51] Both partial spans are necessary to observe accidental double counting.
    }
    proptest::proptest! {
        #[test]
        fn splitting_ascii_spans_preserves_the_line_count(source in "[ab \\n\\t]{0,90}"){
            let mut counter=Counter::default();
            for byte in 0..source.len() {
                counter.code(&source,byte,byte+1);
            }
            assert_eq!(counter.total,source.lines().filter(|s|!s.trim().is_empty()).count());
        }
    }
}
#[cfg(test)]
mod tests_for_report {
    use super::*;
    const FILE: &str = "table.rs";
    #[test]
    fn approved_source_has_no_warning_even_above_upper_boundary() {
        let counter = Counter {
            approved: true,
            total: FILE_SPLIT_LIMIT + ONE_LINE,
            ..Default::default()
        };
        assert!(counter.report(Path::new(FILE), FILE).is_empty());
    }
    proptest::proptest! {
        #[test]
        fn the_upper_tier_always_replaces_the_lower_tier(total in 0usize..900) {
            let counter=Counter{total,..Default::default()};
            let rows=counter.report(Path::new(FILE),FILE);
            assert_eq!(rows.len(),usize::from(total>FILE_REVIEW_LIMIT));
            assert_eq!(rows.first().is_some_and(|r|r.remedy==FILE_SPLIT_ACTION),total>FILE_SPLIT_LIMIT);
        }
    }
}
