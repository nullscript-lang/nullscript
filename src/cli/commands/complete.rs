use super::{heading, require_file};
use crate::cli::args::CompleteArgs;
use crate::cli::Outcome;
use crate::compiler::Diagnostic;
use crate::editor::{complete, CompletionItem, CompletionKind};
use crate::errors::NullScriptError;
use crate::validation::validate;
use colored::Colorize;
use std::fs;
use std::process::ExitCode;

pub fn run(args: CompleteArgs) -> Outcome {
    require_file(
        &args.file,
        "File",
        "nsc complete src/main.ns --line 1 --column 1",
    )?;
    let content = fs::read_to_string(&args.file).map_err(|error| {
        NullScriptError::message(format!(
            "📖 Cannot read file '{}': {error}\n\n💡 Possible causes:\n   • File is not a text file\n   • Insufficient permissions\n   • File is corrupted or locked",
            args.file.display()
        ))
    })?;
    let before_cursor = text_before_cursor(&content, &args)?;
    let completions = complete(&before_cursor);
    let diagnostics = validate(&content);
    match args.format.as_str() {
        "json" => {
            let result = serde_json::json!({
                "completions": completions,
                "diagnostics": diagnostics,
            });
            println!("{result:#}");
        }
        "text" => show(&completions, &diagnostics),
        format => {
            return Err(NullScriptError::message(format!(
                "❌ Unsupported output format: '{format}'\n\n💡 Supported formats:\n   • json - Machine-readable JSON output\n   • text - Human-readable formatted output\n\n📝 Example:\n   nsc complete file.ns --line 1 --column 1 --format json\n   nsc complete file.ns --line 1 --column 1 --format text"
            )))
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn text_before_cursor(content: &str, args: &CompleteArgs) -> Result<String, NullScriptError> {
    let lines: Vec<&str> = content
        .split('\n')
        .map(|line| line.trim_end_matches('\r'))
        .collect();
    let total = lines.len();
    let file = args.file.display();
    let (line, column) = (args.line as usize, args.column as usize);
    if line == 0 {
        return Err(NullScriptError::message(format!(
            "❌ Invalid line number: {line}\n\n💡 Line numbers must be 1 or greater\n   • File '{file}' has {total} line(s)\n   • Valid range: 1 to {total}"
        )));
    }
    let Some(text) = lines.get(line - 1) else {
        return Err(NullScriptError::message(format!(
            "📄 Line number out of range: {line}\n\n💡 File '{file}' only has {total} line(s)\n   • Valid range: 1 to {total}\n   • You requested line {line}"
        )));
    };
    let length = text.chars().count();
    if column == 0 {
        return Err(NullScriptError::message(format!(
            "❌ Invalid column number: {column}\n\n💡 Column numbers must be 1 or greater\n   • Line {line} has {length} character(s)\n   • Valid range: 1 to {}",
            length + 1
        )));
    }
    if column > length + 1 {
        return Err(NullScriptError::message(format!(
            "📏 Column number out of range: {column}\n\n💡 Line {line} only has {length} character(s)\n   • Valid range: 1 to {}\n   • You requested column {column}\n   • Line content: '{text}'",
            length + 1
        )));
    }
    Ok(text.chars().take(column - 1).collect())
}

fn show(completions: &[CompletionItem], diagnostics: &[Diagnostic]) {
    const LIMIT: usize = 10;
    heading("🎯 Auto-Completion Results");
    if completions.is_empty() && diagnostics.is_empty() {
        println!("No completions or diagnostics available at this position.");
        return;
    }
    if !completions.is_empty() {
        println!("\n{}", "📝 Completions:".yellow());
    }
    for (index, completion) in completions.iter().take(LIMIT).enumerate() {
        let icon = match completion.kind {
            CompletionKind::Keyword => "🔤",
            CompletionKind::Method => "⚙️",
            CompletionKind::Snippet => "📄",
        };
        println!(
            "  {}. {icon} {} - {}",
            index + 1,
            completion.label.green(),
            completion.detail.bright_black()
        );
    }
    if completions.len() > LIMIT {
        println!("  ... and {} more", completions.len() - LIMIT);
    }
    if !diagnostics.is_empty() {
        println!("\n{}", "⚠️  Diagnostics:".yellow());
        for diagnostic in diagnostics {
            println!("  ❌ {diagnostic}");
        }
    }
}
