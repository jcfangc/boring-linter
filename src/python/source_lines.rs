//! theme: source_lines
//! Keep RustPython byte offsets and human-readable line numbers on the same normalized text.
use std::borrow::Cow;

const BOM: char = '\u{feff}';
const CR: char = '\r';
const CRLF: &str = "\r\n";
const LF: &str = "\n";
const ORIGIN: usize = 0;
const ONE: usize = 1;

/// Borrow ordinary LF files, including those that only need a BOM removed.
pub(crate) fn normalize(text: &str) -> Cow<'_, str> {
    let text = text.strip_prefix(BOM).unwrap_or(text);
    // Python treats a CRLF pair as one line ending, including inside multiline strings.
    if text.contains(CR) {
        // Collapse pairs first so their trailing LF is never counted twice.
        Cow::Owned(text.replace(CRLF, LF).replace(CR, LF))
    } else {
        // No byte positions need adjustment after removing the prefix.
        Cow::Borrowed(text)
    }
}

// boring:reason[69] Private offsets guarantee a zero origin and sorted starts before any caller performs binary search.
/// AST visitors may ask for earlier lines after visiting a nested expression.
pub(crate) struct SourceLines {
    // boring:reason[24] One byte offset per physical line supports binary search in arbitrary traversal order.
    starts: Vec<usize>,
}

impl SourceLines {
    pub(crate) fn new(text: &str) -> Self {
        Self {
            // boring:reason[24] Retain sorted offsets for repeated lookups, including the empty final line.
            starts: std::iter::once(ORIGIN)
                .chain(text.match_indices(LF).map(|entry| entry.0 + ONE))
                .collect(),
        }
    }

    pub(crate) fn line(&self, offset: usize) -> usize {
        self.starts.partition_point(|&start| start <= offset)
    }

    pub(crate) fn start(&self, offset: usize) -> usize {
        self.starts[self.line(offset) - ONE]
    }
}

#[cfg(test)]
mod tests_for_line;
#[cfg(test)]
mod tests_for_new;
#[cfg(test)]
mod tests_for_normalize;
#[cfg(test)]
mod tests_for_start;
