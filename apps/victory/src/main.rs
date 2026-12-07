//! `victory.exe`: what AmericasLauncher's Custom Runners build and start.
//! It starts the `larp.exe` built beside it with the same arguments, after
//! giving it what the installed Community package has and a build tree has
//! not (DLSS, FSR, the Agility SDK's runtime), and this fork's switches.
//!
//! A variable that is already set (the launcher's launch options) is left
//! alone. The package's saves and settings are copied once to larp's own
//! data folder; the package itself is only read.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};

/// This fork's switches.
const SWITCHES: [(&str, &str); 5] = [
    // As the package's launcher sets it; the title's own cap is 30.
    ("LARP_FRAME_RATE", "60"),
    // Title command lists translated on workers; 0 turns it off.
    ("LARP_DEFER_RECORD", "worker"),
    ("LARP_DEFER_WORKERS", "6"),
    ("LARP_KEEP_WORLD_LOAD", "1"),
    ("LARP_PERF_OVERLAY", "mini"),
];

fn main() {
    match start() {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("victory.exe: {e:#}");
            std::process::exit(1);
        }
    }
}

fn start() -> Result<i32> {
    let own = std::env::current_exe().context("finding victory.exe's folder")?;
    let here = own.parent().context("victory.exe has no folder")?;
    let larp = here.join("larp.exe");
    anyhow::ensure!(larp.is_file(), "no {}: build the runner again", larp.display());

    let mut command = Command::new(&larp);
    command.args(with_title_args(std::env::args_os().skip(1).collect()));
    for (name, value) in SWITCHES {
        default(&mut command, name, OsStr::new(value));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        let package = local.join("CNF-Larp-Community");
        for (name, folder) in [("LARP_DLSS_PATH", "dlss"), ("LARP_FSR_PATH", "fsr")] {
            let folder = package.join("bin").join(folder);
            if folder.is_dir() {
                default(&mut command, name, folder.as_os_str());
            } else {
                eprintln!("victory.exe: no {}: install Community CNF-Larp in the launcher for it", folder.display());
            }
        }
        // (Read only from beside larp.exe. Without it larp uses Windows' own.)
        said("D3D12 runtime", copy_once(&package.join("bin").join("D3D12"), &here.join("D3D12")));
        if std::env::var_os("LARP_DATA_DIR").is_none() {
            said("saves and settings", copy_once(&package.join("data"), &local.join("larp").join("data")));
        }
    }
    let status = command.status().with_context(|| format!("starting {}", larp.display()))?;
    Ok(status.code().unwrap_or(1))
}

fn default(command: &mut Command, name: &str, value: &OsStr) {
    if std::env::var_os(name).is_none() {
        command.env(name, value);
    }
}

/// The package's launcher skips the intro with a title argument; the same
/// here for a run, unless the caller gives title arguments of its own.
fn with_title_args(mut args: Vec<OsString>) -> Vec<OsString> {
    if args.first().is_some_and(|a| a == "run") && !args.iter().any(|a| a == "--") {
        args.extend(["--".into(), "-skipToIIS".into()]);
    }
    args
}

fn said(what: &str, copied: std::io::Result<bool>) {
    match copied {
        Ok(true) => eprintln!("victory.exe: {what} copied from the Community package"),
        Ok(false) => {}
        Err(e) => eprintln!("victory.exe: {what} not copied from the Community package: {e}"),
    }
}

/// Copies the folder `from` to `to` unless `to` exists or `from` does not.
/// Whole or not at all: made under another name, then renamed.
fn copy_once(from: &Path, to: &Path) -> std::io::Result<bool> {
    if to.exists() || !from.is_dir() {
        return Ok(false);
    }
    let part = to.with_extension("part");
    if part.exists() {
        std::fs::remove_dir_all(&part)?;
    }
    copy_folder(from, &part)?;
    std::fs::rename(&part, to)?;
    Ok(true)
}

/// (`temp` folders hold nothing to keep.)
fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if !entry.file_type()?.is_dir() {
            std::fs::copy(entry.path(), target)?;
        } else if entry.file_name() != "temp" {
            copy_folder(&entry.path(), &target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn a_run_skips_the_intro_unless_it_has_title_arguments() {
        let run = ["run", "game.exe", "--execute", "--console", "series-x"];
        assert_eq!(with_title_args(args(&run)), args(&[&run[..], &["--", "-skipToIIS"]].concat()));
        assert_eq!(with_title_args(args(&["run", "g", "--", "-x"])), args(&["run", "g", "--", "-x"]));
        assert_eq!(with_title_args(args(&["--version"])), args(&["--version"]));
    }

    #[test]
    fn a_folder_is_copied_once_without_temp_and_never_over_another() {
        let root = std::env::temp_dir().join(format!("larp-victory-test-{}", std::process::id()));
        let (from, to) = (root.join("from"), root.join("to"));
        std::fs::create_dir_all(from.join("id/saves")).unwrap();
        std::fs::create_dir_all(from.join("id/temp")).unwrap();
        std::fs::write(from.join("id/saves/a"), "first").unwrap();
        std::fs::write(from.join("id/temp/b"), "").unwrap();
        assert!(copy_once(&from, &to).unwrap());
        assert!(!to.join("id/temp").exists());
        std::fs::write(from.join("id/saves/a"), "second").unwrap();
        assert!(!copy_once(&from, &to).unwrap());
        assert_eq!(std::fs::read_to_string(to.join("id/saves/a")).unwrap(), "first");
        assert!(!copy_once(&root.join("none"), &root.join("new")).unwrap());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
