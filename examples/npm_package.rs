use serde_json::Value;
use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;

const RELEASES: &str = "https://github.com/nullscript-lang/nullscript/releases/download";

const PLATFORMS: [&str; 5] = [
    "darwin-arm64",
    "darwin-x64",
    "linux-arm64",
    "linux-x64",
    "win32-x64",
];

const LAUNCHER: &str = r#"#!/usr/bin/env node
const { spawn } = require("node:child_process");
const { existsSync } = require("node:fs");
const { constants } = require("node:os");
const path = require("node:path");

const platform = `${process.platform}-${process.arch}`;
const program = process.platform === "win32" ? "nsc.exe" : "nsc";
const binary = path.join(__dirname, "binaries", platform, program);
if (!existsSync(binary)) {
  console.error(
    `NullScript has no prebuilt binary for ${platform}.\n` +
      "Build it from source: cargo install --git https://github.com/nullscript-lang/nullscript",
  );
  process.exit(1);
}
const child = spawn(binary, process.argv.slice(2), {
  argv0: "COMMAND",
  stdio: "inherit",
});
for (const signal of ["SIGTERM", "SIGHUP"]) {
  process.on(signal, () => child.kill(signal));
}
process.on("SIGINT", () => {});
child.on("error", (error) => {
  console.error(`Cannot start NullScript: ${error.message}`);
  process.exit(1);
});
child.on("exit", (code, signal) => {
  process.exit(code ?? 128 + constants.signals[signal]);
});
"#;

fn main() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let version = env!("CARGO_PKG_VERSION");
    let manifest: Value = serde_json::from_str(&fs::read_to_string(root.join("package.json"))?)?;
    if manifest["version"] != version {
        return Err("The versions in package.json and Cargo.toml differ".into());
    }
    let output = root.join("target/npm");
    if output.exists() {
        fs::remove_dir_all(&output)?;
    }
    let binaries = output.join("binaries");
    fs::create_dir_all(&binaries)?;
    if env::args().any(|argument| argument == "--local") {
        copy_binaries(&root.join("binaries"), &binaries)?;
    } else {
        download_binaries(version, &output, &binaries)?;
    }
    for platform in PLATFORMS {
        let binary = binaries.join(platform).join(program(platform));
        if !binary.is_file() {
            return Err(format!("The program for {platform} is missing").into());
        }
        make_executable(&binary)?;
    }
    check_version(&binaries, version)?;
    for command in ["nsc", "nullscript"] {
        let file = output.join(format!("{command}.js"));
        fs::write(&file, LAUNCHER.replace("COMMAND", command))?;
        make_executable(&file)?;
    }
    println!(
        "NullScript {version} is ready for {} systems",
        PLATFORMS.len()
    );
    Ok(())
}

fn program(platform: &str) -> &'static str {
    if platform.starts_with("win32") {
        "nsc.exe"
    } else {
        "nsc"
    }
}

fn copy_binaries(source: &Path, target: &Path) -> Result<(), Box<dyn Error>> {
    for platform in PLATFORMS {
        let folder = target.join(platform);
        fs::create_dir_all(&folder)?;
        let name = program(platform);
        let binary = source.join(platform).join(name);
        fs::copy(&binary, folder.join(name))
            .map_err(|error| format!("Cannot copy {}: {error}", binary.display()))?;
    }
    Ok(())
}

fn download_binaries(version: &str, output: &Path, target: &Path) -> Result<(), Box<dyn Error>> {
    let url = format!("{RELEASES}/v{version}/nullscript-binaries.tar.gz");
    let archive = output.join("binaries.tar.gz");
    println!("Downloading {url}");
    let downloaded = Command::new("curl")
        .args(["--fail", "--location", "--silent", "--show-error"])
        .args(["--proto", "=https", "--output"])
        .arg(&archive)
        .arg(&url)
        .status()?;
    if !downloaded.success() || !archive.is_file() {
        return Err(format!(
            "The GitHub release v{version} has no programs yet. Merge to main and wait for the Release workflow, then try again."
        )
        .into());
    }
    let unpacked = Command::new("tar")
        .arg("-xzf")
        .arg(&archive)
        .arg("-C")
        .arg(target)
        .status()?;
    if !unpacked.success() {
        return Err("The download could not be unpacked".into());
    }
    fs::remove_file(&archive)?;
    Ok(())
}

fn check_version(binaries: &Path, version: &str) -> Result<(), Box<dyn Error>> {
    let system = match env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    };
    let processor = match env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    let platform = format!("{system}-{processor}");
    if !PLATFORMS.contains(&platform.as_str()) {
        return Ok(());
    }
    let output = Command::new(binaries.join(&platform).join(program(&platform)))
        .arg("--version")
        .output()?;
    let found = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if found == format!("nsc v{version}") {
        Ok(())
    } else {
        Err(format!("Expected version {version}, but the program says '{found}'").into())
    }
}

#[cfg(unix)]
fn make_executable(file: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(file, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn make_executable(_: &Path) -> std::io::Result<()> {
    Ok(())
}
