use crate::errors::NullScriptError;
use sha2::{Sha256, Sha512};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Copy)]
pub enum Digest {
    Sha256,
    Sha512,
}

pub fn system_tool(name: &str) -> PathBuf {
    if cfg!(windows) {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        return PathBuf::from(root)
            .join("System32")
            .join(format!("{name}.exe"));
    }
    PathBuf::from(name)
}

pub fn fetch(url: &str, target: &Path, shows_progress: bool) -> Result<(), NullScriptError> {
    let mut command = Command::new(system_tool("curl"));
    command.args(["--fail", "--location", "--show-error", "--retry", "3"]);
    if url.starts_with("https://") {
        command.args(["--proto", "=https", "--tlsv1.2"]);
    }
    command.arg(if shows_progress {
        "--progress-bar"
    } else {
        "--silent"
    });
    let result = command.arg("--output").arg(target).arg(url).status();
    let status = match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound && cfg!(unix) => {
            fetch_with_wget(url, target)
        }
        other => other,
    }
    .map_err(|_| {
        NullScriptError::message("Downloading needs 'curl' or 'wget'. Install one of them first.")
    })?;
    if status.success() {
        Ok(())
    } else {
        Err(NullScriptError::message(format!(
            "Could not download {url}\nCheck your internet connection and try again."
        )))
    }
}

fn fetch_with_wget(url: &str, target: &Path) -> io::Result<std::process::ExitStatus> {
    Command::new("wget")
        .arg("-q")
        .arg("-O")
        .arg(target)
        .arg(url)
        .stdout(Stdio::null())
        .status()
}

pub fn verify(file: &Path, digest: Digest, expected: &str) -> Result<(), NullScriptError> {
    let actual = match digest {
        Digest::Sha256 => hash::<Sha256>(file),
        Digest::Sha512 => hash::<Sha512>(file),
    }?;
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(NullScriptError::message(
            "The download does not match its checksum, so it was not installed. Try again. If this keeps happening, your network may be changing downloads.",
        ))
    }
}

fn hash<Hasher: sha2::Digest + io::Write>(file: &Path) -> Result<String, NullScriptError> {
    let mut hasher = Hasher::new();
    io::copy(&mut File::open(file)?, &mut hasher)?;
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_changed_files() {
        let file = std::env::temp_dir().join(format!("nullscript-hash-{}", std::process::id()));
        std::fs::write(&file, "abc").unwrap();
        let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(verify(&file, Digest::Sha256, expected).is_ok());
        std::fs::write(&file, "abd").unwrap();
        assert!(verify(&file, Digest::Sha256, expected).is_err());
        std::fs::remove_file(&file).unwrap();
    }
}
