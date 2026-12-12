use std::borrow::Cow;
use std::collections::BTreeSet;
use std::path::Path;

use rustpython_parser::ast::{self, Constant, Expr, Ranged, Stmt};
use rustpython_parser::{Mode, Parse, ParseError, Tok, lexer};

use crate::Diagnostic;
use crate::general::type_intent_boundaries::{
    IntentBoundaries, has_blank_line, indentation_level, intent_diagnostic,
};

pub fn check_intent_comments<'a>(
    path: &'a Path,
    source: &str,
    boundaries: &IntentBoundaries,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let source = if source.contains('\r') {
        Cow::Owned(source.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(source)
    };
    let syntax = ast::Suite::parse(&source, "<python source>")?;
    let mut scan = IntentScan {
        source: &source,
        boundaries,
        line_starts: std::iter::once(0)
            .chain(source.match_indices('\n').map(|(offset, _)| offset + 1))
            .collect(),
        missing: BTreeSet::new(),
    };
    scan.suite(&syntax, None, false, true);
    Ok(scan
        .missing
        .into_iter()
        .map(|line| intent_diagnostic(path, line, "PYTHON_INTENT_COMMENT"))
        .collect())
}

struct IntentScan<'a> {
    source: &'a str,
    boundaries: &'a IntentBoundaries,
    line_starts: Vec<usize>,
    missing: BTreeSet<usize>,
}

