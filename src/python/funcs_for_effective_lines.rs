//! theme: effective_lines
//! Only an initial plain string in a Python documentation suite can be excluded.
use super::source_lines::normalize;
use crate::{Diagnostic, general::funcs_for_effective_lines::Counter};
use rustpython_ast::Visitor;
use rustpython_parser::{
    Mode, Parse, ParseError, Tok,
    ast::{self, Constant, Expr, Ranged, Stmt},
    lexer,
};
use std::{collections::BTreeMap, path::Path};
const SOURCE: &str = "<python>";

// boring:reason[69] Private AST spans distinguish actual documentation from executable string expressions.
#[derive(Default)]
struct Docs {
    // boring:reason[24] Hold one range per documented owner to exclude its tokens from the subsequent lexer pass.
    spans: BTreeMap<usize, usize>,
}
impl Docs {
    fn record(&mut self, body: &[Stmt]) {
        // Only the first expression of the module, class or function may be its docstring.
        if let Some(Stmt::Expr(stmt)) = body.first()
            && matches!(stmt.value.as_ref(),Expr::Constant(c) if matches!(c.value,Constant::Str(_)))
        {
            // Include the entire statement so parenthesized documentation contributes no delimiters.
            self.spans
                .insert(stmt.start().to_usize(), stmt.end().to_usize());
        }
    }
}
impl Visitor for Docs {
    // boring:reason[50] RustPython consumes statements as it walks nested owners.
    fn visit_stmt(&mut self, node: Stmt) {
        // Conditional suites and ordinary standalone strings are executable code.
        match &node {
            // Ordinary functions can declare documentation before any executable statement.
            Stmt::FunctionDef(stmt) => self.record(&stmt.body),
            // Async functions have the same first-statement semantics.
            Stmt::AsyncFunctionDef(stmt) => self.record(&stmt.body),
            // Class documentation is local to that class.
            Stmt::ClassDef(stmt) => self.record(&stmt.body),
            // Other statements can still contain nested declarations.
            _ => {}
        }
        self.generic_visit_stmt(node);
    }
}
pub fn review_effective_lines<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let text = normalize(source);
    // A physical upper bound below the threshold cannot produce a length finding.
    if text.lines().count() <= crate::consts::FILE_REVIEW_LIMIT {
        // Avoid constructing a second tree for short Python files in the default scan.
        // boring:reason[24] Short inputs have an empty result without allocating backing storage.
        return Ok(Vec::new());
    }
    let body = ast::Suite::parse(&text, SOURCE)?;
    let mut docs = Docs::default();
    docs.record(&body);
    // Locate class and function documentation before processing ordered tokens.
    for stmt in body {
        // Visit every nested definition, including those inside a branch.
        docs.visit_stmt(stmt);
    }
    let mut count = Counter::default();
    // Use lexer evidence so hashes inside literal text remain visible.
    for entry in lexer::lex(&text, Mode::Module) {
        // boring:reason[26] The parser pairs each token with its exact byte range.
        let (token, span) = entry.map_err(|error| ParseError {
            offset: error.location,
            error: rustpython_parser::ParseErrorType::Lexical(error.error),
            source_path: SOURCE.to_owned(),
        })?;
        let start = span.start().to_usize();
        // boring:reason[25] An AST docstring may include parentheses and adjacent string tokens.
        if docs
            .spans
            .range(..=start)
            .next_back()
            // boring:reason[26] BTreeMap returns the predecessor key and its exclusive range end together.
            .is_some_and(|(_, end)| start < *end)
        {
            // Ignore all tokens owned by this documentation statement.
            continue;
        }
        // The lexer distinguishes structural whitespace from literal content.
        // boring:reason[25] Lexer categories decide whether this span contributes any code.
        match token {
            // The shared header parser requires a genuine reason token.
            Tok::Comment(body) => count.header(&body),
            // Synthetic indentation and end markers occupy no code lines.
            Tok::Newline | Tok::NonLogicalNewline | Tok::Indent | Tok::Dedent | Tok::EndOfFile => {}
            // Count all other token spans, including multiline values.
            _ => count.code(&text, start, span.end().to_usize()),
        }
    }
    Ok(count.report(path, &text))
    // boring:reason[51] A call after the final token observes the complete file count.
}

#[cfg(test)]
mod tests_for_record;

#[cfg(test)]
mod tests_for_review_effective_lines;
#[cfg(test)]
mod tests_for_visit_stmt;
