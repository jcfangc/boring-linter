//! PostgreSQL review over selected source files, without a database connection.
mod columns;
mod document;
mod migration_structure;
mod operation_kind;
mod operation_path;
mod queries;
mod relation_signature;
mod sql_effect;
mod sql_pairing;
mod sqlx_offline;
mod upsert;
mod write_clauses;

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::Path;

use boring_linter::{Diagnostic, Severity, general::LineReasons, git_worktree::is_sql, rust};
use sqlparser::ast::Statement;
use sqlparser::dialect::PostgreSqlDialect;
use sqlparser::parser::Parser;
use sqlparser::tokenizer::{Token, TokenWithSpan, Tokenizer, Whitespace};

use document::Document;
const OPERATION_KIND_RULE: u16 = operation_kind::RULE;
const RELATION_SIGNATURE_RULE: u16 = relation_signature::RULE;
pub(crate) const RULES: &[u16] = &[
    53,
    54,
    55,
    56,
    57,
    58,
    59,
    60,
    OPERATION_KIND_RULE,
    RELATION_SIGNATURE_RULE,
    sql_pairing::RULE,
    sqlx_offline::RULE,
    migration_structure::RULE,
    upsert::RULE,
    write_clauses::FILTER_RULE,
    write_clauses::RETURNING_RULE,
];

#[derive(Default)]
pub(crate) struct DatabaseSources {
    pub sql: bool,
    pub sqlx: bool,
    pub operation_sql: bool,
    pub business_sql: bool,
    pub sql_pairing: bool,
    pub sqlx_offline: bool,
}

impl DatabaseSources {
    pub(crate) fn applicable(&self, number: u16) -> Option<bool> {
        match number {
            OPERATION_KIND_RULE | RELATION_SIGNATURE_RULE => Some(self.operation_sql),
            write_clauses::RETURNING_RULE => Some(self.business_sql),
            sql_pairing::RULE => Some(self.sql_pairing),
            sqlx_offline::RULE => Some(self.sqlx_offline),
            number if RULES.contains(&number) => Some(self.sql),
            _ => None,
        }
    }
}

pub(crate) fn scan<'a>(
    paths: &[&'a Path],
    selected: &[u16],
    full_root: Option<&Path>,
    read: impl Fn(usize) -> io::Result<String>,
) -> io::Result<(Vec<Diagnostic<'a>>, DatabaseSources)> {
    let full_scope = full_root.is_some();
    let mut review = Review {
        selected,
        seen: HashMap::new(),
        findings: Vec::new(),
        operation_kinds: operation_kind::OperationKinds::new(
            full_scope && (selected.is_empty() || selected.contains(&operation_kind::RULE)),
        ),
        relation_signatures: relation_signature::RelationSignatures::new(
            selected.is_empty() || selected.contains(&RELATION_SIGNATURE_RULE),
            full_scope,
        ),
    };
    let mut sources = DatabaseSources::default();
    let relation_check = selected.is_empty() || selected.contains(&RELATION_SIGNATURE_RULE);
    let pairing_check = selected.is_empty() || selected.contains(&sql_pairing::RULE);
    let mut offline = full_root
        .filter(|root| root.join("Cargo.toml").is_file())
        .filter(|_| selected.is_empty() || selected.contains(&sqlx_offline::RULE))
        .map(sqlx_offline::OfflineCache::new);
    let companions: HashSet<&Path> =
        if (relation_check || pairing_check || offline.is_some()) && full_scope {
            paths.iter().copied().filter(|path| is_sql(path)).collect()
        } else {
            HashSet::new()
        };
    let rust_paths: HashSet<&Path> = if pairing_check && full_scope {
        paths
            .iter()
            .copied()
            .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
            .collect()
    } else {
        HashSet::new()
    };
    for (index, &path) in paths.iter().enumerate() {
        if !is_sql(path) && path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let business = operation_path::is_business_operation(path);
        // An isolated RETURNING check needs no SQL or Rust outside business operations.
        if selected == [write_clauses::RETURNING_RULE] && !business {
            continue;
        }
        let source =
            read(index).map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
        if is_sql(path) {
            sources.sql = true;
            sources.operation_sql |= operation_path::is_operation(path);
            sources.business_sql |= business;
            let check_pair = pairing_check && full_scope && business;
            sources.sql_pairing |= check_pair;
            // A partial scan can omit the Rust half of an operation.
            if check_pair && !rust_paths.contains(path.with_extension("rs").as_path()) {
                review.orphan_sql(path);
            }
            review.sql(path, &source, None);
            continue;
        }
        let sqlx = rust::sqlx_sources(&source)
            .map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
        sources.sqlx |= sqlx.used;
        if let Some(cache) = &mut offline {
            sources.sqlx_offline |=
                review.sqlx_offline(path, &source, &sqlx, cache, &companions)?;
        }
        sources.sql_pairing |= !sqlx.literals.is_empty() || !sqlx.external.is_empty();
        if pairing_check {
            review.sql_pairing(path, &source, &sqlx, full_root, &companions);
        }
        if relation_check
            && let Some(root) = full_root
            && operation_path::is_operation(path)
            && (sqlx.opaque
                || sqlx.external.iter().any(|(_, reference)| {
                    !operation_path::references_companion(root, path, reference, &companions)
                }))
        {
            review.relation_signatures.unknown(path);
        }
        if !sqlx.literals.is_empty() {
            sources.sql = true;
            sources.operation_sql |= operation_path::is_operation(path);
            sources.business_sql |= business;
            let reasons =
                LineReasons::new(&source, rust::line_comments(&source).map(|(line, _)| line));
            for (line, sql) in sqlx.literals {
                review.sql(path, &sql, Some((line, &reasons)));
            }
        }
    }
    review.finish_operation_kinds();
    review.finish_relation_signatures();
    Ok((review.findings, sources))
}

struct Review<'a, 'cfg> {
    selected: &'cfg [u16],
    seen: HashMap<(&'static str, String), (&'a Path, usize)>,
    findings: Vec<Diagnostic<'a>>,
    operation_kinds: operation_kind::OperationKinds<'a>,
    relation_signatures: relation_signature::RelationSignatures<'a>,
}

struct Site<'a, 's> {
    path: &'a Path,
    inline: Option<usize>,
    reasons: &'s LineReasons,
}

impl<'a> Review<'a, '_> {
    fn report(&mut self, site: &Site<'a, '_>, line: usize, number: u16, cause: String) {
        let line = site.inline.unwrap_or(line);
        if (!self.selected.is_empty() && !self.selected.contains(&number))
            || (number != 53 && site.reasons.contains(line, number))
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

    fn sql(&mut self, path: &'a Path, source: &str, inline: Option<(usize, &LineReasons)>) {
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
        let sql_reasons = LineReasons::new(source, comments);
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
            self.operation_kinds.unknown(path);
            self.relation_signatures.unknown(path);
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
                self.operation_kinds.unknown(site.path);
                self.relation_signatures.unknown(site.path);
                return self.report(
                    site,
                    line,
                    60,
                    format!("Unparsed SQL at {}", parser.peek_token().span.start),
                );
            }
            Err(e) => {
                self.operation_kinds.unknown(site.path);
                self.relation_signatures.unknown(site.path);
                return self.report(
                    site,
                    line,
                    60,
                    format!("Cannot parse this SQL statement: {e}"),
                );
            }
        };
        self.migration_structure(site, line, &statement);
        self.upserts(site, &statement);
        self.write_clauses(site, &statement);
        self.operation_statement(site, line, &statement);
        self.relation_signatures.observe(site, line, &statement);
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
