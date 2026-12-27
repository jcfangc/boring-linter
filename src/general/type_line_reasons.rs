//! Bind consecutive lexer-confirmed explanations to a single adjacent source line.
use super::reason_number;
use std::collections::{BTreeSet, HashMap};

const BOM: char = '\u{feff}';
const FIRST: usize = 1;
const NO_INDENT: &str = "";

// boring:reason[69] Keep the index private so only lexer-confirmed explanations can grant a local approval.
#[derive(Default)]
pub struct LineReasons {
    // boring:reason[24] AST visitors query arbitrary lines. Store one entry per explained line with distinct rule numbers only.
    sites: HashMap<usize, BTreeSet<u16>>,
}

impl LineReasons {
    pub fn contains(&self, line: usize, number: u16) -> bool {
        self.sites
            .get(&line)
            .is_some_and(|numbers| numbers.contains(&number))
    }

    /// Comment line numbers are one-based and supplied in lexer order.
    pub fn new(
        source: &str,
        // boring:reason[50] The constructor consumes the lexer cursor exactly once.
        comments: impl Iterator<Item = usize>,
    ) -> Self {
        let source = source.strip_prefix(BOM).unwrap_or(source);
        let mut comments = comments.filter(|line| *line >= FIRST).peekable();
        let mut reasons = Self::default();
        // boring:reason[24] Only distinct IDs in the current contiguous block are needed until its target is known.
        let mut pending = BTreeSet::new();
        let mut indent = NO_INDENT;
        // Read source lines in lockstep with comment tokens, never indexing all physical lines.
        // boring:reason[26] enumerate supplies the physical offset together with each borrowed line.
        for (offset, text) in source.lines().enumerate() {
            // Only a standalone reason can extend the pending block.
            let line = offset + FIRST;
            let body = text.trim_start();
            let prefix = &text[..text.len() - body.len()];
            // boring:reason[25] A different indent starts a separate block, even if the rule IDs match.
            if prefix != indent {
                // Do not allow a later dedent to recover earlier approvals.
                pending.clear();
                indent = prefix;
            }
            let number = comments
                .next_if_eq(&line)
                .and_then(|_| reason_number(body))
                .and_then(|digits| digits.parse().ok());
            // boring:reason[25] A valid comment extends the block. Any other line consumes it exactly once.
            if let Some(number) = number {
                // Repeated reasons for one rule need just one lookup key.
                pending.insert(number);
                continue;
            }
            // boring:reason[25] Only materialize sites reached by an adjacent explanation.
            if !pending.is_empty() {
                // Move the whole block rather than copying it for every intermediate comment.
                reasons.sites.insert(line, std::mem::take(&mut pending));
            }
        }
        reasons
        // boring:reason[51] The last physical line may consume a pending block and complete the index.
    }
}

#[cfg(test)]
mod tests_for_contains;
#[cfg(test)]
mod tests_for_new;
