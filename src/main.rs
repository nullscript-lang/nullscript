use std::env;
use std::ffi::OsStr;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut arguments = env::args_os();
    let program = arguments.next().unwrap_or_default();
    let name = env::current_exe()
        .ok()
        .and_then(|path| Some(path.file_stem()?.to_string_lossy().into_owned()))
        .unwrap_or_default();
    if name.starts_with("nullscript-setup") && env::args_os().len() == 1 {
        return nullscript::cli::install();
    }
    let is_nullscript_command = Path::new(&program).file_stem() == Some(OsStr::new("nullscript"));
    if !is_nullscript_command {
        return nullscript::cli::run();
    }
    let version = env!("CARGO_PKG_VERSION");
    if arguments
        .next()
        .is_some_and(|argument| argument == "-v" || argument == "--version")
    {
        println!("nullscript v{version}");
        return ExitCode::SUCCESS;
    }
    println!("🎭 NullScript Transpiler v{version}");
    println!("==================================================");
    println!("🚀 To transpile NullScript code, use the 'nsc' command.");
    println!();
    println!("📝 Examples:");
    println!("   nsc --help                   # Show help");
    println!("   nsc keywords                 # Show all keywords");
    println!("   nsc build src/               # Transpile files");
    println!("   nsc run hello.ns             # Run a file");
    println!();
    println!("==================================================");
    ExitCode::SUCCESS
}
