use super::{heading, load_config, require_directory};
use crate::cli::args::DevArgs;
use crate::cli::node::spawn;
use crate::cli::runtime::Runtime;
use crate::cli::Outcome;
use crate::errors::{render_problems, NullScriptError};
use crate::project::{compile_files, find_sources, is_nullscript, output_path, write_outputs};
use colored::Colorize;
use notify::{Event, RecursiveMode, Watcher};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::Duration;

const QUIET_PERIOD: Duration = Duration::from_millis(120);

struct Session {
    root: PathBuf,
    out_dir: PathBuf,
    excluded: Vec<String>,
    run_on_save: bool,
    running: Option<Child>,
}

pub fn run(args: DevArgs) -> Outcome {
    require_directory(&args.path, "Watch directory", "nsc dev src")?;
    let config = load_config()?;
    let mut session = Session {
        root: fs::canonicalize(&args.path)?,
        out_dir: args
            .out_dir
            .unwrap_or_else(|| PathBuf::from(&config.compiler_options.out_dir)),
        excluded: config.exclude,
        run_on_save: args.run_on_save,
        running: None,
    };
    let (sender, receiver) = channel();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        let _ = sender.send(event);
    })
    .map_err(watch_error)?;
    watcher
        .watch(&session.root, RecursiveMode::Recursive)
        .map_err(watch_error)?;
    heading("🎭 NullScript Development Mode");
    let sources = find_sources(&session.root, &session.excluded)?;
    for source in &sources {
        session.build(source);
    }
    println!(
        "👀 Watching: {} ({} file(s))",
        args.path.display(),
        sources.len()
    );
    println!("💡 Press Ctrl+C to stop\n");
    session.watch(&receiver)
}

fn watch_error(error: notify::Error) -> NullScriptError {
    NullScriptError::message(format!("Cannot watch directory: {error}"))
}

fn next_batch(receiver: &Receiver<notify::Result<Event>>) -> Option<BTreeSet<PathBuf>> {
    let mut paths = BTreeSet::new();
    let mut accept = |event: notify::Result<Event>| match event {
        Ok(event) if !event.kind.is_access() => paths.extend(event.paths),
        Ok(_) => {}
        Err(error) => eprintln!("{}", format!("⚠️  Watch error: {error}").yellow()),
    };
    accept(receiver.recv().ok()?);
    loop {
        match receiver.recv_timeout(QUIET_PERIOD) {
            Ok(event) => accept(event),
            Err(RecvTimeoutError::Timeout) => return Some(paths),
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
}

impl Session {
    fn watch(&mut self, receiver: &Receiver<notify::Result<Event>>) -> Outcome {
        while let Some(paths) = next_batch(receiver) {
            let current: BTreeSet<PathBuf> = find_sources(&self.root, &self.excluded)?
                .into_iter()
                .collect();
            for path in paths.iter().filter(|path| is_nullscript(path)) {
                if current.contains(path) {
                    if self.build(path) && self.run_on_save {
                        self.restart(path);
                    }
                } else if !path.exists() {
                    self.remove_output(path);
                }
            }
        }
        Err(NullScriptError::message(
            "The file watcher stopped unexpectedly.",
        ))
    }

    fn build(&self, source: &Path) -> bool {
        let sources = [source.to_path_buf()];
        let result = compile_files(&sources, &self.root, &self.out_dir, false)
            .and_then(|build| write_outputs(&build.outputs).map(|()| build.warnings));
        let relative = source.strip_prefix(&self.root).unwrap_or(source);
        match result {
            Ok(warnings) => {
                for file in &warnings {
                    eprintln!("{}", render_problems(file));
                }
                let target = output_path(source, &self.root, &self.out_dir);
                println!("✅ {} → {}", relative.display(), target.display());
                true
            }
            Err(error) => {
                eprintln!("{}", error.render());
                false
            }
        }
    }

    fn remove_output(&self, source: &Path) {
        let target = output_path(source, &self.root, &self.out_dir);
        if fs::remove_file(&target).is_ok() {
            println!("🗑️  Removed {}", target.display());
        }
    }

    fn restart(&mut self, source: &Path) {
        if let Some(mut child) = self.running.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let target = output_path(source, &self.root, &self.out_dir);
        println!("🚀 Running: {}", target.display());
        match Runtime::choose(None).and_then(|runtime| spawn(runtime.command().arg(&target))) {
            Ok(child) => self.running = Some(child),
            Err(error) => eprintln!("{}", error.render()),
        }
    }
}
