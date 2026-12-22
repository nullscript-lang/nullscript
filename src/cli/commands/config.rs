use super::heading;
use crate::cli::args::ConfigArgs;
use crate::cli::Outcome;
use crate::config::loader::NullScriptConfig;
use colored::Colorize;
use std::env;
use std::process::ExitCode;

pub fn run(args: ConfigArgs) -> Outcome {
    let directory = env::current_dir()?;
    let path = directory.join("nsconfig.json");
    if args.generate {
        if path.exists() {
            println!(
                "{}",
                "⚠️  nsconfig.json already exists. Use --show to view it.".yellow()
            );
        } else {
            NullScriptConfig::create_default_config(&directory)?;
            println!(
                "{}",
                "✅ Generated nsconfig.json with default settings".green()
            );
        }
    }
    if args.validate {
        NullScriptConfig::validate_file(&path)?;
        println!("{}", "✅ Configuration file is valid".green());
    }
    if args.show {
        let config = NullScriptConfig::load_or_default(&directory)?;
        heading("📋 Current NullScript Configuration");
        println!("{}", config.to_pretty_json()?);
    }
    if !(args.generate || args.validate || args.show) {
        heading("🔧 NullScript Configuration Management");
        println!("Available options:");
        println!("  --generate    Generate default nsconfig.json");
        println!("  --show        Show current configuration");
        println!("  --validate    Validate configuration file");
    }
    Ok(ExitCode::SUCCESS)
}
