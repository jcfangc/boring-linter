use std::collections::HashSet;

use super::reason_number;

// Only lexer-confirmed standalone comments may explain the next line.
#[derive(Default)]
pub struct LineReasons(HashSet<(usize, u16)>);

impl LineReasons {
    pub fn contains(&self, line: usize, number: u16) -> bool {
        self.0.contains(&(line, number))
    }

    pub fn new(source: &str, comments: impl Iterator<Item = usize>) -> Self {
        let source = source.strip_prefix('\u{feff}').unwrap_or(source);
        let lines: Vec<_> = source.lines().collect();
        let mut reasons = Self::default();
        collect(&lines, comments, &mut reasons);
        reasons
    }
}

fn collect(lines: &[&str], comments: impl Iterator<Item = usize>, reasons: &mut LineReasons) {
    let mut pending = Vec::new();
    let mut last = 0;
    let mut indent = "";
    for line in comments {
        let Some(text) = line.checked_sub(1).and_then(|index| lines.get(index)) else {
            continue;
        };
        let comment = text.trim_start();
        let Some(digits) = reason_number(comment) else {
            continue;
        };
        let Ok(number) = digits.parse::<u16>() else {
            continue;
        };
        if digits != number.to_string() || number == 0 {
            continue;
        }
        let prefix = &text[..text.len() - comment.len()];
        if last + 1 != line || prefix != indent {
            pending.clear();
        }
        indent = prefix;
        last = line;
        pending.push(number);
        if let Some(next) = lines.get(line)
            && next
                .strip_prefix(indent)
                .is_some_and(|s| !s.starts_with(char::is_whitespace))
        {
            reasons.0.extend(pending.iter().map(|n| (line + 1, *n)));
        }
    }
}
