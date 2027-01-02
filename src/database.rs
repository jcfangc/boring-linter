// boring:reason[110] Keep parsing, statement routing and diagnostic offsets on the same SQL cursor. Individual operation checks already live in child modules.
//! PostgreSQL review over selected source files, without a database connection.
mod actions;
mod columns;
mod document;
mod funcs_for_relation_key;
mod funcs_for_row_filter;
mod implicit_actions;
mod lock_scope;
mod migration_structure;
mod operation_kind;
mod operation_path;
mod queries;
mod query_materialization;
mod read_scope;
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
pub(crate) use boring_linter::consts::DATABASE_RULES as RULES;

const PARTIAL: &str =
    "Rule 92 needs the complete worktree. Run without --staged or file selectors.";
const OPERATION_BASE: usize = 4;
const MIGRATIONS_DIR: &str = "migrations";
const TESTS_DIR: &str = "tests";
const DATABASES_DIR: &str = "databases";
const MANIFEST: &str = "Cargo.toml";
const RUST: &str = "rs";
const COMMENT: &str = "--";
const TABLE_RULE: u16 = 53;
const GAP: u16 = 60;
const TRANSACTION: u16 = 58;
const TRANSACTION_NOTICE: &str = "Explicit SQL transaction.";
const BOM: char = '\u{feff}';
const EMPTY: usize = 0;
const AFTER: usize = 1;

// Distinguish absent evidence from checks that ran without findings.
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

// Combine applicability evidence with the findings from the same snapshot.
#[derive(Default)]
pub(crate) struct ScanReport<'a> {
    pub(crate) diagnostics: Vec<Diagnostic<'a>>,
    pub(crate) database: DatabaseSources,
}

#[cfg(test)]
pub(crate) fn scan<'a>(
    paths: &[&'a Path],
    selected: &[u16],
    // boring:reason[50] The Copy option represents the full worktree boundary.
    full_root: Option<&Path>,
    // boring:reason[50] Move the test reader once into the snapshot parser.
    read: impl Fn(usize) -> io::Result<String>,
) -> io::Result<ScanReport<'a>> {
    // Parser-only callers have no additional index or worktree evidence.
    scan_snapshot(paths, selected, full_root, |_| Ok(false), read)
}

