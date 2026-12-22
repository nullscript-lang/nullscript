use super::require_file;
use crate::cli::args::RunArgs;
use crate::cli::node::{execute, Program};
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use crate::project::is_nullscript;
use std::process::Command;

pub fn run(args: RunArgs) -> Outcome {
    require_file(&args.file, "File", "nsc run src/main.ns")?;
    if !is_nullscript(&args.file) {
        return Err(NullScriptError::message(
            "Run command only works with .ns files",
        ));
    }
    let program = Program::prepare(&args.file)?;
    execute(
        Command::new("node")
            .arg("--enable-source-maps")
            .arg(&program.entry)
            .args(&args.args),
    )
}
