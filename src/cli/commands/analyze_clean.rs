use super::load_config;
use crate::cli::args::AnalyzeCleanArgs;
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use crate::report::{Format, FILE_PREFIX};
use colored::Colorize;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub fn run(args: AnalyzeCleanArgs) -> Outcome {
    let directory = match args.reports_dir {
        Some(directory) => directory,
        None => PathBuf::from(load_config()?.compiler_options.reports.dir),
    };
    let reports = if directory.is_dir() {
        find_reports(&directory)?
    } else {
        Vec::new()
    };
    if reports.is_empty() {
        println!(
            "{}",
            format!(
                "ℹ️  No reports found in '{}' - nothing to clean.",
                directory.display()
            )
            .yellow()
        );
        return Ok(ExitCode::SUCCESS);
    }
    println!("📂 Directory: {}", directory.display());
    println!("📄 Reports to remove: {}", reports.len());
    if !args.force && !confirm()? {
        println!("{}", "❌ Operation cancelled.".red());
        return Ok(ExitCode::SUCCESS);
    }
    for report in &reports {
        fs::remove_file(report).map_err(|error| NullScriptError::writing(report, error))?;
    }
    let _ = fs::remove_dir(&directory);
    println!(
        "{}",
        format!("✅ Removed {} report(s).", reports.len()).green()
    );
    Ok(ExitCode::SUCCESS)
}

fn find_reports(directory: &Path) -> Result<Vec<PathBuf>, NullScriptError> {
    let entries =
        fs::read_dir(directory).map_err(|error| NullScriptError::reading(directory, error))?;
    let mut reports = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let is_named_report = entry.file_name().to_string_lossy().starts_with(FILE_PREFIX);
        let has_report_extension = path
            .extension()
            .is_some_and(|extension| Format::EXTENSIONS.iter().any(|known| extension == *known));
        if entry.file_type()?.is_file() && is_named_report && has_report_extension {
            reports.push(path);
        }
    }
    Ok(reports)
}

fn confirm() -> Result<bool, NullScriptError> {
    print!("{}", "⚠️  Remove these reports? (y/N): ".yellow());
    io::stdout().flush()?;
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
}
