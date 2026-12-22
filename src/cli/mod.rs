mod args;
mod commands;
mod install;
mod node;
mod runtime;

use crate::errors::NullScriptError;
use args::{Cli, Commands};
use clap::{CommandFactory, Parser};
use std::process::ExitCode;

type Outcome = Result<ExitCode, NullScriptError>;

pub fn run() -> ExitCode {
    let cli = Cli::parse();
    if cli.version {
        println!("nsc v{}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let Some(command) = cli.command else {
        let _ = Cli::command().print_help();
        return ExitCode::FAILURE;
    };
    execute(command).unwrap_or_else(|error| {
        eprintln!("{}", error.render());
        ExitCode::FAILURE
    })
}

pub fn install() -> ExitCode {
    commands::setup::run_as_installer().unwrap_or_else(|error| {
        eprintln!("{}", error.render());
        ExitCode::FAILURE
    })
}

fn execute(command: Commands) -> Outcome {
    match command {
        Commands::Build(args) => commands::build::run(args),
        Commands::Check(args) => commands::check::run(args),
        Commands::Run(args) => commands::run::run(args),
        Commands::Test(args) => commands::test::run(args),
        Commands::Keywords(args) => commands::keywords::run(args),
        Commands::System(_) => commands::system::run(),
        Commands::Info(args) => commands::info::run(args),
        Commands::Config(args) => commands::config::run(args),
        Commands::Init(args) => commands::init::run(args),
        Commands::Complete(args) => commands::complete::run(args),
        Commands::Dev(args) => commands::dev::run(args),
        Commands::Analyze(args) => commands::analyze::run(args),
        Commands::AnalyzeClean(args) => commands::analyze_clean::run(args),
        Commands::Debug(args) => commands::debug::run(args),
        Commands::Convert(args) => commands::convert::run(args),
        Commands::Upgrade(args) => commands::upgrade::run(args),
        Commands::Analytics(args) => commands::analytics::run(args),
        Commands::Add(args) => commands::packages::run("add", &args.names),
        Commands::Remove(args) => commands::packages::run("remove", &args.names),
        Commands::Install => commands::packages::run("install", &[]),
        Commands::Setup(args) => commands::setup::run(args),
        Commands::Manage(args) => commands::setup::manage(args.command),
    }
}
