use crate::compiler::{Diagnostic, Severity};
use colored::Colorize;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct SourceProblems {
    pub path: PathBuf,
    pub source: String,
    pub diagnostics: Vec<Diagnostic>,
}

impl SourceProblems {
    pub fn count(&self, severity: Severity) -> usize {
        self.diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == severity)
            .count()
    }

    pub fn has_errors(&self) -> bool {
        self.count(Severity::Error) > 0
    }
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

pub fn render_problems(file: &SourceProblems) -> String {
    let lines: Vec<&str> = file.source.lines().collect();
    let digits = file
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.line)
        .max()
        .unwrap_or(1)
        .to_string()
        .len();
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
            let (icon, message) = match diagnostic.severity {
                Severity::Error => ("❌", diagnostic.message.red().bold()),
                Severity::Warning => ("⚠️ ", diagnostic.message.yellow().bold()),
            };
            let help = if diagnostic.help.is_empty() {
                String::new()
            } else {
                format!("   {} {}\n", "Try:".green(), diagnostic.help)
            };
            format!(
                "{icon} {message}\n   {} {}\n{}{help}",
                location.cyan(),
                format!("({})", diagnostic.code).bright_black(),
                excerpt(line, diagnostic, digits)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn excerpt(line: &str, diagnostic: &Diagnostic, digits: usize) -> String {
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
    let marker = "^".repeat(width);
    let marker = match diagnostic.severity {
        Severity::Error => marker.red(),
        Severity::Warning => marker.yellow(),
    };
    format!(
        "   {} {shown}\n   {} {}{marker}\n",
        format!("{:>digits$} │", diagnostic.line).bright_black(),
        format!("{:digits$} │", "").bright_black(),
        " ".repeat(column - start),
    )
}
