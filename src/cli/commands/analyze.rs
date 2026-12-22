use super::{heading, load_config, require_directory};
use crate::cli::args::{AnalyzeArgs, ReportFormat};
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use crate::project::{compile_file, find_sources};
use crate::report::{save, BuildReport, Format, Recorder};
use colored::Colorize;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

pub fn run(args: AnalyzeArgs) -> Outcome {
    require_directory(
        &args.path,
        "Analysis directory",
        "nsc analyze src --format html",
    )?;
    let config = load_config()?;
    let options = &config.compiler_options.reports;
    let format = args.format.map_or_else(
        || Format::from_config(&options.default_format),
        |format| match format {
            ReportFormat::Html => Format::Html,
            ReportFormat::Json => Format::Json,
            ReportFormat::Markdown => Format::Markdown,
            ReportFormat::Text => Format::Text,
        },
    );
    let directory = args.output.unwrap_or_else(|| PathBuf::from(&options.dir));
    let sources = find_sources(&args.path, &config.exclude)?;
    if sources.is_empty() {
        println!("⚠️  No .ns files found in {}", args.path.display());
        return Ok(ExitCode::SUCCESS);
    }
    let mut recorder = Recorder::default();
    let mut problems = Vec::new();
    for path in &sources {
        let start = Instant::now();
        match compile_file(path) {
            Ok((source, compiled)) => {
                let elapsed = start.elapsed();
                let relative = path.strip_prefix(&args.path).unwrap_or(path);
                recorder.record(relative, &source, compiled, elapsed);
            }
            Err(NullScriptError::Syntax(files)) => problems.extend(files),
            Err(error) => return Err(error),
        }
    }
    if !problems.is_empty() {
        return Err(NullScriptError::Syntax(problems));
    }
    let report = recorder.finish();
    summarize(&report);
    let path = save(&report, &directory, format)?;
    println!("\n📊 Report saved to: {}", path.display());
    let exceeded = exceeded_budgets(&report, args.bundle_size_limit, args.build_time_budget);
    for message in &exceeded {
        eprintln!("{}", format!("❌ {message}").red());
    }
    Ok(if exceeded.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn summarize(report: &BuildReport) {
    heading("📊 Performance Summary");
    println!(
        "🕒 Compile time: {:.2}ms",
        report.total_build_time_us as f64 / 1000.0
    );
    println!(
        "📦 Output size: {} bytes ({} files)",
        report.total_output_size,
        report.files.len()
    );
    println!("\n{}", "📄 Largest Files:".yellow());
    for file in report.files.iter().take(5) {
        println!(
            "  {} - {} bytes",
            file.file_path.display(),
            file.output_size_bytes
        );
    }
    for duplicate in &report.duplicates {
        println!(
            "🔍 {} files compile to identical output ({} bytes each)",
            duplicate.files.len(),
            duplicate.size_bytes
        );
    }
}

fn exceeded_budgets(
    report: &BuildReport,
    size_limit: Option<u64>,
    time_budget: Option<u64>,
) -> Vec<String> {
    let size = report.total_output_size as u64;
    let time = report.total_build_time_us;
    let size_message = size_limit
        .filter(|limit| size > *limit)
        .map(|limit| format!("Output size {size} bytes exceeds the limit of {limit} bytes"));
    let time_message = time_budget
        .filter(|budget| time > budget.saturating_mul(1000))
        .map(|budget| {
            format!(
                "Compile time {:.2}ms exceeds the budget of {budget}ms",
                time as f64 / 1000.0
            )
        });
    size_message.into_iter().chain(time_message).collect()
}
