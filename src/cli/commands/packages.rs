use crate::cli::node::execute;
use crate::cli::runtime::{find_program, Runtime, RuntimeChoice};
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use std::process::Command;

pub fn run(action: &str, names: &[String]) -> Outcome {
    if let Some(option) = names.iter().find(|name| name.starts_with('-')) {
        return Err(NullScriptError::message(format!(
            "'{option}' is not a package name."
        )));
    }
    let uses_npm = std::path::Path::new("package-lock.json").exists();
    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
    if uses_npm && find_program("node").is_some() {
        return execute(Command::new(npm).arg(action).args(names));
    }
    let Runtime::Bun(bun) = Runtime::choose(Some(RuntimeChoice::Bun))? else {
        return Err(NullScriptError::message("Run 'nsc setup' first."));
    };
    execute(Command::new(bun).arg(action).args(names))
}
