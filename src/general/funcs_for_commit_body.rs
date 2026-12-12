use std::path::Path;

use crate::{Diagnostic, Severity};

const DIMENSIONS: [&str; 4] = ["Abstraction", "Algorithm", "Organization", "Invariant"];
const RULE: &str = "COMMIT_BODY";

fn section(line: &str) -> Option<(&'static str, &str)> {
    let line = line.trim_end();
    if let Some(heading) = line.strip_prefix("## ") {
        return DIMENSIONS
            .into_iter()
            .find(|dimension| *dimension == heading)
            .map(|dimension| (dimension, ""));
    }
    let (key, content) = line.split_once(':')?;
    DIMENSIONS
        .into_iter()
        .find(|dimension| *dimension == key)
        .map(|dimension| (dimension, content.trim()))
}

fn trailer_start(message: &str) -> usize {
    let count = message.lines().count();
    let lines = (0..count)
        .rev()
        .zip(message.lines().rev())
        .skip_while(|(_, line)| line.trim().is_empty());
    let mut start = usize::MAX;
    let mut known = false;
    let mut continuation = false;
    for (index, line) in lines {
        if line.trim().is_empty() {
            return if known && !continuation {
                start
            } else {
                usize::MAX
            };
        }
        if line.starts_with([' ', '\t']) {
            continuation = true;
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            break;
        };
        if key.is_empty()
            || !key
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            || DIMENSIONS.contains(&key)
            || (value.trim().is_empty() && !continuation)
        {
            break;
        }
        // Generic evidence fields are not a trailer block on their own.
        known |= [
            "Signed-off-by",
            "Co-authored-by",
            "Reviewed-by",
            "Acked-by",
            "Tested-by",
            "Fixes",
        ]
        .iter()
        .any(|trailer| key.eq_ignore_ascii_case(trailer));
        continuation = false;
        start = index;
    }
    usize::MAX
}

fn fence_marker(line: &str) -> Option<(u8, usize, &str)> {
    let marker = line.trim_start_matches(' ');
    if line.len() - marker.len() > 3 {
        return None;
    }
    let first = *marker.as_bytes().first()?;
    if !matches!(first, b'`' | b'~') {
        return None;
    }
    let width = marker.bytes().take_while(|byte| *byte == first).count();
    (width >= 3).then(|| (first, width, &marker[width..]))
}

#[derive(Clone, Copy)]
enum Body {
    Empty,
    Unchanged,
    Evidence,
}

impl Body {
    fn record(&mut self, line: &str, marker_allowed: bool) -> bool {
        if line.trim().is_empty() {
            return true;
        }
        let prose = line.trim_start_matches(' ');
        let unchanged =
            marker_allowed && line.len() - prose.len() <= 3 && prose.trim_end() == "Unchanged";
        match (*self, unchanged) {
            (Self::Empty, true) => *self = Self::Unchanged,
            (Self::Unchanged, _) | (Self::Evidence, true) => return false,
            (_, false) => *self = Self::Evidence,
        }
        true
    }
}

pub fn check_commit_body<'a>(path: &'a Path, message: &str) -> Option<Diagnostic<'a>> {
    let message = message.strip_prefix('\u{feff}').unwrap_or(message);
    let mut lines = message.lines().enumerate();
    let report = |line, cause| Diagnostic {
        rule: RULE,
        path,
        line,
        severity: Severity::Review,
        cause,
        remedy: "Use a title and ordered Abstraction, Algorithm, Organization, and Invariant sections. Record evidence or write Unchanged.",
        exemption_reason: None,
    };
    if lines.next().is_none_or(|(_, line)| line.trim().is_empty()) {
        return Some(report(1, "Missing commit title.".into()));
    }
    let mut seen = 0;
    let mut start_line = 1;
    let mut body = Body::Evidence;
    let mixed_unchanged = |line, section| {
        report(
            line,
            format!("{section} uses Unchanged alongside other content."),
        )
    };
    let metadata = trailer_start(message);
    let mut fence = None;
    for (index, line) in lines.take_while(|(index, _)| *index < metadata) {
        let marker = fence_marker(line);
        if let Some((delimiter, width)) = fence {
            if marker.is_some_and(|(next, n, rest)| {
                next == delimiter && n >= width && rest.trim().is_empty()
            }) {
                fence = None;
            } else if !body.record(line, false) {
                return Some(mixed_unchanged(start_line, DIMENSIONS[seen - 1]));
            }
            continue;
        }
        if let Some((delimiter, width, rest)) = marker
            && (delimiter != b'`' || !rest.contains('`'))
        {
            fence = Some((delimiter, width));
            continue;
        }
        let number = index + 1;
        let Some((dimension, inline_text)) = section(line) else {
            if !body.record(line, seen > 0) {
                return Some(mixed_unchanged(start_line, DIMENSIONS[seen - 1]));
            }
            continue;
        };
        if matches!(body, Body::Empty) {
            return Some(report(
                start_line,
                format!("{} is empty.", DIMENSIONS[seen - 1]),
            ));
        }
        if DIMENSIONS.get(seen) != Some(&dimension) {
            let expected = DIMENSIONS
                .get(seen)
                .copied()
                .unwrap_or("no further dimension");
            return Some(report(
                number,
                format!("Found {dimension}; expected {expected}."),
            ));
        }
        seen += 1;
        start_line = number;
        body = Body::Empty;
        body.record(inline_text, true);
    }
    if matches!(body, Body::Empty) {
        return Some(report(
            start_line,
            format!("{} is empty.", DIMENSIONS[seen - 1]),
        ));
    }
    DIMENSIONS
        .get(seen)
        .map(|dimension| report(start_line, format!("Missing section {dimension}.")))
}
