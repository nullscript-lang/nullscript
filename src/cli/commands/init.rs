use crate::cli::args::InitArgs;
use crate::cli::Outcome;
use crate::config::loader::NullScriptConfig;
use crate::errors::NullScriptError;
use colored::Colorize;
use std::env;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const TEST_FILE: &str = r#"importing { test } from "node:test";
importing assert from "node:assert/strict";
importing { greet } from "../src/greet.ns";

test("greets by name", () => {
    assert.equal(greet("World"), "Hello, World!");
});
"#;

const GREET_FILE: &str = r#"exporting func greet(name) {
    return `Hello, ${name}!`;
}
"#;

const MAIN_FILE: &str = r#"importing { greet } from "./greet.ns";

constant name = "NullScript";

incase (name.length above 0) {
    terminal.log(greet(name));
} orelse {
    terminal.error("Who should I greet?");
}
"#;

const GITIGNORE_FILE: &str = "/dist/\n/reports/\nnode_modules/\n*.log\n.DS_Store\n.env\n";

pub fn run(args: InitArgs) -> Outcome {
    let current = env::current_dir()?;
    let (root, name) = match args.name {
        Some(name) => (current.join(&name), name),
        None => {
            let name = current
                .file_name()
                .map_or("nullscript-project".into(), |name| {
                    name.to_string_lossy().into_owned()
                });
            (current, name)
        }
    };
    let package_name = package_name(&name)?;
    if !args.force && is_occupied(&root)? {
        return Err(NullScriptError::message(format!(
            "Directory '{}' is not empty. Use --force to initialize anyway; existing files are kept.",
            root.display()
        )));
    }
    println!(
        "{}",
        format!("🚀 Initializing NullScript project: {package_name}").cyan()
    );
    println!("{}", "=".repeat(50).bright_black());
    let config = NullScriptConfig::default().to_pretty_json()? + "\n";
    let package = package_file(&package_name)?;
    let files: [(&str, &str); 6] = [
        ("src/main.ns", MAIN_FILE),
        ("src/greet.ns", GREET_FILE),
        ("tests/greet.test.ns", TEST_FILE),
        ("nsconfig.json", &config),
        ("package.json", &package),
        (".gitignore", GITIGNORE_FILE),
    ];
    for (file, content) in files {
        let created = create_file(&root.join(file), content)?;
        println!(
            "   {} {file}",
            if created {
                "✅ Created"
            } else {
                "⏭️  Kept existing"
            }
        );
    }
    println!("\n{}", "🎉 Project initialized successfully!".green());
    println!("\n{}", "Next steps:".cyan());
    if root != env::current_dir()? {
        println!("  cd {}", name.yellow());
    }
    println!(
        "  {}      # run the project",
        "nsc run src/main.ns".yellow()
    );
    println!("  {}                # build to dist/", "nsc build".yellow());
    println!("  {}                 # run the tests", "npm test".yellow());
    Ok(ExitCode::SUCCESS)
}

fn package_name(name: &str) -> Result<String, NullScriptError> {
    let leaf = PathBuf::from(name)
        .file_name()
        .map(|leaf| leaf.to_string_lossy().into_owned())
        .unwrap_or_default();
    let normalized: String = leaf
        .to_lowercase()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || "-_.".contains(character) {
                character
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = normalized.trim_matches(['-', '.', '_']);
    if trimmed.is_empty() {
        return Err(NullScriptError::message(format!(
            "'{name}' is not a usable project name."
        )));
    }
    Ok(trimmed.to_string())
}

fn is_occupied(root: &Path) -> Result<bool, NullScriptError> {
    match fs::read_dir(root) {
        Ok(mut entries) => Ok(entries.next().is_some()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(NullScriptError::reading(root, error)),
    }
}

fn create_file(path: &Path, content: &str) -> Result<bool, NullScriptError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| NullScriptError::writing(parent, error))?;
    }
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path);
    match file.and_then(|mut file| file.write_all(content.as_bytes())) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(NullScriptError::writing(path, error)),
    }
}

fn package_file(name: &str) -> Result<String, NullScriptError> {
    let package = serde_json::json!({
        "name": name,
        "version": "1.0.0",
        "private": true,
        "type": "module",
        "main": "dist/main.js",
        "scripts": {
            "build": "nsc build",
            "dev": "nsc dev src",
            "start": "nsc run src/main.ns",
            "test": "nsc build src --outDir dist/test/src && nsc build tests --outDir dist/test/tests && node --test dist/test/tests/*.test.js"
        },
        "license": "MIT"
    });
    serde_json::to_string_pretty(&package)
        .map(|text| text + "\n")
        .map_err(|error| NullScriptError::message(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::check;

    #[test]
    fn templates_compile() {
        for source in [MAIN_FILE, GREET_FILE, TEST_FILE] {
            assert!(check(source).is_empty());
        }
    }

    #[test]
    fn normalizes_package_names() {
        assert_eq!(package_name("My App").unwrap(), "my-app");
        assert_eq!(package_name("a/b\"); evil(\"").unwrap(), "b----evil");
        assert!(package_name("../..").is_err());
    }
}
