//! theme: intent_comments
//! Use Python token boundaries to distinguish actual comments from string content at a logic boundary.

use super::source_lines::{SourceLines, normalize};
use std::collections::BTreeSet;
use std::path::Path;

use rustpython_parser::ast::{self, Constant, Expr, Ranged, Stmt};
use rustpython_parser::{Mode, Parse, ParseError, Tok, lexer};

use crate::Diagnostic;
use crate::general::type_intent_boundaries::{
    IntentBoundaries, has_blank_line, has_intent_text, indentation_level, intent_diagnostic,
};

const PREFIX: &str = "comment prefix";
const INPUT: &str = "<python source>";
const RULE: &str = "PYTHON_INTENT_COMMENT";
const ORIGIN: usize = 0;
const FIRST: usize = 1;
const COMMENT: char = '#';
const NEWLINE: char = '\n';
const UNDERSCORE: char = '_';
const MATCH: &str = "match";
const TYPE: &str = "type";

pub fn check_intent_comments<'a>(
    path: &'a Path,
    source: &str,
    boundaries: &IntentBoundaries,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = normalize(source);
    // boring:reason[24] Keep one offset per decorator, not a copy of the complete token stream.
    let mut decorators = BTreeSet::new();
    let mut logical_start = true;
    let tokens = lexer::lex(&source, Mode::Module).filter(|item| {
        // Propagate lexer errors through the parser's normal error path.
        let Ok(entry) = item else {
            // Do not discard malformed input as trivia.
            return true;
        };
        // Mirror Suite::parse's trivia filtering while retaining logical line boundaries.
        match &entry.0 {
            // Continuation lines inside parentheses never start another decorator.
            Tok::Comment(_) | Tok::NonLogicalNewline => return false,
            // A completed statement starts another logical line.
            Tok::Newline => logical_start = true,
            // Structural indentation precedes the first token.
            Tok::Indent | Tok::Dedent => {}
            // Matrix multiplication has a left operand on the same logical line.
            // Only a leading at-sign can introduce a decorator.
            Tok::At if logical_start => {
                // AST decorator ranges may omit surrounding parentheses.
                decorators.insert(entry.1.start().to_usize());
                logical_start = false;
            }
            // Any other significant token starts the expression.
            _ => logical_start = false,
        }
        true
    });
    let syntax = ast::Suite::parse_tokens(tokens, INPUT)?;
    let mut scan = IntentScan {
        source: &source,
        boundaries,
        decorators,
        line_starts: SourceLines::new(&source),
        // boring:reason[24] Merge overlapping triggers at the same source line in diagnostic order.
        missing: BTreeSet::new(),
    };
    scan.suite(&syntax, None, false, true);
    // boring:reason[24] The public check returns one owned diagnostic per missing line.
    Ok(scan
        .missing
        .into_iter()
        .map(|line| intent_diagnostic(path, line, RULE))
        .collect())
    // boring:reason[51] The token index moves into the scan, whose results are consumed after visiting every suite.
}

/// Retain normalized offsets across nested suites and deduplicate their findings.
struct IntentScan<'a> {
    source: &'a str,
    boundaries: &'a IntentBoundaries,
    line_starts: SourceLines,
    decorators: BTreeSet<usize>,
    missing: BTreeSet<usize>,
}