pub(crate) fn scan_snapshot<'a>(
    paths: &[&'a Path],
    selected: &[u16],
    // boring:reason[50] Copy the optional root view into each check that requires a full snapshot.
    full_root: Option<&Path>,
    // boring:reason[50] The manifest reader borrows the same snapshot for the entire scan.
    declared: impl Fn(&Path) -> io::Result<bool>,
    // boring:reason[50] Own the reader closure only for the lifetime of this scan.
    read: impl Fn(usize) -> io::Result<String>,
) -> io::Result<ScanReport<'a>> {
    let full_scope = full_root.is_some();
    // Partial inputs can show overlapping writes but cannot establish test coverage.
    if !full_scope && selected.contains(&shared_writes::TEST_RULE) {
        // Refuse a partial result before invoking the reader.
        return Err(io::Error::other(PARTIAL));
    }
    let mut review = Review {
        package_root: None,
        selected,
        // boring:reason[24] Keep one origin per distinct derivation across selected files to identify repeats.
        seen: HashMap::new(),
        // boring:reason[24] Return all selected findings together for stable sorting by the CLI.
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
    let offline = full_root
        .filter(|_| selected.is_empty() || selected.contains(&sqlx_offline::RULE))
        .filter(|root| root.join(MANIFEST).is_file())
        .map(sqlx_offline::OfflineCache::new);
    // Only full scans can prove another file is missing.
    let companions = if (relation_check || pairing_check || offline.is_some()) && full_scope {
        // boring:reason[24] Index SQL files once for repeated macro lookups across the selection.
        paths.iter().copied().filter(|path| is_sql(path)).collect()
    } else {
        // boring:reason[24] An empty index allocates no backing store for partial scans.
        HashSet::default()
    };
    // Check the reverse pairing only when the Rust inventory is complete.
    let rust_paths = if pairing_check && full_scope {
        // boring:reason[24] Retain one path per Rust source for constant-time reverse lookups.
        paths
            .iter()
            .copied()
            .filter(|path| path.extension().is_some_and(|ext| ext == RUST))
            .collect()
    } else {
        // boring:reason[24] An empty set avoids allocation when reverse pairing is unavailable.
        HashSet::default()
    };
    let mut snapshot = Snapshot {
        root: full_root,
        companions,
        rust_paths,
        offline,
        relation_check,
        pairing_check,
    };
    let resolve_boundary = |path: &'a Path| -> io::Result<Option<&'a Path>> {
        // Only ambiguous suffixes need additional manifest evidence.
        let directory = path.parent();
        // Resolve only the package boundary relevant to this suffix.
        let candidate = if directory
            .and_then(Path::file_name)
            .is_some_and(|part| part == MIGRATIONS_DIR)
        {
            // Layout markers above this owner are ordinary package names.
            directory.and_then(Path::parent)
        } else {
            // An operation has the fixed suffix databases/kind/relation/file.
            path.ancestors().nth(OPERATION_BASE)
        };
        let owner = candidate
            .filter(|owner| {
                // A package boundary matters only for paths that look like mirrors or relation names.
                owner.file_name().is_some_and(|part| part == TESTS_DIR)
                    || owner
                        .parent()
                        .and_then(Path::file_name)
                        .is_some_and(|part| part == DATABASES_DIR)
            })
            .map(|owner| {
                // Read the owning manifest from the same index or working copy as this statement.
                declared(&owner.join(MANIFEST)).map(|exists| exists.then_some(owner))
            })
            .transpose()?
            .flatten();
        Ok(owner)
    };
    // Preserve the original indices even when skipping unrelated files.
    for input in paths.iter().copied().enumerate().filter(|input| {
        // Only Rust or SQL files can supply a static statement.
        let path = input.1;
        is_sql(path) || path.extension().is_some_and(|ext| ext == RUST)
    }) {
        // Compute the declared layout once per selected source.
        let path = input.1;
        review.package_root = resolve_boundary(path)?;
        let declared_path = review
            .package_root
            .and_then(|owner| path.strip_prefix(owner).ok())
            .unwrap_or(path);
        let kind = operation_path::operation_kind(declared_path);
        let business = matches!(
            kind,
            Some(operation_path::OperationKind::Query | operation_path::OperationKind::Mutation)
        );
        // boring:reason[25] An isolated RETURNING review must not read unrelated files.
        if selected == [write_clauses::RETURNING_RULE] && !business {
            // The layout already excludes this source.
            continue;
        }
        let source =
            read(input.0).map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
        let file = Input {
            path,
            source: &source,
            business,
            operation: kind.is_some(),
        };
        // boring:reason[25] Only files supplying actual SQL contribute to parser applicability.
        if review.inspect(&file, &mut sources, &mut snapshot)? {
            // External references alone supply no parseable statement here.
            sources.sql = true;
            sources.operation_sql |= file.operation;
            sources.business_sql |= file.business;
        }
    }
    // A Rust reference may precede or follow its SQL input in the selection.
    if let Some(cache) = snapshot.offline {
        // Resolve deferred macros against the bytes supplied by this scan.
        review.finish_offline(cache)?;
    }
    review.finish_operation_kinds();
    review.finish_relation_signatures();
    sources.concurrency_tests = review.finish_shared_writes(full_root, paths)?;
    Ok(ScanReport {
        diagnostics: review.findings,
        database: sources,
    })
    // boring:reason[51] Cross-file checks consume the shared cache and accumulated evidence only after the last file.
}

// Complete file inventories and package metadata shared by this selection.
struct Snapshot<'a, 'cfg> {
    root: Option<&'cfg Path>,
    companions: HashSet<&'a Path>,
    rust_paths: HashSet<&'a Path>,
    offline: Option<sqlx_offline::OfflineCache<'a, 'cfg>>,
    relation_check: bool,
    pairing_check: bool,
}

// Keep the original path and its declared operation category with the source.
struct Input<'a, 's> {
    path: &'a Path,
    source: &'s str,
    business: bool,
    operation: bool,
}

// SQL embedded in Rust inherits the host line and comment policy.
struct Inline<'s> {
    line: usize,
    reasons: &'s LineReasons,
}

