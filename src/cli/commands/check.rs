use super::build::collect_sources;
use super::load_config;
use crate::cli::args::{CheckArgs, DataFormat};
use crate::cli::Outcome;
use crate::compiler::Severity;
use crate::errors::{render_problems, SourceProblems};
use crate::project::{check_files, is_included};
use colored::Colorize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

pub fn run(args: CheckArgs) -> Outcome {
    let config = load_config()?;
    let uses_config = args.path.is_none();
    let path = args
        .path
        .unwrap_or_else(|| PathBuf::from(&config.compiler_options.root_dir));
    let mut sources = collect_sources(&path, &config.exclude)?;
    if uses_config {
        sources.retain(|source| is_included(source, Path::new("."), &config.include));
    }
    let start = Instant::now();
    let (_, problems) = check_files(&sources)?;
    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
    let count = |severity| -> usize { problems.iter().map(|file| file.count(severity)).sum() };
    let (errors, warnings) = (count(Severity::Error), count(Severity::Warning));
    if args.format == DataFormat::Json {
        println!("{:#}", as_json(&problems));
    } else {
        for file in &problems {
            println!("{}", render_problems(file));
        }
        let files = plural(sources.len(), "file");
        if errors + warnings == 0 {
            println!(
                "{}",
                format!("✅ {files} checked in {elapsed:.1} ms. No problems").green()
            );
        } else {
            println!(
                "{}, {} in {files}, checked in {elapsed:.1} ms",
                plural(errors, "error").red(),
                plural(warnings, "warning").yellow()
            );
        }
    }
    let fails = errors > 0 || (args.strict && warnings > 0);
    Ok(if fails {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn plural(count: usize, word: &str) -> String {
    let ending = if count == 1 { "" } else { "s" };
    format!("{count} {word}{ending}")
}

fn as_json(problems: &[SourceProblems]) -> serde_json::Value {
    problems
        .iter()
        .map(|file| {
            serde_json::json!({
                "file": file.path,
                "problems": file.diagnostics,
            })
        })
        .collect()
}
