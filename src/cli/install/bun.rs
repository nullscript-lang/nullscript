use super::download::{fetch, verify, Digest};
use super::home::{replace_file, Home};
use crate::errors::NullScriptError;
use std::fs;
use std::path::Path;
use std::process::Command;

pub const VERSION: &str = "1.5.0";

const CHECKSUMS: &[(&str, &str)] = &[
    (
        "darwin-aarch64",
        "e13c4061909f55871b8d62d20894079d21f2e8c3be5dc55eca7b60b8a6225197ee62c40055bdccd2eacb6f87ba1a4528b0beabde17db654c2f8ca4e21b7b8d35",
    ),
    (
        "darwin-x64",
        "f3d19f944bf96f23d5e89eb3f99c6ed25e873b1a0da7af5b6358037b3369f42c636f53b2f991dff3ef57ace7c474fc60008b4a1ac401cda2531ad1dd15810946",
    ),
    (
        "darwin-x64-baseline",
        "22b8de16cf089ff428a2bca233bab1440f2e6af962b15621273954c80a6b423ff28629664efef8a063c6554ab27f75e2c537eba61fb4cd073702dfcaa47ba081",
    ),
    (
        "linux-x64",
        "0f8d9d2902aa10918627b102487905f0157633f9d33fa6493ebd69d698772c7a3bf51e163e270b4437b077d3bbc8b467131131366af4df761e6d613c20d1c03e",
    ),
    (
        "linux-x64-baseline",
        "22a29a3bcb18c942c7267a9f902edf77c531b540fdd96d3c5236d05c39a875ef1bd6fbb728e2f414aa37362b428bbe0db9ad7e44448c741048c9cd5f3c04c2bc",
    ),
    (
        "linux-x64-musl",
        "18ca008ecc80aa0984ffca0ebf2cecf37e939df09b7739b7947d72758f16dd27edb42c3c5b27e0acdfcd4867a9f6e9961fdc0d62c8f11cdbff2015e90e04daac",
    ),
    (
        "linux-x64-musl-baseline",
        "beee08033d689951a2eb87bf63566fec4f9fc5e973349b24fdebcf6c8ee93008e9c57659f233232d05d44c87e2e6d3f0accf57cebf1699c194a670b78511be53",
    ),
    (
        "linux-aarch64",
        "db0b82978bb30d1c8471c7bdd5870eff39f380224f1cd438b56a7cb40db886b7855b48d594ec28721359e2290f43bacb16e875dd9a675a3efaea6dc972b55885",
    ),
    (
        "linux-aarch64-musl",
        "b87305c3b2186b849d3b31b1d953aca47ce17e7a248630f38a34c121798b0cb32586bbb3b4835af1f3eb8252d770ef8d5bbd84733175bbf521ea614ab3eb62cd",
    ),
    (
        "windows-x64",
        "f62097b5c3688747e96e3b6d07a79ed66da7009d913504966cbe205bd0d85b93507e7eb54f0c7fcb71371ede6f9720f978ddc329de4368d263921cbf219dfe16",
    ),
    (
        "windows-x64-baseline",
        "dbfa1a5e2f68b08d371deb50781de7d96c9715a5395b7b0f09e333c966736fe9a26eb6aaebd110036365fde59a700e07d1d2c3d1571391a54fd19c264a9dff98",
    ),
    (
        "windows-aarch64",
        "820a43ab311e947310de81105c4fa845c3a8cecb4a65d0def5425564cb2f0b365221541748701fbf7eb13997c893db63db2da79b4c016a225f090c602271107a",
    ),
];

fn package_name() -> Result<String, NullScriptError> {
    let system = match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    };
    let processor = match std::env::consts::ARCH {
        "x86_64" => "x64",
        other => other,
    };
    let library = if uses_musl() { "-musl" } else { "" };
    let variant = if lacks_modern_instructions() {
        "-baseline"
    } else {
        ""
    };
    let name = format!("{system}-{processor}{library}{variant}");
    if checksum(&name).is_some() {
        Ok(name)
    } else {
        Err(NullScriptError::message(format!(
            "There is no ready-made runtime for {name}. Install Node.js from https://nodejs.org instead."
        )))
    }
}

fn checksum(name: &str) -> Option<&'static str> {
    CHECKSUMS
        .iter()
        .find(|(package, _)| *package == name)
        .map(|(_, checksum)| *checksum)
}

fn uses_musl() -> bool {
    let loader = format!("/lib/ld-musl-{}.so.1", std::env::consts::ARCH);
    cfg!(target_os = "linux") && Path::new(&loader).exists() && !has_glibc()
}

fn has_glibc() -> bool {
    ["/lib64/ld-linux-x86-64.so.2", "/lib/ld-linux-aarch64.so.1"]
        .iter()
        .any(|loader| Path::new(loader).exists())
}

#[cfg(target_arch = "x86_64")]
fn lacks_modern_instructions() -> bool {
    !std::is_x86_feature_detected!("avx2")
}

#[cfg(not(target_arch = "x86_64"))]
fn lacks_modern_instructions() -> bool {
    false
}

pub fn install(home: &Home) -> Result<(), NullScriptError> {
    let target = home.bun();
    if target.is_file() {
        return Ok(());
    }
    let name = package_name()?;
    let expected = checksum(&name).unwrap_or_default();
    let workspace = home.temporary_folder()?;
    let archive = workspace.path.join("bun.tgz");
    fetch(
        &format!("https://registry.npmjs.org/@oven/bun-{name}/-/bun-{name}-{VERSION}.tgz"),
        &archive,
        true,
    )?;
    verify(&archive, Digest::Sha512, expected)?;
    unpack(&archive, &workspace.path)?;
    let program = if cfg!(windows) { "bun.exe" } else { "bun" };
    let unpacked = workspace.path.join("package/bin").join(program);
    make_executable(&unpacked)?;
    if version_of(&unpacked).as_deref() != Some(VERSION) {
        return Err(NullScriptError::message(
            "The downloaded runtime does not start on this computer. Install Node.js from https://nodejs.org instead.",
        ));
    }
    replace_file(&unpacked, &target)?;
    remove_other_versions(home);
    Ok(())
}

fn unpack(archive: &Path, folder: &Path) -> Result<(), NullScriptError> {
    let status = Command::new(super::download::system_tool("tar"))
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(folder)
        .status()
        .map_err(|error| NullScriptError::message(format!("Cannot start 'tar': {error}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(NullScriptError::message(
            "The runtime could not be unpacked. Check that there is enough free disk space.",
        ))
    }
}

#[cfg(unix)]
pub fn make_executable(file: &Path) -> Result<(), NullScriptError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(file, fs::Permissions::from_mode(0o755))
        .map_err(|error| NullScriptError::writing(file, error))
}

#[cfg(not(unix))]
pub fn make_executable(_: &Path) -> Result<(), NullScriptError> {
    Ok(())
}

pub fn version_of(program: &Path) -> Option<String> {
    let output = Command::new(program).arg("--version").output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn remove_other_versions(home: &Home) {
    let current = home.bun();
    let Some(folder) = current.parent().and_then(Path::parent) else {
        return;
    };
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        if !current.starts_with(entry.path()) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_checksum_for_this_computer() {
        let name = package_name().unwrap();
        assert_eq!(checksum(&name).unwrap().len(), 128);
    }
}
