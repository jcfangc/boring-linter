//! PostgreSQL review over selected source files, without a database connection.
mod actions;
mod columns;
mod document;
mod implicit_actions;
mod lock_scope;
mod migration_structure;
mod operation_kind;
mod operation_path;
mod queries;
mod query_materialization;
mod relation_signature;
mod shared_writes;
mod sql_effect;
mod sql_pairing;
mod sqlx_offline;
mod update_evidence;
mod upsert;
mod write_clauses;

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::Path;

use boring_linter::{Diagnostic, Severity, general::LineReasons, git_worktree::is_sql, rust};
use sqlparser::ast::Statement;
use sqlparser::dialect::PostgreSqlDialect;
use sqlparser::parser::Parser;
use sqlparser::tokenizer::{Location, Token, TokenWithSpan, Tokenizer, Whitespace};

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
    upsert::OVERWRITE_RULE,
    write_clauses::FILTER_RULE,
    write_clauses::RETURNING_RULE,
    write_clauses::MUTATION_RULE,
    query_materialization::RULE,
    implicit_actions::RULE,
    update_evidence::OVERWRITE_RULE,
    update_evidence::UNGUARDED_RULE,
    lock_scope::RULE,
    shared_writes::SHARED_RULE,
    shared_writes::TEST_RULE,
    upsert::TARGET_RULE,
];

#[derive(Default)]
pub(crate) struct DatabaseSources {
    pub sql: bool,
    pub sqlx: bool,
    pub operation_sql: bool,
    pub business_sql: bool,
    pub concurrency_tests: bool,
    pub sql_pairing: bool,
    pub sqlx_offline: bool,
}

