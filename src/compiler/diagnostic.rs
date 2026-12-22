use serde::Serialize;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub severity: Severity,
    pub line: usize,
    pub column: usize,
    pub length: usize,
    pub code: &'static str,
    pub message: String,
    pub help: String,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{} {}", self.line, self.column, self.message)
    }
}

#[derive(Debug, Clone)]
pub struct Problem {
    pub start: usize,
    pub end: usize,
    pub code: &'static str,
    pub message: String,
}

impl Problem {
    pub fn new(start: usize, end: usize, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            start,
            end,
            code,
            message: message.into(),
        }
    }
}

fn help_for(code: &str) -> &'static str {
    match code {
        "javascript-keyword" => "Run 'nsc convert' to translate a whole JavaScript file.",
        "typescript-syntax" => "Remove it. NullScript has no types.",
        "unsupported-decorator" => "Call the function yourself instead.",
        "misplaced-static" => "Remove it, or move the function into a class.",
        "unclosed-bracket" => "Add the closing bracket.",
        "mismatched-bracket" => "Close the inner bracket first.",
        "unexpected-bracket" => "Remove it, or add the opening one.",
        "unterminated-string" => "Add the quote. For text on several lines, use backticks.",
        "unterminated-template" => "Add the backtick.",
        "unterminated-comment" => "Add '*/'.",
        "unterminated-regex" => "Add '/'.",
        "unclosed-element" => "Add the closing tag.",
        "unexpected-character" => "Remove it. It often comes from copied text.",
        _ => "",
    }
}

pub struct LineIndex<'a> {
    source: &'a str,
    starts: Vec<usize>,
}

impl<'a> LineIndex<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut starts = vec![0];
        starts.extend(
            source
                .bytes()
                .enumerate()
                .filter(|(_, byte)| *byte == b'\n')
                .map(|(index, _)| index + 1),
        );
        Self { source, starts }
    }

    fn line(&self, offset: usize) -> usize {
        self.starts.partition_point(|start| *start <= offset) - 1
    }

    fn utf16_column(&self, offset: usize) -> usize {
        self.source[self.starts[self.line(offset)]..offset]
            .encode_utf16()
            .count()
    }

    pub fn diagnostics(&self, mut problems: Vec<Problem>) -> Vec<Diagnostic> {
        problems.sort_by_key(|problem| problem.start);
        problems
            .into_iter()
            .map(|problem| Diagnostic {
                severity: Severity::Error,
                help: help_for(problem.code).to_string(),
                line: self.line(problem.start) + 1,
                column: self.utf16_column(problem.start) + 1,
                length: self.source[problem.start..problem.end]
                    .encode_utf16()
                    .count(),
                code: problem.code,
                message: problem.message,
            })
            .collect()
    }
}
