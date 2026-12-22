use super::require_file;
use crate::cli::args::RunArgs;
use crate::cli::runtime::Runtime;
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use crate::project::is_nullscript;

pub fn run(args: RunArgs) -> Outcome {
    require_file(&args.file, "File", "nsc run src/main.ns")?;
    if !is_nullscript(&args.file) {
        return Err(NullScriptError::message(
            "Run command only works with .ns files",
        ));
    }
    Runtime::choose(args.runtime)?.run(&args.file, &args.args)
}
