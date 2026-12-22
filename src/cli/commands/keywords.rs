use crate::cli::args::{DataFormat, KeywordsArgs};
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use crate::language::keywords::{Category, Keyword, KEYWORDS};
use colored::Colorize;
use std::process::ExitCode;

pub fn run(args: KeywordsArgs) -> Outcome {
    let category = args.category.as_deref().map(parse_category).transpose()?;
    let selected: Vec<&Keyword> = KEYWORDS
        .iter()
        .filter(|keyword| category.is_none_or(|category| keyword.category == category))
        .collect();
    if args.format == DataFormat::Json {
        let json = serde_json::to_string_pretty(&selected)
            .map_err(|error| NullScriptError::message(error.to_string()))?;
        println!("{json}");
        return Ok(ExitCode::SUCCESS);
    }
    println!("{}", "\n🎭 NullScript Keywords".cyan());
    println!("{}", "=".repeat(50).bright_black());
    for category in Category::ALL {
        let mut members = selected
            .iter()
            .filter(|keyword| keyword.category == category)
            .peekable();
        if members.peek().is_none() {
            continue;
        }
        println!("\n{}", category.label().cyan());
        println!("{}", "─".repeat(40).bright_black());
        for keyword in members {
            println!(
                "{}{}",
                format!("  {:<15}", keyword.nullscript).yellow(),
                describe(keyword).white()
            );
        }
    }
    println!(
        "{}",
        "\n💡 Tip: Use NullScript keywords in your .ns files, they will be transpiled to JavaScript".bright_black()
    );
    Ok(ExitCode::SUCCESS)
}

fn describe(keyword: &Keyword) -> String {
    let javascript = keyword.javascript;
    keyword.alias_of.map_or_else(
        || format!("→ {javascript}"),
        |primary| format!("→ {javascript} (same as {primary})"),
    )
}

fn parse_category(label: &str) -> Result<Category, NullScriptError> {
    Category::from_label(label).ok_or_else(|| {
        let labels = Category::ALL
            .map(|category| format!("   • {}", category.label()))
            .join("\n");
        NullScriptError::message(format!(
            "Unknown category '{label}'.\n\n💡 Available categories:\n{labels}"
        ))
    })
}
