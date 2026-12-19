//! PostgreSQL review over selected source files, without a database connection.
mod columns;
mod document;
mod queries;

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::Path;

use boring_linter::{Diagnostic, Severity, general::reason_number, git_worktree::is_sql, rust};
use sqlparser::ast::Statement;
use sqlparser::dialect::PostgreSqlDialect;
use sqlparser::parser::Parser;
use sqlparser::tokenizer::{Token, TokenWithSpan, Tokenizer, Whitespace};

use document::Document;
pub(crate) const RULES: std::ops::RangeInclusive<u16> = 53..=60;

pub(crate) fn scan<'a>(
    paths: &[&'a Path],
    selected: &[u16],
    read: impl Fn(usize) -> io::Result<String>,
) -> io::Result<(Vec<Diagnostic<'a>>, bool)> {
    let mut review = Review {
        selected,
        seen: HashMap::new(),
        findings: Vec::new(),
    };
    let mut applicable = false;
    for (index, &path) in paths.iter().enumerate() {
        if !is_sql(path) && path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source =
            read(index).map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
        if is_sql(path) {
            applicable = true;
            review.sql(path, &source, None);
            continue;
        }
        let literals = rust::sqlx_literals(&source)
            .map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
        if !literals.is_empty() {
            applicable = true;
            let reasons = Reasons::new(&source, rust::line_comments(&source).map(|(line, _)| line));
            for (line, sql) in literals {
                review.sql(path, &sql, Some((line, &reasons)));
            }
        }
    }
    Ok((review.findings, applicable))
}

// Only lexer-confirmed standalone comments may explain the next line.
#[derive(Default)]
struct Reasons(HashSet<(usize, u16)>);

impl Reasons {
    fn new(source: &str, comments: impl Iterator<Item = usize>) -> Self {
        let lines: Vec<_> = source.lines().collect();
        let mut reasons = Self::default();
        let mut pending = Vec::new();
        let mut last = 0;
        let mut indent = "";
        for line in comments {
            let Some(text) = lines.get(line - 1) else {
                continue;
            };
            let comment = text.trim_start();
            let Some(digits) = reason_number(comment) else {
                continue;
            };
            let Ok(number) = digits.parse::<u16>() else {
                continue;
            };
            if digits != number.to_string() || !RULES.contains(&number) {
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
        reasons
    }
}

struct Review<'a, 'cfg> {
    selected: &'cfg [u16],
    seen: HashMap<(&'static str, String), (&'a Path, usize)>,
    findings: Vec<Diagnostic<'a>>,
}

struct Site<'a, 's> {
    path: &'a Path,
    inline: Option<usize>,
    reasons: &'s Reasons,
}

impl<'a> Review<'a, '_> {
    fn report(&mut self, site: &Site<'a, '_>, line: usize, number: u16, cause: String) {
        let line = site.inline.unwrap_or(line);
        if (!self.selected.is_empty() && !self.selected.contains(&number))
            || (number != 53 && site.reasons.0.contains(&(line, number)))
        {
            return;
        }
        let rule = crate::rules::by_number(number).unwrap();
        self.findings.push(Diagnostic {
            path: site.path,
            line,
            rule: rule.code,
            cause,
            severity: Severity::Review,
            remedy: rule.requirements,
            exemption_reason: None,
        });
    }

    fn sql(&mut self, path: &'a Path, source: &str, inline: Option<(usize, &Reasons)>) {
        let source = source.strip_prefix('\u{feff}').unwrap_or(source);
        let mut tokens = Vec::new();
        let error = Tokenizer::new(&PostgreSqlDialect {}, source)
            .tokenize_with_location_into_buf(&mut tokens)
            .err();
        let comments = tokens.iter().filter_map(|token| {
            let Token::Whitespace(Whitespace::SingleLineComment { prefix, .. }) = &token.token
            else {
                return None;
            };
            (prefix == "--").then_some(token.span.start.line as usize)
        });
        let sql_reasons = Reasons::new(source, comments);
        let site = Site {
            path,
            inline: inline.map(|(line, _)| line),
            reasons: inline.map_or(&sql_reasons, |(_, comments)| comments),
        };
        let mut document = self.header(&site, &tokens);
        let mut statement = Vec::new();
        let mut reads = HashSet::new();
        // Semicolons in comments, quoted values and dollar bodies are never delimiters.
        for mut token in tokens {
            match &mut token.token {
                Token::Whitespace(_) => continue,
                Token::SemiColon => self.statement(
                    &site,
                    std::mem::take(&mut statement),
                    &mut reads,
                    &mut document,
                ),
                Token::Word(word) if word.quote_style.is_none() => {
                    word.value.make_ascii_lowercase();
                    statement.push(token);
                }
                _ => statement.push(token),
            }
        }
        if let Some(error) = error {
            self.report(
                &site,
                error.location.line as usize,
                60,
                format!("Incomplete SQL tokenization: {error}"),
            );
        } else {
            self.statement(&site, statement, &mut reads, &mut document);
            self.unmatched_declarations(&site, document);
        }
    }

    fn statement(
        &mut self,
        site: &Site<'a, '_>,
        tokens: Vec<TokenWithSpan>,
        reads: &mut HashSet<String>,
        document: &mut Document,
    ) {
        let Some(first) = tokens.first() else { return };
        let line = first.span.start.line as usize;
        let previous = std::mem::take(reads);
        let mut parser = Parser::new(&PostgreSqlDialect {}).with_tokens_with_locations(tokens);
        let statement = match parser.parse_statement() {
            Ok(stmt) if parser.peek_token().token == Token::EOF => stmt,
            Ok(_) => {
                return self.report(
                    site,
                    line,
                    60,
                    format!("Unparsed SQL at {}", parser.peek_token().span.start),
                );
            }
            Err(e) => {
                return self.report(
                    site,
                    line,
                    60,
                    format!("Cannot parse this SQL statement: {e}"),
                );
            }
        };
        match &statement {
            Statement::CreateTable(table) => self.create_table(site, line, table, document),
            Statement::AlterTable(table) => self.alter_table(site, table, document),
            Statement::CreateView(view) if view.materialized => {
                self.materialization(site, line, document, &view.name.to_string());
            }
            Statement::StartTransaction { .. } => {
                self.report(site, line, 58, "Explicit SQL transaction.".into())
            }
            _ => {}
        }
        self.queries(site, line, &statement, &previous, reads);
    }
}
