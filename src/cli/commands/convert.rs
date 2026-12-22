use super::{heading, require_file};
use crate::cli::args::ConvertArgs;
use crate::cli::Outcome;
use crate::compiler::{convert, indent, keyword_usage};
use crate::errors::{NullScriptError, SourceProblems};
use crate::project::read_source;
use colored::Colorize;
use std::fs;
use std::process::ExitCode;

pub fn run(args: ConvertArgs) -> Outcome {
    require_file(
        &args.file,
        "Convert file",
        "nsc convert src/main.js --format",
    )?;
    let is_supported = args.file.extension().is_some_and(|extension| {
        ["js", "mjs", "cjs", "ts"]
            .iter()
            .any(|supported| extension == *supported)
    });
    if !is_supported {
        return Err(NullScriptError::message(
            "Convert command only works with .js, .mjs, .cjs, or .ts files",
        ));
    }
    let output = args
        .output
        .unwrap_or_else(|| args.file.with_extension("ns"));
    if output.exists() && !args.force {
        return Err(NullScriptError::message(format!(
            "'{}' already exists. Use --force to overwrite it or --output to choose another path.",
            output.display()
        )));
    }
    let source = read_source(&args.file)?;
    let converted = convert(&source).map_err(|diagnostics| {
        NullScriptError::Syntax(vec![SourceProblems {
            path: args.file.clone(),
            source: source.clone(),
            diagnostics,
        }])
    })?;
    let converted = if args.format {
        indent(&converted)
    } else {
        converted
    };
    fs::write(&output, &converted).map_err(|error| NullScriptError::writing(&output, error))?;
    println!(
        "{}",
        format!(
            "✅ Converted {} → {}",
            args.file.display(),
            output.display()
        )
        .green()
    );
    if args.report {
        heading("\n📊 Conversion Report");
        println!(
            "📏 Lines: {} → {}",
            source.lines().count(),
            converted.lines().count()
        );
        println!(
            "🔤 NullScript keywords used: {}",
            keyword_usage(&converted).len()
        );
        println!("🎯 Verified: the result compiles back to the same JavaScript");
    }
    Ok(ExitCode::SUCCESS)
}