// Accumulate rule evidence across files from exactly one snapshot.
struct Review<'a, 'cfg> {
    package_root: Option<&'a Path>,
    selected: &'cfg [u16],
    seen: HashMap<queries::Expression, queries::Origin<'a>>,
    findings: Vec<Diagnostic<'a>>,
    operation_kinds: operation_kind::OperationKinds<'a>,
    relation_signatures: relation_signature::RelationSignatures<'a>,
    shared_writes: shared_writes::SharedWrites<'a, 'cfg>,
}

// Resolve local reasons against either SQL lines or host lines.
struct Site<'a, 's> {
    path: &'a Path,
    inline: Option<usize>,
    reasons: &'s LineReasons,
}

fn comment_line(token: &TokenWithSpan) -> Option<usize> {
    // Quoted text and block comments cannot authorize a local exemption.
    let Token::Whitespace(Whitespace::SingleLineComment { prefix, .. }) = &token.token else {
        // All other tokens are ineligible.
        return None;
    };
    let span = token.span;
    let start = span.start;
    (prefix == COMMENT).then_some(start.line as usize)
}

fn normalize_token(token: &mut TokenWithSpan) -> bool {
    // Only unquoted identifiers use PostgreSQL's case folding.
    if let Token::Word(word) = &mut token.token
        && word.quote_style.is_none()
    {
        // Preserve literal content and quoted identifiers exactly.
        word.value.make_ascii_lowercase();
    }
    !matches!(token.token, Token::Whitespace(_))
}

fn next_start(parser: &mut Parser<'_>) -> Option<Location> {
    // Empty statements do not break read/write adjacency.
    while parser.consume_token(&Token::SemiColon) {}
    let next = parser.peek_token_ref();
    let span = next.span;
    (next.token != Token::EOF).then_some(span.start)
}

// Let the grammar own internal delimiters, e.g. CREATE RULE ... DO (a; b;).
// A failed parse may have consumed the delimiter before reporting the error.
fn parse_next(parser: &mut Parser<'_>) -> Result<Statement, String> {
    let start = parser.index();
    // sqlparser accepts standalone TABLE through its query grammar only.
    let parsed = if parser.peek_keyword(sqlparser::keywords::Keyword::TABLE) {
        // Preserve set operations, ordering and limits on the whole query.
        parser.parse_query().map(Statement::Query)
    } else {
        // All other top-level forms use normal statement dispatch.
        parser.parse_statement()
    };
    // Keep parser errors distinct from a valid prefix followed by unknown syntax.
    let error = match parsed {
        // Only complete statements supply evidence to subsequent checks.
        // A final semicolon is optional at end of input.
        Ok(stmt) if matches!(parser.peek_token_ref().token, Token::SemiColon | Token::EOF) => {
            // Complete input is safe to share across rules.
            return Ok(stmt);
        }
        // Unconsumed input could change the effect of an otherwise valid statement.
        Ok(_) => format!("Unparsed SQL at {}", parser.peek_token_ref().span.start),
        // Keep the parser's explanation for unsupported or malformed input.
        Err(e) => format!("Cannot parse this SQL statement: {e}"),
    };
    // Recover from the first delimiter so later independent writes stay visible.
    while parser.index() > start {
        // Restore the start before looking for the next delimiter.
        parser.prev_token();
    }
    // Strings, comments and dollar-quoted bodies cannot introduce delimiter tokens.
    while !matches!(parser.peek_token_ref().token, Token::SemiColon | Token::EOF) {
        // Skip only the unsupported statement.
        parser.advance_token();
    }
    Err(error)
}

