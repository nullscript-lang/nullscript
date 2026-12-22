use super::{load_config, require_directory};
use crate::cli::args::TestArgs;
use crate::cli::node::execute;
use crate::cli::runtime::Runtime;
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use crate::project::{compile_files, find_sources, write_outputs, Output};
use std::path::{Path, PathBuf};

pub fn run(args: TestArgs) -> Outcome {
    require_directory(&args.path, "Test directory", "nsc test tests")?;
    let config = load_config()?;
    let options = config.compiler_options;
    let out_dir = Path::new(&options.out_dir).join("test");
    let source_root = PathBuf::from(&options.root_dir);
    if source_root.is_dir() {
        compile(&source_root, &out_dir, &config.exclude)?;
    }
    let tests: Vec<PathBuf> = compile(&args.path, &out_dir, &config.exclude)?
        .into_iter()
        .map(|output| output.target)
        .filter(|target| target.to_string_lossy().ends_with(".test.js"))
        .map(|target| Path::new(".").join(target))
        .collect();
    if tests.is_empty() {
        return Err(NullScriptError::message(format!(
            "There are no tests in '{}'. The name of a test file must end in .test.ns.",
            args.path.display()
        )));
    }
    let runtime = Runtime::choose(args.runtime)?;
    let mut command = runtime.command();
    command.arg(match runtime {
        Runtime::Bun(_) => "test",
        Runtime::Node => "--test",
    });
    execute(command.args(tests))
}

fn compile(
    folder: &Path,
    out_dir: &Path,
    excluded: &[String],
) -> Result<Vec<Output>, NullScriptError> {
    let name = folder
        .components()
        .next_back()
        .map(|name| name.as_os_str().to_owned())
        .unwrap_or_default();
    let sources = find_sources(folder, excluded)?;
    let build = compile_files(&sources, folder, &out_dir.join(name), false)?;
    write_outputs(&build.outputs)?;
    Ok(build.outputs)
}
