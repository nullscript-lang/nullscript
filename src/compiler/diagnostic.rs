use serde::Serialize;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub line: usize,
    pub column: usize,
    pub length: usize,
    pub code: &'static str,
    pub message: String,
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
