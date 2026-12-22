use super::{format_size, heading, load_config, require_directory};
use crate::cli::args::{AnalyticsArgs, DataFormat};
use crate::cli::Outcome;
use crate::compiler::keyword_usage;
use crate::errors::NullScriptError;
use crate::project::{find_files, is_nullscript, read_source};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, SystemTime};

#[derive(Serialize)]
struct FileStatistics {
    path: PathBuf,
    bytes: usize,
    lines: usize,
}

#[derive(Serialize)]
struct KeywordStatistics {
    keyword: String,
    uses: usize,
}

#[derive(Serialize)]
struct Statistics {
    nullscript_files: usize,
    javascript_files: usize,
    total_lines: usize,
    total_bytes: usize,
    keywords: Vec<KeywordStatistics>,
    largest_files: Vec<FileStatistics>,
}

pub fn run(args: AnalyticsArgs) -> Outcome {
    require_directory(
        &args.path,
        "Analytics directory",
        "nsc analytics src --days 30",
    )?;
    let config = load_config()?;
    let since = args.days.and_then(|days| {
        SystemTime::now().checked_sub(Duration::from_secs(u64::from(days) * 86_400))
    });
    let files = find_files(&args.path, &config.exclude, |path| {
        (is_nullscript(path) || is_javascript(path)) && is_recent(path, since)
    })?;
    let statistics = collect(&args.path, &files)?;
    if args.format == DataFormat::Json {
        let json = serde_json::to_string_pretty(&statistics)
            .map_err(|error| NullScriptError::message(error.to_string()))?;
        println!("{json}");
    } else {
        show(&args.path, args.days, &statistics);
    }
    Ok(ExitCode::SUCCESS)
}

fn is_javascript(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| ["js", "mjs", "cjs"].iter().any(|known| extension == *known))
}

fn is_recent(path: &Path, since: Option<SystemTime>) -> bool {
    since.is_none_or(|since| {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|modified| modified >= since)
    })
}

fn collect(root: &Path, files: &[PathBuf]) -> Result<Statistics, NullScriptError> {
    let mut usage: BTreeMap<String, usize> = BTreeMap::new();
    let mut largest_files = Vec::new();
    for file in files.iter().filter(|file| is_nullscript(file)) {
        let source = read_source(file)?;
        for keyword in keyword_usage(&source) {
            *usage.entry(keyword.to_string()).or_default() += 1;
        }
        largest_files.push(FileStatistics {
            path: file.strip_prefix(root).unwrap_or(file).to_path_buf(),
            bytes: source.len(),
            lines: source.lines().count(),
        });
    }
    let mut keywords: Vec<_> = usage
        .into_iter()
        .map(|(keyword, uses)| KeywordStatistics { keyword, uses })
        .collect();
    keywords.sort_by_key(|entry| std::cmp::Reverse(entry.uses));
    largest_files.sort_by_key(|file| std::cmp::Reverse(file.bytes));
    let statistics = Statistics {
        nullscript_files: largest_files.len(),
        javascript_files: files.len() - largest_files.len(),
        total_lines: largest_files.iter().map(|file| file.lines).sum(),
        total_bytes: largest_files.iter().map(|file| file.bytes).sum(),
        keywords,
        largest_files: largest_files.into_iter().take(10).collect(),
    };
    Ok(statistics)
}

fn show(root: &Path, days: Option<u32>, statistics: &Statistics) {
    heading("📊 NullScript Project Analytics");
    println!("📁 Project: {}", root.display());
    if let Some(days) = days {
        println!("📅 Files modified in the last {days} days");
    }
    println!("📄 NullScript files: {}", statistics.nullscript_files);
    println!("📄 JavaScript files: {}", statistics.javascript_files);
    println!("📏 Total lines of code: {}", statistics.total_lines);
    println!(
        "💾 Total code size: {}",
        format_size(statistics.total_bytes as u64)
    );
    if !statistics.keywords.is_empty() {
        println!("\n🔤 Most Used Keywords");
        for entry in statistics.keywords.iter().take(10) {
            println!("  {:15} → {} uses", entry.keyword, entry.uses);
        }
    }
    if !statistics.largest_files.is_empty() {
        println!("\n📄 Largest Files");
        for file in &statistics.largest_files {
            println!(
                "  {} ({} bytes, {} lines)",
                file.path.display(),
                file.bytes,
                file.lines
            );
        }
    }
}
