use super::home::Home;
use crate::errors::NullScriptError;
use std::env;

pub fn contains(home: &Home) -> bool {
    let programs = home.programs();
    env::var_os("PATH").is_some_and(|path| env::split_paths(&path).any(|entry| entry == programs))
}

#[cfg(unix)]
mod platform {
    use super::*;
    use crate::cli::install::home::user_folder;
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};

    const MARKER: &str = "# NullScript";

    fn quoted(path: &Path) -> String {
        format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
    }

    fn profile_files(user: &Path) -> Vec<PathBuf> {
        let zsh = env::var_os("ZDOTDIR").map_or_else(|| user.to_path_buf(), PathBuf::from);
        let uses_zsh = env::var("SHELL").is_ok_and(|shell| shell.ends_with("zsh"));
        let mut files = vec![user.join(".profile")];
        files.extend(
            [user.join(".bash_profile"), user.join(".bashrc")]
                .into_iter()
                .filter(|file| file.exists()),
        );
        let zshenv = zsh.join(".zshenv");
        if uses_zsh || zshenv.exists() {
            files.push(zshenv);
        }
        files
    }

    fn fish_file(user: &Path) -> PathBuf {
        env::var_os("XDG_CONFIG_HOME")
            .map_or_else(|| user.join(".config"), PathBuf::from)
            .join("fish/conf.d/nullscript.fish")
    }

    fn read(file: &Path) -> io::Result<String> {
        match fs::read_to_string(file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
            other => other,
        }
    }

    fn without_our_lines(text: &str) -> String {
        let mut kept = String::with_capacity(text.len());
        let mut lines = text.split_inclusive('\n');
        while let Some(line) = lines.next() {
            if line.trim_end() == MARKER {
                lines.next();
            } else {
                kept.push_str(line);
            }
        }
        kept
    }

    pub fn add(home: &Home) -> Result<(), NullScriptError> {
        let Some(user) = user_folder() else {
            return Ok(());
        };
        let script = home.root.join("env");
        let programs = quoted(&home.programs());
        let content = format!(
            "nullscript_programs={programs}\ncase \":${{PATH}}:\" in\n  *:\"$nullscript_programs\":*) ;;\n  *) export PATH=\"$nullscript_programs:$PATH\" ;;\nesac\nunset nullscript_programs\n"
        );
        fs::write(&script, content).map_err(|error| NullScriptError::writing(&script, error))?;
        let line = format!("{MARKER}\n. {}\n", quoted(&script));
        for file in profile_files(&user) {
            let current = read(&file).map_err(|error| NullScriptError::writing(&file, error))?;
            if current.contains(&line) {
                continue;
            }
            let mut updated = without_our_lines(&current);
            if !updated.is_empty() && !updated.ends_with('\n') {
                updated.push('\n');
            }
            updated.push_str(&line);
            fs::write(&file, updated).map_err(|error| NullScriptError::writing(&file, error))?;
        }
        let fish = fish_file(&user);
        if fish
            .parent()
            .and_then(Path::parent)
            .is_some_and(Path::is_dir)
        {
            let folder = fish.parent().unwrap_or(Path::new(""));
            fs::create_dir_all(folder)
                .and_then(|()| fs::write(&fish, format!("fish_add_path --global {programs}\n")))
                .map_err(|error| NullScriptError::writing(&fish, error))?;
        }
        Ok(())
    }

    pub fn remove(_: &Home) -> Result<(), NullScriptError> {
        let Some(user) = user_folder() else {
            return Ok(());
        };
        for file in profile_files(&user) {
            let current = read(&file)?;
            let updated = without_our_lines(&current);
            if updated != current {
                fs::write(&file, updated)
                    .map_err(|error| NullScriptError::writing(&file, error))?;
            }
        }
        let _ = fs::remove_file(fish_file(&user));
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn removes_only_its_own_lines() {
            let before = "export A=1\n# NullScript\n. '/home/a/.nullscript/env'\n# mine\n";
            assert_eq!(without_our_lines(before), "export A=1\n# mine\n");
            assert_eq!(without_our_lines("no newline"), "no newline");
        }

        #[test]
        fn quotes_special_folders() {
            assert_eq!(quoted(Path::new("/a b/$x's")), "'/a b/$x'\\''s'");
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use crate::cli::install::download::system_tool;
    use std::process::{Command, Stdio};

    const ADD: &str = "$key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment'); $path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames'); $kept = @($path -split ';' | Where-Object { $_ -and $_ -ne $env:NULLSCRIPT_PROGRAMS }); $key.SetValue('Path', (@($env:NULLSCRIPT_PROGRAMS) + $kept) -join ';', 'ExpandString'); [Environment]::SetEnvironmentVariable('NULLSCRIPT_REFRESH', $null, 'User')";
    const REMOVE: &str = "$key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment'); $path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames'); $kept = @($path -split ';' | Where-Object { $_ -and $_ -ne $env:NULLSCRIPT_PROGRAMS }); $key.SetValue('Path', $kept -join ';', 'ExpandString'); [Environment]::SetEnvironmentVariable('NULLSCRIPT_REFRESH', $null, 'User')";

    fn powershell(script: &str, home: &Home) -> Result<(), NullScriptError> {
        let program = system_tool("WindowsPowerShell\\v1.0\\powershell");
        let status = Command::new(program)
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("NULLSCRIPT_PROGRAMS", home.programs())
            .stdout(Stdio::null())
            .status();
        match status {
            Ok(status) if status.success() => Ok(()),
            _ => Err(NullScriptError::message(format!(
                "Could not change your PATH. Add this folder yourself: {}",
                home.programs().display()
            ))),
        }
    }

    pub fn add(home: &Home) -> Result<(), NullScriptError> {
        powershell(ADD, home)
    }

    pub fn remove(home: &Home) -> Result<(), NullScriptError> {
        powershell(REMOVE, home)
    }
}

pub use platform::{add, remove};
