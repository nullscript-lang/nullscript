use super::load_config;
use crate::cli::args::UpgradeArgs;
use crate::cli::Outcome;
use crate::compiler::{is_legacy, upgrade};
use crate::errors::{NullScriptError, SourceProblems};
use crate::project::{find_sources, is_nullscript, read_source};
use colored::Colorize;
use std::fs;
use std::process::ExitCode;

pub fn run(args: UpgradeArgs) -> Outcome {
    let sources = if args.path.is_dir() {
        find_sources(&args.path, &load_config()?.exclude)?
    } else if args.path.is_file() && is_nullscript(&args.path) {
        vec![args.path.clone()]
    } else {
        return Err(NullScriptError::message(format!(
            "'{}' is not a directory or a .ns file.",
            args.path.display()
        )));
    };
    let mut upgraded = Vec::new();
    let mut problems = Vec::new();
    for path in sources {
        let source = read_source(&path)?;
        if !is_legacy(&source) {
            continue;
        }
        if args.check {
            println!("   {}", path.display());
            upgraded.push((path, source));
            continue;
        }
        match upgrade(&source) {
            Ok(code) => upgraded.push((path, code)),
            Err(diagnostics) => problems.push(SourceProblems {
                path,
                source,
                diagnostics,
            }),
        }
    }
    if !problems.is_empty() {
        return Err(NullScriptError::Syntax(problems));
    }
    if upgraded.is_empty() {
        println!(
            "{}",
            "✅ Every file already uses the current keywords".green()
        );
        return Ok(ExitCode::SUCCESS);
    }
    if args.check {
        println!(
            "{}",
            format!("⚠️  {} file(s) need an upgrade", upgraded.len()).yellow()
        );
        return Ok(ExitCode::FAILURE);
    }
    for (path, code) in &upgraded {
        fs::write(path, code).map_err(|error| NullScriptError::writing(path, error))?;
        println!("   {}", path.display());
    }
    println!(
        "{}",
        format!("✅ Upgraded {} file(s)", upgraded.len()).green()
    );
    Ok(ExitCode::SUCCESS)
}