impl<'a> Review<'a, '_> {
    // Return whether this file supplied a standalone or embedded SQL input.
    fn inspect(
        &mut self,
        file: &Input<'a, '_>,
        sources: &mut DatabaseSources,
        snapshot: &mut Snapshot<'a, '_>,
    ) -> io::Result<bool> {
        let path = file.path;
        let source = file.source;
        // Standalone SQL already carries source locations.
        if is_sql(path) {
            // Companion absence requires a full worktree.
            let check_pair = snapshot.pairing_check && snapshot.root.is_some() && file.business;
            sources.sql_pairing |= check_pair;
            // Only an exact stem in this operation directory supplies the Rust half.
            if check_pair
                && !snapshot
                    .rust_paths
                    .contains(path.with_extension(RUST).as_path())
            {
                // Anchor a missing Rust half on its SQL source.
                self.orphan_sql(path);
            }
            // Hash the original bytes before SQL parsing strips a possible BOM.
            if let Some(cache) = &mut snapshot.offline {
                // Keep only the digest, never a second source buffer.
                cache.record(path, source);
            }
            self.sql(path, source, None);
            return Ok(true);
        }
        // Reuse the SQLx extraction for all host-side checks.
        let sqlx = rust::sqlx_sources(source)
            .map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
        sources.sqlx |= sqlx.used;
        let companions = &snapshot.companions;
        // An unresolved statement can name additional tables.
        if snapshot.relation_check
            && file.operation
            && let Some(root) = snapshot.root
            && (sqlx.opaque
                || sqlx.external.iter().any(|reference| {
                    // File references must resolve to the same operation.
                    !operation_path::references_companion(root, path, &reference.1, companions)
                }))
        {
            // Withhold exact relation conclusions for incomplete operations.
            self.relation_signatures.unknown(path);
        }
        // Files without static SQL need no comment index.
        if sqlx.literals.is_empty() && sqlx.external.is_empty() {
            // Opaque operations have already marked relation evidence incomplete.
            return Ok(false);
        }
        let reasons =
            LineReasons::new(source, rust::line_comments(source).map(|comment| comment.0));
        let site = Site {
            path,
            inline: None,
            reasons: &reasons,
        };
        sources.sql_pairing = true;
        // Only compile-time macros require query metadata.
        if let Some(cache) = &mut snapshot.offline {
            // Reuse host reasons for metadata, file pairing and embedded SQL.
            sources.sqlx_offline |= self.sqlx_offline(&site, &sqlx, cache, companions)?;
        }
        // Missing external companions require the full inventory.
        if snapshot.pairing_check {
            // Literal pairing remains checkable in a partial snapshot.
            self.sql_pairing(&site, &sqlx, snapshot.root, companions);
        }
        let has_literals = !sqlx.literals.is_empty();
        // Independent arguments cannot establish adjacent statements.
        for literal in sqlx.literals {
            // Attribute every embedded statement to the Rust literal.
            let host = Inline {
                line: literal.0,
                reasons: &reasons,
            };
            self.sql(path, &literal.1, Some(&host));
        }
        Ok(has_literals)
    }

    fn enabled(&self, number: u16) -> bool {
        self.selected.is_empty() || self.selected.contains(&number)
    }

    // boring:reason[50] Move the formatted cause into the diagnostic without cloning.
    fn report(&mut self, site: &Site<'a, '_>, line: usize, number: u16, cause: String) {
        let line = site.inline.unwrap_or(line);
        // A table declaration requires structured evidence even with a local reason.
        if !self.enabled(number) || (number != TABLE_RULE && site.reasons.contains(line, number)) {
            // Unselected or locally explained findings need no allocation.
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

    // boring:reason[50] The optional borrowed host mapping is Copy.
    fn sql(&mut self, path: &'a Path, source: &str, inline: Option<&Inline<'_>>) {
        let source = source.strip_prefix(BOM).unwrap_or(source);
        // boring:reason[24] Keep this input’s positioned tokens for header extraction and parser recovery.
        let mut tokens = Vec::new();
        let error = Tokenizer::new(&PostgreSqlDialect {}, source)
            .tokenize_with_location_into_buf(&mut tokens)
            .err();
        let sql_reasons;
        // Inline statements use only host comments and skip indexing SQL reasons.
        let reasons = match inline {
            // Host lines are independent of embedded newlines.
            Some(host) => host.reasons,
            // File comments must be recognized by the SQL lexer.
            None => {
                // Ignore comment-looking text in SQL strings.
                sql_reasons = LineReasons::new(source, tokens.iter().filter_map(comment_line));
                &sql_reasons
            }
        };
        let site = Site {
            path,
            inline: inline.map(|host| host.line),
            reasons,
        };
        let mut document = self.header(&site, &tokens);
        let mut complete = error.is_none();
        // boring:reason[24] Reuse the set of physical relations from the single preceding statement.
        let mut reads = HashSet::new();
        // A lexer failure leaves an incomplete tail that cannot be reviewed as SQL.
        if error.is_some() {
            // Keep only the prefix ending in a complete statement delimiter.
            let end = tokens.iter().rposition(|t| t.token == Token::SemiColon);
            tokens.truncate(end.map_or(EMPTY, |i| i + AFTER));
        }
        tokens.retain_mut(normalize_token);
        let mut parser = Parser::new(&PostgreSqlDialect {}).with_tokens_with_locations(tokens);
        // Keep one parser for the input so nested statement lists stay intact.
        while let Some(start) = next_start(&mut parser) {
            // boring:reason[25] Each parse result supplies either independent evidence or a coverage gap.
            match parse_next(&mut parser) {
                // A complete AST is shared by all selected rules.
                Ok(statement) => {
                    // Dispatch only fully parsed statements.
                    self.statement(&site, start, &statement, &mut reads, &mut document)
                }
                // Keep unrelated statements checkable after a syntax error.
                Err(cause) => {
                    // Later statements cannot prove a declaration absent from this gap.
                    complete = false;
                    self.parse_gap(&site, start, &mut reads, cause);
                }
            }
        }
        // Only a complete input can establish that a declaration is unused.
        if let Some(error) = error {
            // Anchor tokenizer failures on the failing token.
            self.parse_gap(
                &site,
                error.location,
                &mut reads,
                format!("Incomplete SQL tokenization: {error}"),
            );
        }
        // An unknown statement may account for an otherwise unmatched declaration.
        if complete {
            // Every remaining header entry lacks a matching declaration.
            self.unmatched_declarations(&site, document);
        }
        // boring:reason[51] Parser recovery and document completeness depend on every statement through the final token.
    }

    fn parse_gap(
        &mut self,
        site: &Site<'a, '_>,
        // boring:reason[50] Copy the parser position before recovery advances the cursor.
        at: Location,
        reads: &mut HashSet<String>,
        // boring:reason[50] Transfer the parser error to its diagnostic.
        cause: String,
    ) {
        reads.clear();
        self.operation_kinds.unknown(site.path);
        self.relation_signatures.unknown(site.path);
        self.report(site, at.line as usize, GAP, cause);
    }

    fn statement(
        &mut self,
        site: &Site<'a, '_>,
        // boring:reason[50] The statement start is a Copy location shared across AST checks.
        start: Location,
        statement: &Statement,
        reads: &mut HashSet<String>,
        document: &mut Document,
    ) {
        let line = start.line as usize;
        self.migration_structure(site, line, statement);
        self.actions(site, start, statement);
        self.operation_statement(site, line, statement);
        self.relation_signatures.observe(site, line, statement);
        // Schema declarations and transaction boundaries apply at statement level.
        match statement {
            // New tables consume the matching header declaration.
            Statement::CreateTable(table) => self.create_table(site, line, table, document),
            // Existing tables only expose the columns touched by this migration.
            Statement::AlterTable(table) => self.alter_table(site, table, document),
            // A stored view needs a maintenance contract.
            // Ordinary views keep the query definition without a stored snapshot.
            Statement::CreateView(view) if view.materialized => {
                // Stored results require a maintenance plan.
                self.materialization(site, line, document, &view.name.to_string());
            }
            // The opener is the local review site for the transaction's scope.
            Statement::StartTransaction { .. } => {
                // Attach the review to the transaction opener.
                self.report(site, line, TRANSACTION, TRANSACTION_NOTICE.into())
            }
            // Remaining statements still participate in query-level analysis.
            _ => {}
        }
        self.queries(site, line, statement, reads);
    }
}

#[cfg(test)]
mod tests_for_parse_next;

#[cfg(test)]
mod test_support_for_scan;

#[cfg(test)]
mod tests_for_applicable;
#[cfg(test)]
mod tests_for_comment_line;
#[cfg(test)]
mod tests_for_enabled;
#[cfg(test)]
mod tests_for_inspect;
#[cfg(test)]
mod tests_for_next_start;
#[cfg(test)]
mod tests_for_normalize_token;
#[cfg(test)]
mod tests_for_parse_gap;
#[cfg(test)]
mod tests_for_report;
#[cfg(test)]
mod tests_for_scan;
#[cfg(test)]
mod tests_for_scan_snapshot;
#[cfg(test)]
mod tests_for_sql;
#[cfg(test)]
mod tests_for_statement;
