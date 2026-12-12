use std::io::{self, IsTerminal, Write};
use std::path::Path;

use boring_linter::Diagnostic;

use crate::Format;

pub(crate) fn human_path(path: &Path) -> String {
    human_text(&path.to_string_lossy(), true)
}

fn human_text(text: &str, escape_backslash: bool) -> String {
    let mut result = String::new();
    for character in text.chars() {
        // Input-derived values must not introduce extra human diagnostic records.
        if character.is_control()
            || matches!(character, '\u{2028}' | '\u{2029}')
            || (escape_backslash && character == '\\')
        {
            result.extend(character.escape_default());
        } else {
            result.push(character);
        }
    }
    result
}

pub(crate) fn render(
    mut out: io::StdoutLock<'_>,
    format: Format,
    diagnostics: &[Diagnostic<'_>],
) -> io::Result<()> {
    match format {
        Format::Json => {
            serde_json::to_writer(&mut out, diagnostics)?;
            writeln!(out)
        }
        Format::Human => {
            for item in diagnostics {
                write!(
                    out,
                    "{}:{}: {} {} {} {}",
                    human_path(item.path),
                    item.line,
                    item.severity.label(),
                    item.rule,
                    human_text(&item.cause, false),
                    human_text(item.remedy, false)
                )?;
                if let Some(reason) = item.exemption_reason {
                    write!(
                        out,
                        " Exemption reason: {}",
                        human_text(&format!("{reason:?}"), false)
                    )?;
                }
                writeln!(out)?;
            }
            let footer = "Repository: https://github.com/jcfangc/boring-linter  |  Report an issue: https://github.com/jcfangc/boring-linter/issues/new";
            let color = out.is_terminal()
                && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
                && std::env::var_os("TERM")
                    .is_some_and(|value| value != "dumb" && !value.is_empty());
            if color {
                writeln!(out, "\x1b[37m{footer}\x1b[0m")
            } else {
                writeln!(out, "{footer}")
            }
        }
    }
}
