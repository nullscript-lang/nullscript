use crate::compiler::{compile_with, inline_source_map};
use crate::errors::{NullScriptError, SourceProblems};
use crate::project::{inspect, read_source, Checked};
use crate::validation::analyze;
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, ExitStatus};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Program {
    pub entry: PathBuf,
    files: Vec<PathBuf>,
}

impl Drop for Program {
    fn drop(&mut self) {
        for file in &self.files {
            let _ = fs::remove_file(file);
        }
    }
}

impl Program {
    pub fn prepare(entry: &Path) -> Result<Self, NullScriptError> {
        Self::build(entry, None, true)
    }

    pub fn prepare_for_debugger(
        entry: &Path,
        breakpoint: Option<usize>,
    ) -> Result<Self, NullScriptError> {
        Self::build(entry, breakpoint, false)
    }

    fn build(
        entry: &Path,
        breakpoint: Option<usize>,
        source_maps: bool,
    ) -> Result<Self, NullScriptError> {
        let units = compile_graph(entry)?;
        let suffix = unique_suffix();
        let targets: HashMap<PathBuf, PathBuf> = units
            .iter()
            .map(|unit| (resolved(&unit.path), temporary_path(unit, &suffix)))
            .collect();
        let mut program = Program {
            entry: targets[&resolved(entry)].clone(),
            files: Vec::with_capacity(units.len()),
        };
        for (index, unit) in units.iter().enumerate() {
            let target = &targets[&resolved(&unit.path)];
            let line = breakpoint.filter(|_| index == 0);
            let code = render(unit, target, &targets, line, source_maps)?;
            let mut file = create_exclusively(target)?;
            program.files.push(target.clone());
            file.write_all(code.as_bytes())
                .map_err(|error| NullScriptError::writing(target, error))?;
        }
        Ok(program)
    }
}

fn resolved(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn local_import(importer: &Path, specifier: &str) -> Option<PathBuf> {
    let is_relative = specifier.starts_with("./") || specifier.starts_with("../");
    (is_relative && specifier.ends_with(".ns"))
        .then(|| importer.parent().unwrap_or(Path::new("")).join(specifier))
}

pub fn compile_graph(entry: &Path) -> Result<Vec<Checked>, NullScriptError> {
    let mut units: Vec<Checked> = Vec::new();
    let mut problems = Vec::new();
    let mut pending = vec![entry.to_path_buf()];
    let mut visited = Vec::new();
    while let Some(path) = pending.pop() {
        let identity = resolved(&path);
        if visited.contains(&identity) {
            continue;
        }
        visited.push(identity);
        let source = read_source(&path)?;
        match compile_with(&source, &|_| None) {
            Ok(compiled) => {
                pending.extend(
                    compiled
                        .imports
                        .iter()
                        .filter_map(|specifier| local_import(&path, specifier))
                        .filter(|import| import.is_file()),
                );
                let analysis = analyze(&compiled.code, compiled.is_module);
                units.push(Checked {
                    path,
                    source,
                    compiled,
                    analysis,
                });
            }
            Err(diagnostics) => problems.push(SourceProblems {
                path,
                source,
                diagnostics,
            }),
        }
    }
    problems.extend(
        inspect(&mut units)
            .into_iter()
            .filter(SourceProblems::has_errors),
    );
    if problems.is_empty() {
        Ok(units)
    } else {
        Err(NullScriptError::Syntax(problems))
    }
}

pub fn unique_suffix() -> String {
    let nanoseconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    format!("{}-{nanoseconds:x}", std::process::id())
}

fn temporary_path(unit: &Checked, suffix: &str) -> PathBuf {
    let stem = unit.path.file_stem().unwrap_or_default().to_string_lossy();
    let extension = if unit.compiled.is_module {
        "mjs"
    } else {
        "cjs"
    };
    unit.path
        .with_file_name(format!(".{stem}.{suffix}.{extension}"))
}

fn create_exclusively(path: &Path) -> Result<File, NullScriptError> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| NullScriptError::writing(path, error))
}

