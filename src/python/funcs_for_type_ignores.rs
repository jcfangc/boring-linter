use std::borrow::Cow;
use std::path::Path;

use rustpython_parser::{Mode, Tok, lexer};

use crate::{Diagnostic, Severity};

pub fn check_type_ignores<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, lexer::LexicalError> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let source = if source.contains('\r') {
        Cow::Owned(source.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(source)
    };
    let mut findings = Vec::new();
    let mut previous_offset = 0;
    let mut line = 1;
    for token in lexer::lex(&source, Mode::Module) {
        let (Tok::Comment(comment), range) = token? else {
            continue;
        };
        let Some(directive) = ignore_directive(&comment) else {
            continue;
        };
        let offset = range.start().to_usize();
        line += source.as_bytes()[previous_offset..offset]
            .iter()
            .filter(|&&byte| byte == b'\n')
            .count();
        previous_offset = offset;
        findings.push(Diagnostic {
            rule: "PYTHON_TYPE_IGNORE",
            path,
            line,
            severity: Severity::Error,
            cause: format!("Type checking is suppressed by {directive}."),
            remedy: "Correct or narrow the type, or validate the value at the data boundary.",
            exemption_reason: None,
        });
    }
    Ok(findings)
}

fn ignore_directive(comment: &str) -> Option<&'static str> {
    let content = comment.strip_prefix('#')?;
    for (index, section) in content.split('#').enumerate() {
        let Some((family, suffix)) = section.trim_start().split_once(':') else {
            continue;
        };
        let Some(after) = suffix.trim_start().strip_prefix("ignore") else {
            continue;
        };
        let next = after.chars().next();
        let tool_boundary = next
            .is_none_or(|character| character.is_ascii_whitespace() || character == '[')
            && valid_rule_list(after, family == "type");
        match family {
            // CPython accepts a non-alphanumeric tag after a primary type ignore.
            "type"
                if tool_boundary || (index == 0 && next.is_some_and(|c| !c.is_alphanumeric())) =>
            {
                return Some("type: ignore");
            }
            "pyright" if tool_boundary => return Some("pyright: ignore"),
            _ => {}
        }
    }
    None
}

fn valid_rule_list(suffix: &str, allow_colon: bool) -> bool {
    let Some(list) = suffix.trim_start().strip_prefix('[') else {
        return true;
    };
    list.split_once(']').is_some_and(|(rules, _)| {
        rules.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(byte, b'_' | b'-' | b',' | b' ' | b'\t')
                || (allow_colon && byte == b':')
        })
    })
}
