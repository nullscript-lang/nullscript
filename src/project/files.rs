use crate::errors::NullScriptError;
use std::fs;
use std::path::{Component, Path, PathBuf};
use walkdir::WalkDir;

const ALWAYS_EXCLUDED: &[&str] = &["node_modules", ".git"];

pub fn is_nullscript(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "ns")
}

pub fn read_source(path: &Path) -> Result<String, NullScriptError> {
    fs::read_to_string(path).map_err(|error| NullScriptError::reading(path, error))
}

pub fn find_sources(root: &Path, excluded: &[String]) -> Result<Vec<PathBuf>, NullScriptError> {
    find_files(root, excluded, is_nullscript)
}

pub fn find_files(
    root: &Path,
    excluded: &[String],
    accepts: impl Fn(&Path) -> bool,
) -> Result<Vec<PathBuf>, NullScriptError> {
    let walker = WalkDir::new(root)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| {
            entry.depth() == 0
                || !entry
                    .path()
                    .strip_prefix(root)
                    .is_ok_and(|relative| is_excluded(relative, excluded))
        });
    let mut files = Vec::new();
    for entry in walker {
        let entry = entry
            .map_err(|error| NullScriptError::message(format!("Cannot scan directory: {error}")))?;
        if entry.file_type().is_file() && accepts(entry.path()) {
            files.push(entry.into_path());
        }
    }
    Ok(files)
}

fn is_excluded(relative: &Path, excluded: &[String]) -> bool {
    let matches_component = |pattern: &str| {
        relative
            .components()
            .any(|component| component.as_os_str() == pattern)
    };
    ALWAYS_EXCLUDED
        .iter()
        .any(|pattern| matches_component(pattern))
        || excluded.iter().any(|pattern| {
            let pattern = normalize(pattern);
            if pattern.contains(['*', '?']) {
                matches_glob(&pattern, &normalize(&relative.to_string_lossy()))
            } else {
                matches_component(&pattern) || relative.starts_with(&pattern)
            }
        })
}

pub fn is_included(path: &Path, base: &Path, patterns: &[String]) -> bool {
    let relative: PathBuf = path
        .strip_prefix(base)
        .unwrap_or(path)
        .components()
        .filter(|component| !matches!(component, Component::CurDir))
        .collect();
    let relative = normalize(&relative.to_string_lossy());
    patterns
        .iter()
        .any(|pattern| matches_glob(&normalize(pattern), &relative))
}

fn normalize(pattern: &str) -> String {
    let pattern = pattern.replace('\\', "/");
    pattern
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_string()
}

fn matches_glob(pattern: &str, path: &str) -> bool {
    let patterns: Vec<&str> = pattern.split('/').collect();
    let parts: Vec<&str> = path.split('/').collect();
    matches_sequence(
        &patterns,
        &parts,
        |pattern| *pattern == "**",
        |pattern, part| {
            let pattern: Vec<char> = pattern.chars().collect();
            let part: Vec<char> = part.chars().collect();
            matches_sequence(
                &pattern,
                &part,
                |symbol| *symbol == '*',
                |symbol, character| *symbol == '?' || symbol == character,
            )
        },
    )
}

fn matches_sequence<T, U>(
    pattern: &[T],
    values: &[U],
    is_wildcard: impl Fn(&T) -> bool,
    matches: impl Fn(&T, &U) -> bool,
) -> bool {
    let (mut position, mut index) = (0, 0);
    let mut retry: Option<(usize, usize)> = None;
    while index < values.len() {
        if pattern.get(position).is_some_and(&is_wildcard) {
            retry = Some((position, index));
            position += 1;
        } else if pattern
            .get(position)
            .is_some_and(|expected| matches(expected, &values[index]))
        {
            position += 1;
            index += 1;
        } else if let Some((wildcard, start)) = retry {
            position = wildcard + 1;
            index = start + 1;
            retry = Some((wildcard, index));
        } else {
            return false;
        }
    }
    pattern[position..].iter().all(is_wildcard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_globs() {
        assert!(matches_glob("src/**/*.ns", "src/main.ns"));
        assert!(matches_glob("src/**/*.ns", "src/a/b/main.ns"));
        assert!(!matches_glob("src/**/*.ns", "lib/main.ns"));
        assert!(!matches_glob("src/*.ns", "src/a/main.ns"));
        assert!(matches_glob("**/*.test.ns", "a/b.test.ns"));
        assert!(matches_glob("a?.ns", "ab.ns"));
    }

    #[test]
    fn excludes_whole_components_only() {
        let excluded = ["dist".to_string()];
        assert!(is_excluded(Path::new("dist/a.ns"), &excluded));
        assert!(is_excluded(Path::new("a/dist"), &excluded));
        assert!(!is_excluded(Path::new("distributed/a.ns"), &excluded));
        assert!(is_excluded(Path::new("a/node_modules"), &[]));
    }

    #[test]
    fn includes_relative_patterns() {
        let patterns = ["./src/**/*.ns".to_string()];
        assert!(is_included(
            Path::new("./src/a.ns"),
            Path::new("."),
            &patterns
        ));
        assert!(!is_included(
            Path::new("./test/a.ns"),
            Path::new("."),
            &patterns
        ));
    }
}