impl IntentScan<'_> {
    fn line(&self, offset: usize) -> usize {
        self.line_starts.partition_point(|&start| start <= offset)
    }

    fn line_start(&self, offset: usize) -> usize {
        self.line_starts[self.line(offset) - 1]
    }

    fn level(&self, offset: usize) -> Option<usize> {
        indentation_level(
            &self.source[self.line_start(offset)..offset],
            self.boundaries.indent_width,
        )
    }

    fn has_comment(&self, anchor: usize, after: usize) -> bool {
        let start = self.line_start(anchor);
        let Some(gap) = self.source.get(after..start) else {
            return false;
        };
        // A comment trailing another statement cannot document this candidate.
        let remaining = if after == self.line_start(after) {
            gap
        } else {
            gap.split_once('\n').map_or("", |(_, lines)| lines)
        };
        let level = self.level(anchor);
        let start_line = self.line(start);
        remaining
            .lines()
            .rev()
            .zip((1..start_line).rev())
            .skip_while(|(line, _)| line.trim().is_empty())
            .take_while(|(line, _)| line.trim_start().starts_with('#'))
            .any(|(line, number)| {
                let (prefix, text) = line.split_once('#').expect("comment prefix");
                indentation_level(prefix, self.boundaries.indent_width) == level
                    && self.is_explanatory_comment(number, text)
            })
    }

    fn is_explanatory_comment(&self, line: usize, text: &str) -> bool {
        let text = text.trim();
        let encoding_line = line == 1
            || (line == 2 && {
                let first = self.source[..self.line_starts[1]].trim();
                first.is_empty() || first.starts_with('#')
            });
        let name = text
            .split_once(':')
            .map_or(text, |(name, _)| name.trim_end());
        let directive = name.eq_ignore_ascii_case("noqa")
            || ["fmt:", "ruff:", "pylint:", "pyright:"]
                .iter()
                .any(|prefix| {
                    text == *prefix || (prefix.ends_with(':') && text.starts_with(prefix))
                })
            || text == "type: ignore"
            || text.starts_with("type: ignore[");
        !(directive
            || (line == 1 && text.starts_with('!'))
            || (encoding_line && (text.contains("coding:") || text.contains("coding="))))
            && text.chars().any(char::is_alphanumeric)
    }

    fn suite(
        &mut self,
        statements: &[Stmt],
        owner: Option<usize>,
        in_function: bool,
        supports_docstring: bool,
    ) {
        let mut previous: Option<&Stmt> = None;
        for statement in statements {
            let start = statement.range().start().to_usize();
            let anchor = decorated_start(statement).map_or(start, |offset| {
                let line_start = self.line_start(offset);
                let prefix = &self.source[line_start..offset];
                line_start + prefix.find('@').unwrap_or(prefix.len())
            });
            let previous_end = previous.map_or_else(
                || owner.map_or(0, |offset| self.line_start(offset)),
                |item| item.range().end().to_usize(),
            );
            let indentation = in_function
                && previous.is_none()
                && self.boundaries.indentation
                && owner
                    .and_then(|offset| self.level(offset))
                    .zip(self.level(start))
                    .is_some_and(|(outer, inner)| {
                        inner > outer && inner >= self.boundaries.indent_depth.get()
                    });
            let blank_line = in_function
                && previous.is_some()
                && self.boundaries.blank_line
                && self
                    .source
                    .get(previous_end..anchor)
                    .is_some_and(has_blank_line);
            let keyword = self.keyword_candidate(statement, start);
            let suite_doc =
                supports_docstring && previous.is_none() && is_documentation_statement(statement);
            if (indentation || blank_line || keyword)
                && !suite_doc
                && !has_docstring(statement)
                && !self.has_comment(anchor, previous_end)
            {
                self.missing.insert(self.line(start));
            }
            self.nested(statement, start, in_function);
            previous = Some(statement);
        }
    }

    fn keyword_candidate(&self, statement: &Stmt, start: usize) -> bool {
        let Some(rest) = self.source.get(start..) else {
            return false;
        };
        let word = rest
            .split(|character: char| {
                character.is_ascii() && !character.is_ascii_alphanumeric() && character != '_'
            })
            .next()
            .unwrap_or("");
        if !self
            .boundaries
            .keywords
            .iter()
            .any(|keyword| keyword == word)
        {
            return false;
        }
        match word {
            "match" => matches!(statement, Stmt::Match(_)),
            "type" => matches!(statement, Stmt::TypeAlias(_)),
            _ => lexer::lex(word, Mode::Module).next().is_some_and(
                |token| matches!(token, Ok((kind, _)) if !matches!(kind, Tok::Name { .. })),
            ),
        }
    }

    fn nested(&mut self, statement: &Stmt, start: usize, in_function: bool) {
        let owner = Some(start);
        let mut suite = |body: &[Stmt]| self.suite(body, owner, in_function, false);
        match statement {
            Stmt::FunctionDef(function) => self.suite(&function.body, owner, true, true),
            Stmt::AsyncFunctionDef(function) => self.suite(&function.body, owner, true, true),
            Stmt::ClassDef(class) => self.suite(&class.body, owner, false, true),
            Stmt::For(node) => {
                suite(&node.body);
                suite(&node.orelse);
            }
            Stmt::AsyncFor(node) => {
                suite(&node.body);
                suite(&node.orelse);
            }
            Stmt::While(node) => {
                suite(&node.body);
                suite(&node.orelse);
            }
            Stmt::If(node) => {
                suite(&node.body);
                suite(&node.orelse);
            }
            Stmt::With(node) => suite(&node.body),
            Stmt::AsyncWith(node) => suite(&node.body),
            Stmt::Match(node) => {
                for case in &node.cases {
                    suite(&case.body);
                }
            }
            Stmt::Try(node) => self.try_suites(
                owner,
                in_function,
                &node.body,
                &node.orelse,
                &node.finalbody,
                &node.handlers,
            ),
            Stmt::TryStar(node) => self.try_suites(
                owner,
                in_function,
                &node.body,
                &node.orelse,
                &node.finalbody,
                &node.handlers,
            ),
            _ => {}
        }
    }

    fn try_suites(
        &mut self,
        owner: Option<usize>,
        in_function: bool,
        body: &[Stmt],
        otherwise: &[Stmt],
        finalbody: &[Stmt],
        handlers: &[ast::ExceptHandler],
    ) {
        self.suite(body, owner, in_function, false);
        for ast::ExceptHandler::ExceptHandler(handler) in handlers {
            self.suite(
                &handler.body,
                Some(handler.range.start().to_usize()),
                in_function,
                false,
            );
        }
        self.suite(otherwise, owner, in_function, false);
        self.suite(finalbody, owner, in_function, false);
    }
}

fn decorated_start(statement: &Stmt) -> Option<usize> {
    let decorators = match statement {
        Stmt::ClassDef(node) => &node.decorator_list,
        Stmt::FunctionDef(node) => &node.decorator_list,
        Stmt::AsyncFunctionDef(node) => &node.decorator_list,
        _ => return None,
    };
    decorators
        .first()
        .map(|item| item.range().start().to_usize())
}

fn has_docstring(statement: &Stmt) -> bool {
    let body = match statement {
        Stmt::ClassDef(class) => &class.body,
        Stmt::FunctionDef(function) => &function.body,
        Stmt::AsyncFunctionDef(function) => &function.body,
        _ => return false,
    };
    body.first().is_some_and(is_documentation_statement)
}

fn is_documentation_statement(statement: &Stmt) -> bool {
    let Stmt::Expr(expression) = statement else {
        return false;
    };
    matches!(expression.value.as_ref(), Expr::Constant(value)
        if matches!(&value.value, Constant::Str(text) if text.chars().any(char::is_alphanumeric)))
}
