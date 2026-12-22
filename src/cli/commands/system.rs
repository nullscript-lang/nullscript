use super::heading;
use crate::cli::Outcome;
use colored::Colorize;
use std::process::{Command, ExitCode};

pub fn run() -> Outcome {
    heading("🔧 System Information");
    let node = node_version().map_or_else(
        || "❌ Not found".red().to_string(),
        |version| format!("{} {version}", "✅ Available".green()),
    );
    println!("Node.js: {node}");
    println!(
        "NullScript: {} v{}",
        "✅ Available".green(),
        env!("CARGO_PKG_VERSION")
    );
    println!(
        "Platform: {} {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    Ok(ExitCode::SUCCESS)
}

fn node_version() -> Option<String> {
    let output = Command::new("node").arg("--version").output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}
