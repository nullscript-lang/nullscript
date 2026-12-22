use super::files::read_source;
use crate::compiler::{compile, render_source_map, Compiled};
use crate::errors::{NullScriptError, SourceProblems};
use std::fs;
use std::path::{Path, PathBuf};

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

pub fn compile_file(path: &Path) -> Result<(String, Compiled), NullScriptError> {
    let source = read_source(path)?;
    match compile(&source) {
        Ok(compiled) => Ok((source, compiled)),
        Err(diagnostics) => Err(NullScriptError::Syntax(vec![SourceProblems {
            path: path.to_path_buf(),
            source,
            diagnostics,
        }])),
    }
}

pub fn compile_files(
    sources: &[PathBuf],
    root: &Path,
    out_dir: &Path,
    source_maps: bool,
) -> Result<Vec<Output>, NullScriptError> {
    let mut outputs = Vec::with_capacity(sources.len());
    let mut problems = Vec::new();
    for source in sources {
        match compile_file(source) {
            Ok((text, compiled)) => {
                let target = output_path(source, root, out_dir);
                outputs.push(with_source_map(
                    source,
                    target,
                    &text,
                    compiled,
                    source_maps,
                ));
            }
            Err(NullScriptError::Syntax(files)) => problems.extend(files),
            Err(error) => return Err(error),
        }
    }
    if problems.is_empty() {
        Ok(outputs)
    } else {
        Err(NullScriptError::Syntax(problems))
    }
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

pub fn write_output(output: &Output) -> Result<(), NullScriptError> {
    let write = |path: &Path, content: &str| {
        fs::write(path, content).map_err(|error| NullScriptError::writing(path, error))
    };
    if let Some(parent) = output.target.parent() {
        fs::create_dir_all(parent).map_err(|error| NullScriptError::writing(parent, error))?;
    }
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
