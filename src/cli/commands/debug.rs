use super::{heading, load_config, require_file};
use crate::cli::args::DebugArgs;
use crate::cli::node::{execute, Program};
use crate::cli::Outcome;
use crate::errors::NullScriptError;
use crate::project::is_nullscript;
use std::process::Command;

pub fn run(args: DebugArgs) -> Outcome {
    require_file(
        &args.file,
        "Debug file",
        "nsc debug src/main.ns --breakpoint 10",
    )?;
    if !is_nullscript(&args.file) {
        return Err(NullScriptError::message(
            "Debug command only works with .ns files",
        ));
    }
    let mut node = Command::new("node");
    if args.profile {
        let program = Program::prepare(&args.file)?;
        let directory = load_config()?.compiler_options.reports.dir;
        heading("📊 Profiling NullScript");
        node.args(["--cpu-prof", "--cpu-prof-dir"])
            .arg(&directory)
            .arg("--enable-source-maps")
            .arg(&program.entry);
        let code = execute(&mut node)?;
        println!("📊 CPU profile saved to: {directory}");
        println!("💡 Open it from the Performance panel in Chrome DevTools");
        return Ok(code);
    }
    let breakpoint = args.breakpoint.map(|line| line as usize);
    let program = Program::prepare_for_debugger(&args.file, breakpoint)?;
    heading("🐛 NullScript Debugger");
    println!(
        "📄 File: {} (line numbers match the source)",
        args.file.display()
    );
    println!(
        "💡 Commands: cont, next, step, out, setBreakpoint(line), list(5), exec <code>, .exit"
    );
    if let Some(line) = args.breakpoint {
        println!("🔴 Breakpoint: line {line}. Enter 'cont' to reach it.");
    }
    execute(node.arg("inspect").arg(&program.entry))
}
