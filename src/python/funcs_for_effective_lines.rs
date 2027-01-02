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
mod tests_for_record {
    use super::*;
    const OWNER: &str = "parser.py";
    const DOC: &str = "('one' 'two')\n";
    const BYTES: &str = "b'not docs'";
    #[test]
    fn an_initial_byte_string_does_not_document_a_module() {
        let mut docs = Docs::default();
        docs.record(&ast::Suite::parse(BYTES, OWNER).unwrap());
        assert!(docs.spans.is_empty());
        // boring:reason[51] The byte string candidate has to be inspected before its span can be rejected.
    }
    proptest::proptest! {
        #[test]
        fn doc_ranges_are_statement_ranges(indent in 0..20usize){
            let text=format!("{}{DOC}","\n".repeat(indent));
            let mut docs=Docs::default();
            docs.record(&ast::Suite::parse(&text,OWNER).unwrap());
            assert_eq!(docs.spans.get(&indent),Some(&(text.trim_end().len())));
        }
    }
}

#[cfg(test)]
mod tests_for_visit_stmt {
    use super::*;
    const FILE: &str = "nested.py";
    const FIRST_STMT: usize = 0;
    const EXAMPLE: &str =
        "class C:\n    'docs'\n    async def f(self):\n        'docs'\n        'ordinary'\n";
    #[test]
    fn nested_owners_exclude_one_string_each() {
        let mut docs = Docs::default();
        docs.visit_stmt(ast::Suite::parse(EXAMPLE, FILE).unwrap().remove(FIRST_STMT));
        assert_eq!(docs.spans.len(), 2);
        // boring:reason[51] The nested owner completes the range set before counting both docs.
    }
    proptest::proptest! {
        #[test]
        fn arbitrary_initial_branch_strings_are_not_documentation(name in "[a-z]{1,8}"){
            let mut docs=Docs::default();
            docs.visit_stmt(ast::Suite::parse(&format!("if ready:\n    '{name}'"),FILE).unwrap().remove(FIRST_STMT));
            assert!(docs.spans.is_empty());
        // boring:reason[51] The byte string candidate has to be inspected before its span can be rejected.
        }
    }
}
#[cfg(test)]
mod tests_for_review_effective_lines {
    use super::*;
    const TEST: &str = "example.py";
    const PASS: &str = "pass\n";
    const DOC: &str = "def run():\n    (\"doc\"\n     \"string\")\n    pass\n";
    #[test]
    fn parenthesized_documentation_is_ignored() {
        let text = format!("{DOC}{}", PASS.repeat(398));
        assert!(
            review_effective_lines(Path::new(TEST), &text)
                .unwrap()
                .is_empty()
        );
    }
    proptest::proptest! {
        #![proptest_config(proptest::test_runner::Config::with_cases(10))]
        #[test]
        fn blank_lines_and_pure_comments_do_not_change_the_count(n in 0..60usize){
            let source=format!("{}{}","# note\n\n".repeat(n),PASS.repeat(401));
            let findings=review_effective_lines(Path::new(TEST),&source).unwrap();
            assert_eq!(findings[0].line,n*2+1);
        }
    }
}
