use super::bun;
use crate::errors::NullScriptError;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Home {
    pub root: PathBuf,
}

pub struct TemporaryFolder {
    pub path: PathBuf,
}

impl Drop for TemporaryFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn user_folder() -> Option<PathBuf> {
    let variable = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    env::var_os(variable)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

impl Home {
    pub fn find() -> Option<Self> {
        let chosen = env::var_os("NULLSCRIPT_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .filter(|path| path.is_absolute());
        let root = chosen.or_else(|| Some(user_folder()?.join(".nullscript")))?;
        Some(Self { root })
    }

    pub fn require() -> Result<Self, NullScriptError> {
        Self::find().ok_or_else(|| {
            NullScriptError::message(
                "Your home folder is unknown. Set NULLSCRIPT_HOME to the folder where NullScript should be installed.",
            )
        })
    }

    pub fn programs(&self) -> PathBuf {
        self.root.join("bin")
    }

    pub fn nsc(&self) -> PathBuf {
        self.programs()
            .join(if cfg!(windows) { "nsc.exe" } else { "nsc" })
    }

    pub fn bun(&self) -> PathBuf {
        self.root
            .join("runtime")
            .join(format!("bun-{}", bun::VERSION))
            .join(if cfg!(windows) { "bun.exe" } else { "bun" })
    }

    pub fn temporary_folder(&self) -> Result<TemporaryFolder, NullScriptError> {
        let path = self.root.join(format!("download-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).map_err(|error| NullScriptError::writing(&path, error))?;
        Ok(TemporaryFolder { path })
    }
}

pub fn replace_file(source: &Path, target: &Path) -> Result<(), NullScriptError> {
    let failed = |error| NullScriptError::writing(target, error);
    if let Some(folder) = target.parent() {
        fs::create_dir_all(folder).map_err(failed)?;
    }
    if cfg!(windows) && target.exists() {
        let retired = target.with_extension("old");
        let _ = fs::remove_file(&retired);
        fs::rename(target, &retired).map_err(failed)?;
        if let Err(error) = fs::rename(source, target) {
            let _ = fs::rename(&retired, target);
            return Err(failed(error));
        }
        let _ = fs::remove_file(&retired);
        return Ok(());
    }
    fs::rename(source, target).map_err(failed)
}
