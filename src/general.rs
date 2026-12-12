use std::io::{self, BufRead};
use std::path::Path;

use crate::{Diagnostic, Severity};

pub const LENGTH_RULE: &str = "LENGTH";

pub fn check_length<'a>(
    path: &'a Path,
    mut input: impl BufRead,
    exemption_reason: Option<&'a str>,
) -> io::Result<Option<Diagnostic<'a>>> {
    let mut count = 0;
    let mut previous = None;
    let mut first_text = true;
    let mut buffer = [0; 8192];
    let mut carried = 0;
    let mut offset = 0;
    loop {
        let read = input.read(&mut buffer[carried..])?;
        if read == 0 && carried == 0 {
            break;
        }
        let end = carried + read;
        let valid = match str::from_utf8(&buffer[..end]) {
            Ok(_) => end,
            Err(err) if read != 0 && err.error_len().is_none() => err.valid_up_to(),
            Err(err) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "source is not valid UTF-8 at byte offset {}",
                        offset + err.valid_up_to()
                    ),
                ));
            }
        };
        let mut chunk = &buffer[..valid];
        if first_text && !chunk.is_empty() {
            chunk = chunk.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(chunk);
            first_text = false;
        }
        for &byte in chunk {
            // Preserve the previous byte across buffers so a split CRLF counts once.
            count += usize::from(byte == b'\r' || (byte == b'\n' && previous != Some(b'\r')));
            previous = Some(byte);
        }
        // An incomplete UTF-8 character is at most three bytes. Validate it
        // alongside the next read rather than treating a buffer edge as EOF.
        buffer.copy_within(valid..end, 0);
        carried = end - valid;
        offset += valid;
    }
    count += usize::from(matches!(previous, Some(byte) if !matches!(byte, b'\r' | b'\n')));

    let (threshold, remedy) = match count {
        0..=400 => return Ok(None),
        401..=500 => (400, "Review whether the file still has one responsibility."),
        _ => (
            500,
            "Split by responsibility unless it remains focused and splitting would make it harder to read. Record the reason if retained.",
        ),
    };
    Ok(Some(Diagnostic {
        rule: LENGTH_RULE,
        path,
        line: 1,
        severity: if exemption_reason.is_some() {
            Severity::Exempt
        } else {
            Severity::Review
        },
        cause: format!("{count} lines exceed the {threshold}-line threshold."),
        remedy,
        exemption_reason,
    }))
}

mod funcs_for_commit_body;
pub use funcs_for_commit_body::check_commit_body;

pub(crate) mod funcs_for_nesting;

pub(crate) mod type_intent_boundaries;
pub use type_intent_boundaries::IntentBoundaries;