impl IntentScan<'_> {
    fn level(&self, offset: usize) -> Option<usize> {
        let boundaries = self.boundaries;
        indentation_level(
            &self.source[self.line_starts.start(offset)..offset],
            boundaries.indent_width,
        )
    }

    fn has_comment(&self, anchor: usize, after: usize) -> bool {
        let start = self.line_starts.start(anchor);
        // Two statements can occupy one physical line.
        let Some(gap) = self.source.get(after..start) else {
            // An overlapping range has no standalone comment.
            return false;
        };
        // A trailing comment on the previous statement belongs to that statement.
        let remaining = if after == self.line_starts.start(after) {
            // A suite can begin at the file origin.
            gap
        // Skip the partial line left over after the preceding statement.
        } else {
            // Only whole lines can introduce the next block.
            gap.split_once(NEWLINE)
                .map(|parts| parts.1)
                .unwrap_or_default()
        };
        let level = self.level(anchor);
        let start_line = self.line_starts.line(start);
        let boundaries = self.boundaries;
        remaining
            .lines()
            .rev()
            .enumerate()
            .skip_while(|entry| entry.1.trim().is_empty())
            .take_while(|entry| entry.1.trim_start().starts_with(COMMENT))
            .any(|entry| {
                // Count blank lines too when locating an encoding declaration.
                let number = start_line - entry.0 - FIRST;
                let parts = entry.1.split_once(COMMENT).expect(PREFIX);
                indentation_level(parts.0, boundaries.indent_width) == level
                    && self.is_explanatory_comment(number, parts.1)
            })
    }

    fn is_explanatory_comment(&self, line: usize, text: &str) -> bool {
        let first = self.source.lines().next().unwrap_or_default();
        crate::general::funcs_for_comment_intent::python_explanation(first, line, text)
    }

    fn suite(
        &mut self,
        statements: &[Stmt],
        // boring:reason[50] Copy the optional byte offset into child suites without retaining the parent AST.
        owner: Option<usize>,
        in_function: bool,
        supports_docstring: bool,
    ) {
        let boundaries = self.boundaries;
        let first_body = owner.map_or(ORIGIN, |offset| self.line_starts.start(offset));
        // The previous statement's AST end excludes its trailing comment.
        for entry in statements.iter().enumerate() {
            // The first statement has no preceding sibling.
            let statement = entry.1;
            let previous = entry
                .0
                .checked_sub(FIRST)
                .and_then(|index| statements.get(index));
            let start = statement.range().start().to_usize();
            let anchor = decorated_start(statement)
                .and_then(|offset| self.decorators.range(..=offset).next_back().copied())
                .unwrap_or(start);
            let previous_end = previous.map_or(first_body, |item| item.range().end().to_usize());
            let indentation = in_function
                && previous.is_none()
                && boundaries.indentation
                && owner
                    .and_then(|offset| self.level(offset))
                    .zip(self.level(start))
                    .is_some_and(|levels| {
                        // Only a deeper suite at the configured depth starts a block.
                        levels.1 > levels.0 && levels.1 >= boundaries.indent_depth.get()
                    });
            let blank_line = in_function
                && previous.is_some()
                && boundaries.blank_line
                && self
                    .source
                    .get(previous_end..anchor)
                    .is_some_and(has_blank_line);
            let keyword = self.keyword_candidate(statement, start);
            let suite_doc =
                supports_docstring && previous.is_none() && is_documentation_statement(statement);
            // boring:reason[25] Each statement has independent declaration, suite and comment evidence.
            if (indentation || blank_line || keyword)
                && !suite_doc
                && !has_docstring(statement)
                && !self.has_comment(anchor, previous_end)
            {
                // Report the declaration line, not its decorator.
                self.missing.insert(self.line_starts.line(start));
            }
            self.nested(statement, start, in_function);
        }
    }

    fn keyword_candidate(&self, statement: &Stmt, start: usize) -> bool {
        // Slice only at AST-provided byte offsets.
        let Some(rest) = self.source.get(start..) else {
            // A missing token cannot establish a keyword.
            return false;
        };
        let word = rest
            .split(|character: char| {
                // Non-ASCII identifier suffixes must remain attached to their prefix.
                character.is_ascii()
                    && !character.is_ascii_alphanumeric()
                    && character != UNDERSCORE
            })
            .next()
            .unwrap_or_default();
        let boundaries = self.boundaries;
        // Unconfigured words never create a declaration boundary.
        if !boundaries.keywords.iter().any(|keyword| keyword == word) {
            // Avoid lexing ordinary statements.
            return false;
        }
        // Python soft keywords depend on the complete statement context.
        match word {
            // A variable named match is an ordinary identifier.
            MATCH => matches!(statement, Stmt::Match(_)),
            // Only the type alias syntax uses the type keyword.
            TYPE => matches!(statement, Stmt::TypeAlias(_)),
            // Reject configured identifiers that are not language keywords.
            _ => lexer::lex(word, Mode::Module)
                .next()
                .is_some_and(|token| token.is_ok_and(|entry| !matches!(entry.0, Tok::Name { .. }))),
        }
    }

    fn nested(&mut self, statement: &Stmt, start: usize, in_function: bool) {
        let owner = Some(start);
        // Each statement kind owns a distinct set of child suites.
        match statement {
            // Functions allow docstrings and layout hints.
            Stmt::FunctionDef(function) => self.suite(&function.body, owner, true, true),
            // Async functions share function boundaries.
            Stmt::AsyncFunctionDef(function) => self.suite(&function.body, owner, true, true),
            // Class bodies do not inherit enclosing function layout checks.
            Stmt::ClassDef(class) => self.suite(&class.body, owner, false, true),
            // The exhaustion branch starts a separate suite.
            Stmt::For(node) => {
                // The main body and fallback have separate first statements.
                self.suite(&node.body, owner, in_function, false);
                self.suite(&node.orelse, owner, in_function, false);
            }
            // Asynchronous exhaustion has the same layout.
            Stmt::AsyncFor(node) => {
                // The main body and fallback have separate first statements.
                self.suite(&node.body, owner, in_function, false);
                self.suite(&node.orelse, owner, in_function, false);
            }
            // A while loop can also have an else branch.
            Stmt::While(node) => {
                // The main body and fallback have separate first statements.
                self.suite(&node.body, owner, in_function, false);
                self.suite(&node.orelse, owner, in_function, false);
            }
            // Each alternative begins a new statement sequence.
            Stmt::If(node) => {
                // The main body and fallback have separate first statements.
                self.suite(&node.body, owner, in_function, false);
                self.suite(&node.orelse, owner, in_function, false);
            }
            // Context entry opens a suite without a docstring.
            Stmt::With(node) => self.suite(&node.body, owner, in_function, false),
            // Async context entry also preserves function context.
            Stmt::AsyncWith(node) => self.suite(&node.body, owner, in_function, false),
            // Case suites cannot borrow documentation from one another.
            Stmt::Match(node) => {
                // Visit every arm independently.
                for case in &node.cases {
                    // The case body begins inside the match statement.
                    self.suite(&case.body, owner, in_function, false);
                }
            }
            // Visit normal control flow and each exception path.
            Stmt::Try(node) => self.try_suites(
                owner,
                in_function,
                &node.body,
                &node.orelse,
                &node.finalbody,
                &node.handlers,
            ),
            // Exception groups also allow else and finally.
            Stmt::TryStar(node) => self.try_suites(
                owner,
                in_function,
                &node.body,
                &node.orelse,
                &node.finalbody,
                &node.handlers,
            ),
            // Leaf statements have no child suite.
            _ => {}
        }
    }

    fn try_suites(
        &mut self,
        // boring:reason[50] Copy the optional byte offset into child suites without retaining the parent AST.
        owner: Option<usize>,
        in_function: bool,
        body: &[Stmt],
        otherwise: &[Stmt],
        finalbody: &[Stmt],
        handlers: &[ast::ExceptHandler],
    ) {
        self.suite(body, owner, in_function, false);
        // A handler is anchored at its own except line.
        for ast::ExceptHandler::ExceptHandler(handler) in handlers {
            // The handler head owns the indentation of its body.
            let range = handler.range;
            self.suite(
                &handler.body,
                Some(range.start().to_usize()),
                in_function,
                false,
            );
        }
        self.suite(otherwise, owner, in_function, false);
        self.suite(finalbody, owner, in_function, false);
    }
}

