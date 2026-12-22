use serde_json::{json, Value};
use std::error::Error;
use std::fs;
use std::path::Path;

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
    let binaries = root.join("binaries");
    let output = root.join("target/npm");
    if output.exists() {
        fs::remove_dir_all(&output)?;
    }
    for platform in PLATFORMS {
        let program = if platform.starts_with("win32") {
            "nsc.exe"
        } else {
            "nsc"
        };
        let source = binaries.join(platform).join(program);
        if !source.is_file() {
            return Err(format!("{} is missing", source.display()).into());
        }
        let folder = output.join("binaries").join(platform);
        fs::create_dir_all(&folder)?;
        let target = folder.join(program);
        fs::copy(&source, &target)?;
        make_executable(&target)?;
    }
    for command in ["nsc", "nullscript"] {
        let file = output.join(format!("{command}.js"));
        fs::write(&file, LAUNCHER.replace("COMMAND", command))?;
        make_executable(&file)?;
    }
    for file in ["README.md", "LICENSE"] {
        fs::copy(root.join(file), output.join(file))?;
    }
    let manifest = fs::read_to_string(root.join("package.json"))?;
    fs::write(output.join("package.json"), published(&manifest)?)?;
    println!("{}", output.display());
    Ok(())
}

fn published(manifest: &str) -> Result<String, Box<dyn Error>> {
    let mut manifest: Value = serde_json::from_str(manifest)?;
    let fields = manifest
        .as_object_mut()
        .ok_or("package.json is not an object")?;
    if fields.get("version") != Some(&json!(env!("CARGO_PKG_VERSION"))) {
        return Err("The versions in package.json and Cargo.toml differ".into());
    }
    fields.remove("private");
    fields.remove("scripts");
    fields.insert(
        "bin".into(),
        json!({ "nsc": "nsc.js", "nullscript": "nullscript.js" }),
    );
    Ok(serde_json::to_string_pretty(&manifest)? + "\n")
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
