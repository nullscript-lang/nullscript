use super::build::Checked;
use crate::compiler::Severity;
use crate::validation::{closest, Exports, Finding, ImportedName};
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Default)]
struct Directories {
    listings: HashMap<PathBuf, HashSet<String>>,
}

impl Directories {
    fn names(&mut self, directory: &Path) -> &HashSet<String> {
        if !self.listings.contains_key(directory) {
            let names = fs::read_dir(directory)
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect();
            self.listings.insert(directory.to_path_buf(), names);
        }
        &self.listings[directory]
    }

    fn has(&mut self, file: &Path) -> bool {
        let (Some(directory), Some(name)) = (file.parent(), file.file_name()) else {
            return false;
        };
        self.names(directory)
            .contains(name.to_string_lossy().as_ref())
            || file.exists()
    }

    fn similar(&mut self, file: &Path) -> Option<String> {
        let wanted = file.file_name()?.to_string_lossy().into_owned();
        let names = self.names(file.parent()?);
        closest(&wanted, names.iter().map(String::as_str)).map(str::to_string)
    }
}

pub fn check_imports(files: &mut [Checked]) {
    if files.iter().all(|file| file.analysis.imports.is_empty()) {
        return;
    }
    let base = env::current_dir().unwrap_or_default();
    let exports: HashMap<PathBuf, Exports> = files
        .iter()
        .filter(|file| {
            file.analysis
                .findings
                .iter()
                .all(|finding| finding.code != "invalid-syntax")
        })
        .map(|file| (clean(&base, &file.path), file.analysis.exports.clone()))
        .collect();
    let mut directories = Directories::default();
    for file in files {
        let folder = clean(&base, file.path.parent().unwrap_or(Path::new("")));
        let findings: Vec<Finding> = file
            .analysis
            .imports
            .iter()
            .filter_map(|import| check_import(&folder, import, &exports, &mut directories))
            .collect();
        file.analysis.findings.extend(findings);
    }
}

fn check_import(
    folder: &Path,
    import: &ImportedName,
    exports: &HashMap<PathBuf, Exports>,
    directories: &mut Directories,
) -> Option<Finding> {
    let specifier = &import.specifier;
    let is_relative = specifier.starts_with("./") || specifier.starts_with("../");
    let stem = specifier
        .strip_suffix(".js")
        .or_else(|| specifier.strip_suffix(".ns"))
        .filter(|_| is_relative)?;
    let target = join(folder, &format!("{stem}.ns"));
    let finding = |severity, code, message, help| {
        Some(Finding {
            severity,
            start: import.start,
            end: import.end,
            code,
            message,
            help,
        })
    };
    let Some(name) = &import.name else {
        let is_known = exports.contains_key(&target)
            || directories.has(&target)
            || directories.has(&join(folder, specifier));
        if is_known {
            return None;
        }
        let severity = if specifier.ends_with(".js") {
            Severity::Warning
        } else {
            Severity::Error
        };
        return finding(
            severity,
            "missing-file",
            format!("There is no file '{stem}.ns'."),
            directories.similar(&target).map_or_else(
                || "Check the path. It starts from the folder of this file.".to_string(),
                |name| format!("Did you mean '{name}'?"),
            ),
        );
    };
    let known = exports.get(&target)?;
    if known.forwards_everything || known.names.contains(name) {
        return None;
    }
    let help = if name == "default" {
        "Add 'exporting default' there, or import a name in braces: 'importing { name } from ...'."
            .to_string()
    } else {
        closest(name, known.names.iter().map(String::as_str)).map_or_else(
            || {
                if known.names.is_empty() {
                    "That file exports nothing. Put 'exporting' in front of what you need."
                        .to_string()
                } else {
                    format!("It exports {}.", known.names.join(", "))
                }
            },
            |similar| format!("Did you mean '{similar}'?"),
        )
    };
    let message = if name == "default" {
        format!("'{stem}.ns' has no default export.")
    } else {
        format!("'{stem}.ns' does not export '{name}'.")
    };
    finding(Severity::Error, "missing-export", message, help)
}

fn join(folder: &Path, relative: &str) -> PathBuf {
    clean(folder, Path::new(relative))
}

fn clean(start: &Path, path: &Path) -> PathBuf {
    path.components()
        .fold(start.to_path_buf(), |mut result, component| {
            match component {
                Component::ParentDir => {
                    result.pop();
                }
                Component::CurDir => {}
                _ => result.push(component),
            }
            result
        })
}
