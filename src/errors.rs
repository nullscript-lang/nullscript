use crate::compiler::Diagnostic;
use colored::Colorize;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct SourceProblems {
    pub path: PathBuf,
    pub source: String,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Error, Debug)]
pub enum NullScriptError {
    #[error("{0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Message(String),

    #[error("{}", summarize(.0))]
    Syntax(Vec<SourceProblems>),
}

impl NullScriptError {
    pub fn message(text: impl Into<String>) -> Self {
        Self::Message(text.into())
    }

    pub fn reading(path: &std::path::Path, error: std::io::Error) -> Self {
        Self::Message(format!("Cannot read '{}': {error}", path.display()))
    }

    pub fn writing(path: &std::path::Path, error: std::io::Error) -> Self {
        Self::Message(format!("Cannot write '{}': {error}", path.display()))
    }

    pub fn render(&self) -> String {
        match self {
            Self::Syntax(files) => files
                .iter()
                .map(render_problems)
                .collect::<Vec<_>>()
                .join("\n"),
            Self::Io(_) | Self::Message(_) => {
                format!("🚨 Operation Failed: {}", self.to_string().red())
            }
        }
    }
}

impl From<anyhow::Error> for NullScriptError {
    fn from(error: anyhow::Error) -> Self {
        Self::Message(format!("{error:#}"))
    }
}

fn summarize(files: &[SourceProblems]) -> String {
    let count: usize = files.iter().map(|file| file.diagnostics.len()).sum();
    format!("{count} syntax error(s) in {} file(s)", files.len())
}

fn render_problems(file: &SourceProblems) -> String {
    let lines: Vec<&str> = file.source.lines().collect();
    file.diagnostics
        .iter()
        .map(|diagnostic| {
            let location = format!(
                "{}:{}:{}",
                file.path.display(),
                diagnostic.line,
                diagnostic.column
            );
            let line = lines.get(diagnostic.line - 1).copied().unwrap_or_default();
            format!(
                "❌ {} {}\n{}",
                location.cyan(),
                diagnostic.message.red(),
                excerpt(line, diagnostic)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn excerpt(line: &str, diagnostic: &Diagnostic) -> String {
    const CONTEXT: usize = 60;
    let characters: Vec<char> = line.chars().collect();
    let column = (diagnostic.column - 1).min(characters.len());
    let start = column.saturating_sub(CONTEXT);
    let end = (column + CONTEXT).min(characters.len());
    let shown: String = characters[start..end]
        .iter()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                *character
            }
        })
        .collect();
    let width = diagnostic.length.clamp(1, (end - column).max(1));
    format!(
        "   {}\n   {}{}",
        shown,
        " ".repeat(column - start),
        "^".repeat(width).red()
    )
}
