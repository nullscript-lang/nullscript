use super::node::{execute, Program};
use crate::errors::NullScriptError;
use crate::project::Checked;
use clap::ValueEnum;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum RuntimeChoice {
    Auto,
    Bun,
    Node,
}

pub enum Runtime {
    Bun(PathBuf),
    Node,
}

const MINIMUM_BUN: &str = "1.5.0";

const MISSING: &str = "Nothing is installed that can run your program.\n\nInstall Node.js from https://nodejs.org or Bun from https://bun.com.";

fn find_program(name: &str) -> Option<PathBuf> {
    let file = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    env::split_paths(&env::var_os("PATH")?)
        .filter(|folder| folder.is_absolute())
        .map(|folder| folder.join(&file))
        .find(|candidate| candidate.is_file())
}

fn is_supported(version: &str) -> bool {
    let numbers = |text: &str| -> Vec<u32> {
        text.split(['.', '-'])
            .take(3)
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    numbers(version) >= numbers(MINIMUM_BUN)
}

pub fn version_of(program: &Path) -> Option<String> {
    let output = Command::new(program).arg("--version").output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn find_bun() -> Option<PathBuf> {
    find_program("bun")
        .filter(|program| version_of(program).is_some_and(|version| is_supported(&version)))
}

impl Runtime {
    pub fn choose(choice: Option<RuntimeChoice>) -> Result<Self, NullScriptError> {
        let choice = match choice {
            Some(choice) => choice,
            None => from_environment()?,
        };
        match choice {
            RuntimeChoice::Node => Ok(Self::Node),
            RuntimeChoice::Bun => find_bun().map(Self::Bun).ok_or_else(|| {
                NullScriptError::message(format!(
                    "Bun {MINIMUM_BUN} or newer was not found. Install it from https://bun.com."
                ))
            }),
            RuntimeChoice::Auto => match find_bun() {
                Some(program) => Ok(Self::Bun(program)),
                None if find_program("node").is_some() => Ok(Self::Node),
                None => Err(NullScriptError::message(MISSING)),
            },
        }
    }

    pub fn command(&self) -> Command {
        match self {
            Self::Bun(program) => {
                let mut command = Command::new(program);
                command.args(["--no-install", "--no-env-file"]);
                command
            }
            Self::Node => Command::new("node"),
        }
    }

    pub fn run(&self, entry: &Path, arguments: &[String]) -> Result<ExitCode, NullScriptError> {
        match self {
            Self::Bun(_) => {
                let files = super::node::compile_graph(entry)?;
                let loader = Loader::create(&files)?;
                execute(
                    self.command()
                        .arg("--preload")
                        .arg(&loader.path)
                        .arg(real_path(entry))
                        .args(arguments),
                )
            }
            Self::Node => {
                let program = Program::prepare(entry)?;
                execute(
                    self.command()
                        .arg("--enable-source-maps")
                        .arg(&program.entry)
                        .args(arguments),
                )
            }
        }
    }
}

fn from_environment() -> Result<RuntimeChoice, NullScriptError> {
    match env::var("NULLSCRIPT_RUNTIME").as_deref() {
        Err(_) | Ok("") => Ok(RuntimeChoice::Auto),
        Ok(name) => RuntimeChoice::from_str(name, true).map_err(|_| {
            NullScriptError::message(format!(
                "NULLSCRIPT_RUNTIME is '{name}'. Use 'auto', 'bun', or 'node'."
            ))
        }),
    }
}

fn real_path(path: &Path) -> PathBuf {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    match real.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        Some(plain) if !plain.starts_with("UNC\\") => PathBuf::from(plain),
        _ => real,
    }
}

struct Loader {
    path: PathBuf,
}

impl Drop for Loader {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

impl Loader {
    fn create(files: &[Checked]) -> Result<Self, NullScriptError> {
        let sources: serde_json::Map<String, serde_json::Value> = files
            .iter()
            .map(|file| {
                (
                    real_path(&file.path).to_string_lossy().into_owned(),
                    file.compiled.code.clone().into(),
                )
            })
            .collect();
        let sources = serde_json::Value::Object(sources).to_string();
        let sources = serde_json::Value::String(sources);
        let code = format!(
            "import {{ plugin }} from \"bun\";\nconst files = new Map(Object.entries(JSON.parse({sources})));\nplugin({{\n  name: \"nullscript\",\n  setup(build) {{\n    build.onLoad({{ filter: /\\.ns$/ }}, ({{ path }}) => {{\n      const contents = files.get(path);\n      if (contents === undefined) {{\n        throw new Error(`${{path}} was not compiled. Import it with a fixed path.`);\n      }}\n      return {{ contents, loader: \"jsx\" }};\n    }});\n  }},\n}});\n"
        );
        let path = env::temp_dir().join(format!("{}.mjs", super::node::unique_suffix()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options
            .open(&path)
            .map_err(|error| NullScriptError::writing(&path, error))?;
        let loader = Self { path };
        file.write_all(code.as_bytes())
            .map_err(|error| NullScriptError::writing(&loader.path, error))?;
        Ok(loader)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_tested_versions_of_bun() {
        assert!(!is_supported("1.4.5"));
        assert!(is_supported("1.5.0"));
        assert!(is_supported("1.10.0-canary.1"));
        assert!(!is_supported("unknown"));
    }
}