fn decorated_start(statement: &Stmt) -> Option<usize> {
    // Only definitions may have decorators.
    let decorators = match statement {
        // Class decorators precede the declaration.
        Stmt::ClassDef(node) => &node.decorator_list,
        // Function decorators precede the signature.
        Stmt::FunctionDef(node) => &node.decorator_list,
        // Async decorators precede the async token.
        Stmt::AsyncFunctionDef(node) => &node.decorator_list,
        // Other statements are their own anchors.
        _ => return None,
    };
    decorators
        .first()
        .map(|item| item.range().start().to_usize())
}

fn has_docstring(statement: &Stmt) -> bool {
    // A leading string documents only a class or function.
    let body = match statement {
        // Inspect the first statement in the class namespace.
        Stmt::ClassDef(class) => &class.body,
        // Function docs must be first.
        Stmt::FunctionDef(function) => &function.body,
        // Async functions support the same documentation form.
        Stmt::AsyncFunctionDef(function) => &function.body,
        // A string in a control block is an ordinary expression.
        _ => return false,
    };
    body.first().is_some_and(is_documentation_statement)
}

fn is_documentation_statement(statement: &Stmt) -> bool {
    // Only bare expression statements can be docstrings.
    let Stmt::Expr(expression) = statement else {
        // Assignments and imports cannot supply documentation.
        return false;
    };
    matches!(expression.value.as_ref(), Expr::Constant(value)
        if matches!(&value.value, Constant::Str(text) if has_intent_text(text)))
}

#[cfg(test)]
mod test_support_for_check_intent_comments;

#[cfg(test)]
mod tests_for_check_intent_comments;

#[cfg(test)]
mod tests_for_level;

#[cfg(test)]
mod tests_for_has_comment;

#[cfg(test)]
mod tests_for_is_explanatory_comment;

#[cfg(test)]
mod tests_for_suite;

#[cfg(test)]
mod tests_for_keyword_candidate;

#[cfg(test)]
mod tests_for_nested;

#[cfg(test)]
mod tests_for_try_suites;

#[cfg(test)]
mod tests_for_decorated_start;

#[cfg(test)]
mod tests_for_has_docstring;

#[cfg(test)]
mod tests_for_is_documentation_statement;
