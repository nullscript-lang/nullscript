use super::heading;
use crate::cli::args::{SelfCommand, SetupArgs};
use crate::cli::install::{bun, replace_file, search_path, update, Home, Update};
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use colored::Colorize;
use std::env;
use std::fs;
use std::io::{self, IsTerminal};
use std::process::ExitCode;

pub fn run(args: SetupArgs) -> Outcome {
    let home = Home::require()?;
    heading(&format!("NullScript {}", env!("CARGO_PKG_VERSION")));
    install_command(&home)?;
    println!("✅ nsc: {}", home.nsc().display());
    if !args.no_runtime {
        println!("⬇️  Runtime: Bun {}", bun::VERSION);
        match bun::install(&home) {
            Ok(()) => println!("✅ Runtime: {}", home.bun().display()),
            Err(error) => {
                eprintln!("{}", format!("⚠️  {}", error.render()).yellow());
                eprintln!("nsc works without it, except for running programs. Run 'nsc setup' to try again.");
            }
        }
    }
    let was_on_path = search_path::contains(&home);
    if !args.no_path {
        search_path::add(&home)?;
    }
    println!("\n{}", "NullScript is ready.".green().bold());
    if !was_on_path && !args.no_path {
        println!("Open a new terminal, then run: nsc init my-app");
    } else if !was_on_path {
        println!(
            "Add this folder to your PATH: {}",
            home.programs().display()
        );
    }
    Ok(ExitCode::SUCCESS)
}

pub fn run_as_installer() -> Outcome {
    let result = run(SetupArgs {
        no_runtime: false,
        no_path: false,
    });
    if cfg!(windows) && io::stdin().is_terminal() {
        if let Err(error) = &result {
            eprintln!("{}", error.render());
        }
        println!("\nPress Enter to close this window.");
        let _ = io::stdin().read_line(&mut String::new());
    }
    result
}

fn install_command(home: &Home) -> Result<(), NullScriptError> {
    let current = env::current_exe()?;
    let target = home.nsc();
    let is_installed = fs::canonicalize(&current)
        .ok()
        .zip(fs::canonicalize(&target).ok())
        .is_some_and(|(current, target)| current == target);
    if is_installed {
        return Ok(());
    }
    let workspace = home.temporary_folder()?;
    let copy = workspace.path.join("nsc");
    fs::copy(&current, &copy).map_err(|error| NullScriptError::writing(&copy, error))?;
    replace_file(&copy, &target)
}

pub fn manage(command: SelfCommand) -> Outcome {
    let home = Home::require()?;
    if !home.nsc().is_file() {
        return Err(NullScriptError::message(
            "NullScript was not installed with its own installer. Use the tool you installed it with, such as 'npm install -g nullscript@latest'.",
        ));
    }
    match command {
        SelfCommand::Update => match update(&home)? {
            Update::Current => println!("✅ {} is the newest version", env!("CARGO_PKG_VERSION")),
            Update::Installed(version) => {
                println!("✅ Updated to {version}");
                if home.root.join("runtime").is_dir() {
                    let status = std::process::Command::new(home.nsc())
                        .args(["setup", "--no-path"])
                        .status()?;
                    if !status.success() {
                        return Ok(ExitCode::FAILURE);
                    }
                }
            }
        },
        SelfCommand::Uninstall => uninstall(&home)?,
    }
    Ok(ExitCode::SUCCESS)
}

fn uninstall(home: &Home) -> Result<(), NullScriptError> {
    search_path::remove(home)?;
    let _ = fs::remove_dir_all(home.root.join("runtime"));
    let _ = fs::remove_file(home.root.join("env"));
    let nsc = home.nsc();
    if cfg!(windows) {
        let retired = env::temp_dir().join(format!("nsc-{}.old", std::process::id()));
        fs::rename(&nsc, retired)
    } else {
        fs::remove_file(&nsc)
    }
    .map_err(|error| NullScriptError::writing(&nsc, error))?;
    let _ = fs::remove_file(nsc.with_extension("old"));
    let _ = fs::remove_dir(home.programs());
    let _ = fs::remove_dir(&home.root);
    println!("✅ NullScript was removed. Your projects were not touched.");
    Ok(())
}
