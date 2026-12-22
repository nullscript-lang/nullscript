use super::build::Checked;
use crate::compiler::Severity;
use crate::validation::{closest, Exports, Finding, ImportedName};
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub fn check_imports(files: &mut [Checked]) {
    let exports: HashMap<PathBuf, Exports> = files
        .iter()
        .filter(|file| {
            file.analysis
                .findings
                .iter()
                .all(|finding| finding.code != "invalid-syntax")
        })
        .map(|file| (normalize(&file.path), file.analysis.exports.clone()))
        .collect();
    for file in files {
        let findings: Vec<Finding> = file
            .analysis
            .imports
            .iter()
            .filter_map(|import| check_import(&file.path, import, &exports))
            .collect();
        file.analysis.findings.extend(findings);
    }
}

fn check_import(
    importer: &Path,
    import: &ImportedName,
    exports: &HashMap<PathBuf, Exports>,
) -> Option<Finding> {
    let specifier = &import.specifier;
    let is_relative = specifier.starts_with("./") || specifier.starts_with("../");
    let stem = specifier
        .strip_suffix(".js")
        .or_else(|| specifier.strip_suffix(".ns"))
        .filter(|_| is_relative)?;
    let base = importer.parent().unwrap_or(Path::new(""));
    let source = base.join(format!("{stem}.ns"));
    let target = normalize(&source);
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
        if exports.contains_key(&target) || source.exists() || base.join(specifier).exists() {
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
            similar_file(&source).map_or_else(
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

fn similar_file(source: &Path) -> Option<String> {
    let wanted = source.file_name()?.to_string_lossy();
    let names: Vec<String> = fs::read_dir(source.parent()?)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    closest(&wanted, names.iter().map(String::as_str)).map(str::to_string)
}

fn normalize(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    absolute
        .components()
        .fold(PathBuf::new(), |mut result, component| {
            if component == Component::ParentDir {
                result.pop();
            } else {
                result.push(component);
            }
            result
        })
}