fn render(
    unit: &Checked,
    target: &Path,
    targets: &HashMap<PathBuf, PathBuf>,
    breakpoint: Option<usize>,
    source_maps: bool,
) -> Result<String, NullScriptError> {
    let rewritten = compile_with(&unit.source, &|specifier| {
        let import = local_import(&unit.path, specifier)?;
        let file = targets
            .get(&resolved(&import))?
            .file_name()?
            .to_string_lossy()
            .into_owned();
        let directory = specifier
            .rfind('/')
            .map_or("", |slash| &specifier[..=slash]);
        Some(format!("{directory}{file}"))
    })
    .map_err(|diagnostics| {
        NullScriptError::Syntax(vec![SourceProblems {
            path: unit.path.clone(),
            source: unit.source.clone(),
            diagnostics,
        }])
    })?;
    let mut code = rewritten.code;
    if let Some(line) = breakpoint {
        code.insert_str(
            breakpoint_offset(&rewritten.statements, line)?,
            "debugger; ",
        );
    }
    if !source_maps {
        return Ok(code);
    }
    let name = |path: &Path| {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    let map = inline_source_map(
        &name(target),
        &name(&unit.path),
        &unit.source,
        &rewritten.segments,
    );
    code.push_str(&format!("\n//# sourceMappingURL={map}\n"));
    Ok(code)
}

fn breakpoint_offset(
    statements: &[crate::compiler::Statement],
    line: usize,
) -> Result<usize, NullScriptError> {
    if let Some(statement) = statements.iter().find(|statement| statement.line == line) {
        return Ok(statement.offset);
    }
    let nearest = statements
        .iter()
        .map(|statement| statement.line)
        .min_by_key(|candidate| candidate.abs_diff(line));
    let hint = nearest.map_or(String::new(), |nearest| {
        format!(" The nearest line that does is {nearest}.")
    });
    Err(NullScriptError::message(format!(
        "No statement starts on line {line}.{hint}"
    )))
}

pub fn spawn(command: &mut Command) -> Result<Child, NullScriptError> {
    command.spawn().map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            NullScriptError::message("This needs Node.js. Install it from https://nodejs.org and make sure 'node' is on your PATH.")
        } else {
            NullScriptError::message(format!("Cannot start the program: {error}"))
        }
    })
}

pub fn execute(command: &mut Command) -> Result<ExitCode, NullScriptError> {
    let mut child = spawn(command)?;
    signals::forward_to(&child);
    let status = child.wait()?;
    Ok(exit_code(status))
}

fn exit_code(status: ExitStatus) -> ExitCode {
    #[cfg(unix)]
    let signal = std::os::unix::process::ExitStatusExt::signal(&status).map(|signal| 128 + signal);
    #[cfg(not(unix))]
    let signal = None;
    let code = status.code().or(signal).unwrap_or(1);
    ExitCode::from(u8::try_from(code & 0xff).unwrap_or(1))
}

#[cfg(unix)]
mod signals {
    use std::process::Child;
    use std::sync::atomic::{AtomicI32, Ordering};

    static CHILD: AtomicI32 = AtomicI32::new(0);

    extern "C" fn forward(signal: libc::c_int) {
        let child = CHILD.load(Ordering::Relaxed);
        if child > 0 {
            unsafe {
                libc::kill(child, signal);
            }
        }
    }

    pub fn forward_to(child: &Child) {
        CHILD.store(child.id() as i32, Ordering::Relaxed);
        let handler = forward as extern "C" fn(libc::c_int) as libc::sighandler_t;
        unsafe {
            libc::signal(libc::SIGTERM, handler);
            libc::signal(libc::SIGHUP, handler);
            libc::signal(libc::SIGINT, libc::SIG_IGN);
            libc::signal(libc::SIGQUIT, libc::SIG_IGN);
        }
    }
}

#[cfg(not(unix))]
mod signals {
    pub fn forward_to(_child: &std::process::Child) {}
}
