use super::load_config;
use crate::cli::args::BuildArgs;
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use crate::project::{compile_files, find_sources, is_included, is_nullscript, write_outputs};
use colored::Colorize;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub fn run(args: BuildArgs) -> Outcome {
    let config = load_config()?;
    let uses_config = args.path.is_none();
    let options = &config.compiler_options;
    let path = args
        .path
        .unwrap_or_else(|| PathBuf::from(&options.root_dir));
    let out_dir = args
        .out_dir
        .unwrap_or_else(|| PathBuf::from(&options.out_dir));
    let mut sources = collect_sources(&path, &config.exclude)?;
    if uses_config {
        sources.retain(|source| is_included(source, Path::new("."), &config.include));
    }
    if sources.is_empty() {
        println!(
            "{}",
            format!("⚠️  No .ns files found in {}", path.display()).yellow()
        );
        return Ok(ExitCode::SUCCESS);
    }
    let outputs = compile_files(&sources, &path, &out_dir, args.source_map)?;
    write_outputs(&outputs)?;
    let mut stdout = BufWriter::new(io::stdout().lock());
    for output in &outputs {
        writeln!(
            stdout,
            "   {} → {}",
            output.source.display(),
            output.target.display()
        )?;
    }
    stdout.flush()?;
    drop(stdout);
    println!(
        "{}",
        format!(
            "✅ Transpiled {} file(s) to {}",
            outputs.len(),
            out_dir.display()
        )
        .green()
    );
    Ok(ExitCode::SUCCESS)
}

fn collect_sources(path: &Path, excluded: &[String]) -> Result<Vec<PathBuf>, NullScriptError> {
    if path.is_dir() {
        return find_sources(path, excluded);
    }
    if !path.exists() {
        return Err(NullScriptError::message(format!(
            "Path does not exist: '{}'",
            path.display()
        )));
    }
    if !is_nullscript(path) {
        return Err(NullScriptError::message(format!(
            "'{}' is not a .ns file. Nothing was written.",
            path.display()
        )));
    }
    Ok(vec![path.to_path_buf()])
}
