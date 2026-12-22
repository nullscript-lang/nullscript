pub mod analytics;
pub mod analyze;
pub mod analyze_clean;
pub mod build;
pub mod check;
pub mod complete;
pub mod config;
pub mod convert;
pub mod debug;
pub mod dev;
pub mod info;
pub mod init;
pub mod keywords;
pub mod packages;
pub mod run;
pub mod setup;
pub mod system;
pub mod test;
pub mod upgrade;

use crate::config::loader::NullScriptConfig;
use crate::errors::NullScriptError;
use colored::Colorize;
use std::env;
use std::path::Path;

fn load_config() -> Result<NullScriptConfig, NullScriptError> {
    Ok(NullScriptConfig::load_or_default(&env::current_dir()?)?)
}

fn heading(title: &str) {
    println!("{}", title.cyan());
    println!("{}", "=".repeat(40).bright_black());
}

fn require_file(path: &Path, label: &str, example: &str) -> Result<(), NullScriptError> {
    if path.is_file() {
        return Ok(());
    }
    Err(NullScriptError::message(format!(
        "📁 {label} not found: '{}'\n\n💡 Suggestions:\n   • Check if the file path is correct\n   • Ensure the file exists in the specified location\n   • Use relative or absolute path\n   • Example: {example}",
        path.display()
    )))
}

fn require_directory(path: &Path, label: &str, example: &str) -> Result<(), NullScriptError> {
    if path.is_dir() {
        return Ok(());
    }
    Err(NullScriptError::message(format!(
        "📁 {label} not found: '{}'\n\n💡 Suggestions:\n   • Check if the directory path is correct\n   • Create the directory if it doesn't exist: mkdir {}\n   • Use an existing directory with NullScript files\n   • Example: {example}",
        path.display(),
        path.display()
    )))
}

fn format_size(size: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = size as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{size} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
