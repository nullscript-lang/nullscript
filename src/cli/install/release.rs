use super::bun::{make_executable, version_of};
use super::download::{fetch, verify, Digest};
use super::home::{replace_file, Home};
use crate::errors::NullScriptError;
use std::env;
use std::fs;

const RELEASES: &str = "https://github.com/nullscript-lang/nullscript/releases";

fn asset_name() -> String {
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
    let ending = if cfg!(windows) { ".exe" } else { "" };
    format!("nullscript-setup-{system}-{processor}{ending}")
}

fn is_newer(candidate: &str, current: &str) -> bool {
    let parts = |version: &str| -> Vec<u64> {
        version
            .split('.')
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    parts(candidate) > parts(current)
}

fn is_version(text: &str) -> bool {
    text.split('.').count() == 3
        && text
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

pub enum Update {
    Current,
    Installed(String),
}

pub fn update(home: &Home) -> Result<Update, NullScriptError> {
    let releases = env::var("NULLSCRIPT_RELEASES").unwrap_or_else(|_| RELEASES.to_string());
    let workspace = home.temporary_folder()?;
    let read = |url: String, name: &str| -> Result<String, NullScriptError> {
        let file = workspace.path.join(name);
        fetch(&url, &file, false)?;
        Ok(fs::read_to_string(&file)?)
    };
    let latest = read(format!("{releases}/latest/download/VERSION"), "VERSION")?;
    let latest = latest.trim();
    if !is_version(latest) {
        return Err(NullScriptError::message(
            "The release server gave an unexpected answer. Try again later.",
        ));
    }
    if !is_newer(latest, env!("CARGO_PKG_VERSION")) {
        return Ok(Update::Current);
    }
    let folder = format!("{releases}/download/v{latest}");
    let name = asset_name();
    let checksums = read(format!("{folder}/SHA256SUMS"), "SHA256SUMS")?;
    let expected = checksums
        .lines()
        .filter_map(|line| line.split_once("  "))
        .find(|(_, file)| *file == name)
        .map(|(checksum, _)| checksum)
        .ok_or_else(|| {
            NullScriptError::message(format!("Version {latest} has no file for this computer."))
        })?;
    let download = workspace.path.join(&name);
    fetch(&format!("{folder}/{name}"), &download, true)?;
    verify(&download, Digest::Sha256, expected)?;
    make_executable(&download)?;
    if version_of(&download).is_none_or(|version| !version.ends_with(latest)) {
        return Err(NullScriptError::message(
            "The new version does not start on this computer, so the current one was kept.",
        ));
    }
    replace_file(&download, &home.nsc())?;
    Ok(Update::Installed(latest.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_by_number() {
        assert!(is_newer("3.10.0", "3.9.9"));
        assert!(!is_newer("3.0.0", "3.0.0"));
        assert!(!is_newer("2.9.9", "3.0.0"));
        assert!(is_version("3.0.1"));
        assert!(!is_version("<html>"));
        assert!(!is_version("../1.0"));
    }
}