impl DatabaseSources {
    pub(crate) fn applicable(&self, number: u16) -> Option<bool> {
        // Only show a result when the selection contains the required evidence.
        match number {
            // Operation layout comes from the declared path.
            OPERATION_KIND_RULE | RELATION_SIGNATURE_RULE => Some(self.operation_sql),
            // Return contracts and shared writes concern production operations.
            write_clauses::RETURNING_RULE | shared_writes::SHARED_RULE => Some(self.business_sql),
            // Only a full Cargo worktree can establish that a test is missing.
            shared_writes::TEST_RULE => Some(self.concurrency_tests),
            // A missing companion can only be assessed with an eligible source.
            sql_pairing::RULE => Some(self.sql_pairing),
            // Offline checks require a matching Cargo context.
            sqlx_offline::RULE => Some(self.sqlx_offline),
            // Standalone SQL and embedded SQLx literals share one parser.
            // Keep the SQL fallback restricted to registered database checks.
            number if RULES.contains(&number) => Some(self.sql),
            // Other language checks determine their own applicability.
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
    // Partial inputs can show overlapping writes but cannot establish test coverage.
    if !full_scope && selected.contains(&shared_writes::TEST_RULE) {
        return Err(io::Error::other(
            "Rule 92 needs the complete worktree. Run without --staged or file selectors.",
        ));
    }
    let mut review = Review {
        selected,
        seen: HashMap::new(),
        findings: Vec::new(),
        shared_writes: shared_writes::SharedWrites::new(full_root),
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
        // Only full scans can prove another file is missing.
        if (relation_check || pairing_check || offline.is_some()) && full_scope {
            paths.iter().copied().filter(|path| is_sql(path)).collect()
        } else {
            // Isolated SQL checks need no index of companion paths.
            HashSet::new()
        };
    // Check both directions of SQL and Rust pairing over the same snapshot.
    let rust_paths: HashSet<&Path> = if pairing_check && full_scope {
        paths
            .iter()
            .copied()
            .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
            .collect()
    } else {
        // Partial scans may omit a valid Rust companion.
        HashSet::new()
    };
    // Preserve the selection's indices for both worktree and staged readers.
    for (index, &path) in paths.iter().enumerate() {
        // Only these two file types can supply static SQL.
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
        // A SQL file carries its own source locations and reasons.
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
        // Share metadata lookups across macros in this scan.
        if let Some(cache) = &mut offline {
            sources.sqlx_offline |=
                review.sqlx_offline(path, &source, &sqlx, cache, &companions)?;
        }
        sources.sql_pairing |= !sqlx.literals.is_empty() || !sqlx.external.is_empty();
        // Omit unrelated filesystem lookups in targeted reviews.
        if pairing_check {
            review.sql_pairing(path, &source, &sqlx, full_root, &companions);
        }
        // A dynamic statement or unresolved companion can refer to other tables.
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
        // Rust comments can explain only SQL that was extracted at a known site.
        if !sqlx.literals.is_empty() {
            sources.sql = true;
            sources.operation_sql |= operation_path::is_operation(path);
            sources.business_sql |= business;
            let reasons =
                LineReasons::new(&source, rust::line_comments(&source).map(|(line, _)| line));
            // Independent arguments do not share read/write adjacency.
            for (line, sql) in sqlx.literals {
                review.sql(path, &sql, Some((line, &reasons)));
            }
        }
    }
    review.finish_operation_kinds();
    review.finish_relation_signatures();
    sources.concurrency_tests = review.finish_shared_writes(full_root, paths)?;
    Ok((review.findings, sources))
}

struct Review<'a, 'cfg> {
    selected: &'cfg [u16],
    seen: HashMap<(&'static str, String), (&'a Path, usize)>,
    findings: Vec<Diagnostic<'a>>,
    operation_kinds: operation_kind::OperationKinds<'a>,
    relation_signatures: relation_signature::RelationSignatures<'a>,
    shared_writes: shared_writes::SharedWrites<'a, 'cfg>,
}

struct Site<'a, 's> {
    path: &'a Path,
    inline: Option<usize>,
    reasons: &'s LineReasons,
}

fn comment_line(token: &TokenWithSpan) -> Option<usize> {
    // Quoted text and block comments cannot authorize a local exemption.
    let Token::Whitespace(Whitespace::SingleLineComment { prefix, .. }) = &token.token else {
        return None;
    };
    (prefix == "--").then_some(token.span.start.line as usize)
}

fn normalize_token(token: &mut TokenWithSpan) -> bool {
    // Only unquoted identifiers use PostgreSQL's case folding.
    if let Token::Word(word) = &mut token.token
        && word.quote_style.is_none()
    {
        word.value.make_ascii_lowercase();
    }
    !matches!(token.token, Token::Whitespace(_))
}

fn next_start(parser: &mut Parser<'_>) -> Option<Location> {
    // Empty statements do not break read/write adjacency.
    while parser.consume_token(&Token::SemiColon) {}
    let next = parser.peek_token_ref();
    (next.token != Token::EOF).then_some(next.span.start)
}

// Let the grammar own internal delimiters, e.g. CREATE RULE ... DO (a; b;).
// A failed parse may have consumed the delimiter before reporting the error.
fn parse_next(parser: &mut Parser<'_>) -> Result<Statement, String> {
    let start = parser.index();
    // Keep parser errors distinct from a valid prefix followed by unknown syntax.
    let error = match parser.parse_statement() {
        // Only complete statements supply evidence to subsequent checks.
        // A final semicolon is optional at end of input.
        Ok(stmt) if matches!(parser.peek_token_ref().token, Token::SemiColon | Token::EOF) => {
            return Ok(stmt);
        }
        // Unconsumed input could change the effect of an otherwise valid statement.
        Ok(_) => format!("Unparsed SQL at {}", parser.peek_token_ref().span.start),
        // Keep the parser's explanation for unsupported or malformed input.
        Err(e) => format!("Cannot parse this SQL statement: {e}"),
    };
    // Recover from the first delimiter so later independent writes stay visible.
    while parser.index() > start {
        parser.prev_token();
    }
    // Strings, comments and dollar-quoted bodies cannot introduce delimiter tokens.
    while !matches!(parser.peek_token_ref().token, Token::SemiColon | Token::EOF) {
        parser.advance_token();
    }
    Err(error)
}

impl<'a> Review<'a, '_> {
    fn enabled(&self, number: u16) -> bool {
        self.selected.is_empty() || self.selected.contains(&number)
    }

    fn report(&mut self, site: &Site<'a, '_>, line: usize, number: u16, cause: String) {
        let line = site.inline.unwrap_or(line);
        // A table declaration requires structured evidence even with a local reason.
        if !self.enabled(number) || (number != 53 && site.reasons.contains(line, number)) {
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
        let sql_reasons = LineReasons::new(source, tokens.iter().filter_map(comment_line));
        let site = Site {
            path,
            inline: inline.map(|(line, _)| line),
            reasons: inline.map_or(&sql_reasons, |(_, comments)| comments),
        };
        let mut document = self.header(&site, &tokens);
        let mut reads = HashSet::new();
        // A lexer failure leaves an incomplete tail that cannot be reviewed as SQL.
        if error.is_some() {
            let end = tokens.iter().rposition(|t| t.token == Token::SemiColon);
            tokens.truncate(end.map_or(0, |i| i + 1));
        }
        tokens.retain_mut(normalize_token);
        let mut parser = Parser::new(&PostgreSqlDialect {}).with_tokens_with_locations(tokens);
        // Keep one parser for the input so nested statement lists stay intact.
        while let Some(start) = next_start(&mut parser) {
            // A coverage gap invalidates conclusions about the whole operation.
            match parse_next(&mut parser) {
                // A complete AST is shared by all selected rules.
                Ok(statement) => self.statement(&site, start, statement, &mut reads, &mut document),
                // Keep unrelated statements checkable after a syntax error.
                Err(cause) => self.parse_gap(&site, start, &mut reads, cause),
            }
        }
        // Only a complete input can establish that a declaration is unused.
        if let Some(error) = error {
            self.parse_gap(
                &site,
                error.location,
                &mut reads,
                format!("Incomplete SQL tokenization: {error}"),
            );
        } else {
            // Every remaining header entry lacks a matching declaration.
            self.unmatched_declarations(&site, document);
        }
    }

    fn parse_gap(
        &mut self,
        site: &Site<'a, '_>,
        at: Location,
        reads: &mut HashSet<String>,
        cause: String,
    ) {
        reads.clear();
        self.operation_kinds.unknown(site.path);
        self.relation_signatures.unknown(site.path);
        self.report(site, at.line as usize, 60, cause);
    }

    fn statement(
        &mut self,
        site: &Site<'a, '_>,
        start: Location,
        statement: Statement,
        reads: &mut HashSet<String>,
        document: &mut Document,
    ) {
        let line = start.line as usize;
        let previous = std::mem::take(reads);
        self.migration_structure(site, line, &statement);
        self.actions(site, start, &statement);
        self.operation_statement(site, line, &statement);
        self.relation_signatures.observe(site, line, &statement);
        // Schema declarations and transaction boundaries apply at statement level.
        match &statement {
            // New tables consume the matching header declaration.
            Statement::CreateTable(table) => self.create_table(site, line, table, document),
            // Existing tables only expose the columns touched by this migration.
            Statement::AlterTable(table) => self.alter_table(site, table, document),
            // A stored view needs a maintenance contract.
            // Ordinary views keep the query definition without a stored snapshot.
            Statement::CreateView(view) if view.materialized => {
                self.materialization(site, line, document, &view.name.to_string());
            }
            // The opener is the local review site for the transaction's scope.
            Statement::StartTransaction { .. } => {
                self.report(site, line, 58, "Explicit SQL transaction.".into())
            }
            // Remaining statements still participate in query-level analysis.
            _ => {}
        }
        self.queries(site, line, &statement, &previous, reads);
    }
}
