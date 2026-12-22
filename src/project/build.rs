use super::files::read_source;
use super::imports::check_imports;
use crate::compiler::{compile, compile_without_positions, render_source_map, Compiled};
use crate::errors::{NullScriptError, SourceProblems};
use crate::validation::{analyze, locate, validate, Analysis};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub struct Output {
    pub source: PathBuf,
    pub target: PathBuf,
    pub code: String,
    pub source_map: Option<String>,
}

pub fn output_path(source: &Path, root: &Path, out_dir: &Path) -> PathBuf {
    let relative = match source.strip_prefix(root) {
        Ok(relative) if !relative.as_os_str().is_empty() => relative,
        _ => source.file_name().map_or(source, Path::new),
    };
    out_dir.join(relative).with_extension("js")
}

pub struct Checked {
    pub path: PathBuf,
    pub source: String,
    pub compiled: Compiled,
    pub analysis: Analysis,
}

pub fn compile_file(path: &Path) -> Result<Checked, NullScriptError> {
    compile_source(path, false)
}

fn compile_source(path: &Path, tracks_positions: bool) -> Result<Checked, NullScriptError> {
    let source = read_source(path)?;
    let result = if tracks_positions {
        compile(&source)
    } else {
        compile_without_positions(&source)
    };
    match result {
        Ok(compiled) => {
            let analysis = analyze(&compiled.code, compiled.is_module);
            Ok(Checked {
                path: path.to_path_buf(),
                source,
                compiled,
                analysis,
            })
        }
        Err(_) => Err(NullScriptError::Syntax(vec![SourceProblems {
            path: path.to_path_buf(),
            diagnostics: validate(&source),
            source,
        }])),
    }
}

pub fn check_files(
    sources: &[PathBuf],
) -> Result<(Vec<Checked>, Vec<SourceProblems>), NullScriptError> {
    collect_checked(in_parallel(sources, |source| compile_file(source)))
}

fn collect_checked(
    results: Vec<Result<Checked, NullScriptError>>,
) -> Result<(Vec<Checked>, Vec<SourceProblems>), NullScriptError> {
    let mut checked = Vec::with_capacity(results.len());
    let mut problems = Vec::new();
    for result in results {
        match result {
            Ok(file) => checked.push(file),
            Err(NullScriptError::Syntax(files)) => problems.extend(files),
            Err(error) => return Err(error),
        }
    }
    problems.extend(inspect(&mut checked));
    problems.sort_by(|left, right| left.path.cmp(&right.path));
    Ok((checked, problems))
}

pub fn inspect(files: &mut [Checked]) -> Vec<SourceProblems> {
    check_imports(files);
    let found: Vec<&Checked> = files
        .iter()
        .filter(|file| !file.analysis.findings.is_empty())
        .collect();
    in_parallel(&found, |file| problems_in(file))
        .into_iter()
        .flatten()
        .collect()
}

fn problems_in(file: &Checked) -> Option<SourceProblems> {
    let positioned = compile(&file.source).ok()?;
    Some(SourceProblems {
        path: file.path.clone(),
        source: file.source.clone(),
        diagnostics: locate(&file.analysis.findings, &positioned),
    })
}

pub struct Build {
    pub outputs: Vec<Output>,
    pub warnings: Vec<SourceProblems>,
}

pub fn compile_files(
    sources: &[PathBuf],
    root: &Path,
    out_dir: &Path,
    source_maps: bool,
) -> Result<Build, NullScriptError> {
    let results = in_parallel(sources, |source| compile_source(source, source_maps));
    let (checked, problems) = collect_checked(results)?;
    if problems.iter().any(SourceProblems::has_errors) {
        return Err(NullScriptError::Syntax(problems));
    }
    let outputs = checked
        .into_iter()
        .map(|file| {
            let target = output_path(&file.path, root, out_dir);
            with_source_map(&file.path, target, &file.source, file.compiled, source_maps)
        })
        .collect();
    Ok(Build {
        outputs,
        warnings: problems,
    })
}

pub fn write_outputs(outputs: &[Output]) -> Result<(), NullScriptError> {
    let directories: BTreeSet<&Path> = outputs
        .iter()
        .filter_map(|output| output.target.parent())
        .collect();
    for directory in directories {
        fs::create_dir_all(directory)
            .map_err(|error| NullScriptError::writing(directory, error))?;
    }
    in_parallel(outputs, write_output).into_iter().collect()
}

fn in_parallel<Item: Sync, Value: Send>(
    items: &[Item],
    work: impl Fn(&Item) -> Value + Sync,
) -> Vec<Value> {
    const MINIMUM_PER_THREAD: usize = 8;
    let available = thread::available_parallelism().map_or(1, usize::from);
    let threads = available.min(items.len().div_ceil(MINIMUM_PER_THREAD));
    if threads <= 1 {
        return items.iter().map(work).collect();
    }
    let next = AtomicUsize::new(0);
    let take_items = || {
        let mut finished = Vec::new();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(index) else {
                return finished;
            };
            finished.push((index, work(item)));
        }
    };
    let mut results: Vec<(usize, Value)> = thread::scope(|scope| {
        let workers: Vec<_> = (0..threads).map(|_| scope.spawn(take_items)).collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("a build worker panicked"))
            .collect()
    });
    results.sort_unstable_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, value)| value).collect()
}

fn with_source_map(
    source: &Path,
    target: PathBuf,
    text: &str,
    compiled: Compiled,
    enabled: bool,
) -> Output {
    let mut code = compiled.code;
    let source_map = enabled.then(|| {
        let file = file_name(&target);
        let source_path = relative_path(target.parent().unwrap_or(Path::new("")), source);
        if !code.is_empty() && !code.ends_with('\n') {
            code.push('\n');
        }
        code.push_str(&format!("//# sourceMappingURL={file}.map\n"));
        render_source_map(&file, &source_path, text, &compiled.segments)
    });
    Output {
        source: source.to_path_buf(),
        target,
        code,
        source_map,
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn relative_path(from: &Path, to: &Path) -> String {
    let absolute = |path: &Path| std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let (from, to) = (absolute(from), absolute(to));
    let shared = from
        .components()
        .zip(to.components())
        .take_while(|(left, right)| left == right)
        .count();
    let ascents = from.components().skip(shared).map(|_| "..".to_string());
    let descents = to
        .components()
        .skip(shared)
        .map(|component| component.as_os_str().to_string_lossy().into_owned());
    ascents.chain(descents).collect::<Vec<_>>().join("/")
}

fn write_output(output: &Output) -> Result<(), NullScriptError> {
    let write = |path: &Path, content: &str| {
        fs::write(path, content).map_err(|error| NullScriptError::writing(path, error))
    };
    write(&output.target, &output.code)?;
    if let Some(source_map) = &output.source_map {
        write(&source_map_path(&output.target), source_map)?;
    }
    Ok(())
}

pub fn source_map_path(target: &Path) -> PathBuf {
    target.with_extension("js.map")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_directory_structure() {
        let path = output_path(
            Path::new("src/a/b.test.ns"),
            Path::new("src"),
            Path::new("dist"),
        );
        assert_eq!(path, Path::new("dist/a/b.test.js"));
    }

    #[test]
    fn flattens_single_files() {
        let path = output_path(
            Path::new("src/a.ns"),
            Path::new("src/a.ns"),
            Path::new("dist"),
        );
        assert_eq!(path, Path::new("dist/a.js"));
    }

    #[test]
    fn relates_paths() {
        assert_eq!(
            relative_path(Path::new("dist/a"), Path::new("src/a/b.ns")),
            "../../src/a/b.ns"
        );
    }
}
