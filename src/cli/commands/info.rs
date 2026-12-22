use super::{format_size, heading};
use crate::cli::args::InfoArgs;
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use crate::project::{find_files, is_nullscript};
use colored::Colorize;
use std::fs;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

struct Details {
    size: u64,
    lines: Option<usize>,
    modified: Option<Duration>,
}

pub fn run(args: InfoArgs) -> Outcome {
    if !args.path.exists() {
        return Err(NullScriptError::message(format!(
            "Path does not exist: {}",
            args.path.display()
        )));
    }
    heading("📁 File Information");
    println!("Path: {}", args.path.display());
    if args.path.is_file() {
        show_file(&args.path, args.detailed)?;
    } else {
        show_directory(&args.path, args.detailed)?;
    }
    Ok(ExitCode::SUCCESS)
}

fn details(path: &Path) -> Result<Details, NullScriptError> {
    let metadata = fs::metadata(path).map_err(|error| NullScriptError::reading(path, error))?;
    let content = fs::read(path).map_err(|error| NullScriptError::reading(path, error))?;
    Ok(Details {
        size: metadata.len(),
        lines: String::from_utf8(content)
            .ok()
            .map(|text| text.lines().count()),
        modified: metadata
            .modified()
            .ok()
            .and_then(|time| time.elapsed().ok()),
    })
}

fn show_file(path: &Path, detailed: bool) -> Result<(), NullScriptError> {
    let details = details(path)?;
    if let Some(extension) = path.extension() {
        println!("Extension: {}", extension.to_string_lossy());
    }
    if let Some(stem) = path.file_stem() {
        println!("Name: {}", stem.to_string_lossy());
    }
    println!("Size: {}", format_size(details.size));
    if detailed {
        if let Some(lines) = details.lines {
            println!("Lines: {lines}");
        }
        if let Some(elapsed) = details.modified {
            println!("Modified: {} ago", format_duration(elapsed));
        }
    }
    Ok(())
}

fn show_directory(path: &Path, detailed: bool) -> Result<(), NullScriptError> {
    let files = find_files(path, &[], |_| true)?;
    println!("Total files: {}", files.len());
    println!(
        "NullScript files: {}",
        files.iter().filter(|file| is_nullscript(file)).count()
    );
    if !detailed {
        return Ok(());
    }
    println!("\n{}", "📋 File Details:".cyan());
    println!("{}", "─".repeat(40).bright_black());
    let mut total = 0;
    for file in &files {
        let details = details(file)?;
        total += details.size;
        let relative = file.strip_prefix(path).unwrap_or(file).to_string_lossy();
        println!(
            "{} {:<30} {:<10} {:<8} {}",
            if is_nullscript(file) { "🎭" } else { "📄" },
            shorten(&relative, 30),
            format_size(details.size),
            details
                .lines
                .map_or("binary".to_string(), |lines| format!("{lines}L")),
            details
                .modified
                .map_or("unknown".to_string(), format_duration)
        );
    }
    println!("{}", "─".repeat(40).bright_black());
    println!("Total size: {}", format_size(total));
    Ok(())
}

fn shorten(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        text.to_string()
    } else {
        text.chars().take(limit - 3).chain("...".chars()).collect()
    }
}

fn format_duration(duration: Duration) -> String {
    let seconds = duration.as_secs();
    match seconds {
        0..=59 => format!("{seconds} seconds"),
        60..=3_599 => format!("{} minutes", seconds / 60),
        3_600..=86_399 => format!("{} hours", seconds / 3_600),
        _ => format!("{} days", seconds / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_multibyte_names() {
        assert_eq!(shorten("ééééé", 4), "é...");
        assert_eq!(shorten("abc", 4), "abc");
    }
}
