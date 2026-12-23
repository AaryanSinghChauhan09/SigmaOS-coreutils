// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! sigmaos-coreutils — SigmaOS core utilities suite dispatcher.
//!
//! BusyBox-style multicall binary: `sigmaos-coreutils <applet> [args]`
//! resolves and execs the `sigmaos-<applet>` component binary found on
//! PATH. Individual applets live in their own SigmaOS-* component
//! repos (sigmaos-echo, sigmaos-cat, sigmaos-seq, ...).

use std::env;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

const VERSION: &str = "sigmaos-coreutils 0.2.0";

const USAGE: &str = "\
sigmaos-coreutils — SigmaOS core utilities suite (multicall dispatcher)

USAGE:
    sigmaos-coreutils <applet> [args...]   Run the sigmaos-<applet> tool
    sigmaos-coreutils --list               List applets available on PATH
    sigmaos-coreutils --help | --version

Applets are the individual SigmaOS-* coreutils components
(sigmaos-echo, sigmaos-cat, sigmaos-seq, sigmaos-printf, ...),
resolved as `sigmaos-<applet>` executables on PATH.
";

/// Executable named `name` inside a PATH directory, if present.
fn find_in_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    let candidate = dir.join(name);
    let meta = fs::metadata(&candidate).ok()?;
    if meta.is_file() && meta.permissions().mode() & 0o111 != 0 {
        Some(candidate)
    } else {
        None
    }
}

/// Resolve `applet` to the `sigmaos-<applet>` binary on PATH.
fn resolve_applet(applet: &str, path_var: &OsString) -> Option<PathBuf> {
    let exe = format!("sigmaos-{applet}");
    for dir in env::split_paths(path_var) {
        if let Some(found) = find_in_dir(&dir, &exe) {
            return Some(found);
        }
    }
    // Also allow calling the applet by its bare name if a sigmaos-
    // prefixed binary is not present but the applet itself is.
    for dir in env::split_paths(path_var) {
        if let Some(found) = find_in_dir(&dir, applet) {
            return Some(found);
        }
    }
    None
}

/// All `sigmaos-*` executables visible on PATH (sorted, deduped).
fn list_applets(path_var: &OsString) -> Vec<String> {
    let mut names = Vec::new();
    for dir in env::split_paths(path_var) {
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.flatten() {
                let fname = e.file_name();
                let s = fname.to_string_lossy();
                if let Some(rest) = s.strip_prefix("sigmaos-") {
                    if !rest.is_empty() && find_in_dir(&dir, &s).is_some() {
                        names.push(rest.to_string());
                    }
                }
            }
        }
    }
    names.sort();
    names.dedup();
    names
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(first) = args.next() else {
        print!("{USAGE}");
        return Ok(());
    };
    match first.as_str() {
        "--help" | "-h" | "help" => {
            print!("{USAGE}");
            Ok(())
        }
        "--version" | "-V" => {
            println!("{VERSION}");
            Ok(())
        }
        "--list" => {
            let path_var = env::var_os("PATH").unwrap_or_default();
            let applets = list_applets(&path_var);
            if applets.is_empty() {
                eprintln!("sigmaos-coreutils: no sigmaos-* applets found on PATH");
            } else {
                for a in applets {
                    println!("{a}");
                }
            }
            Ok(())
        }
        applet => {
            let argv: Vec<String> = std::iter::once(applet.to_string()).chain(args).collect();
            let path_var = env::var_os("PATH").unwrap_or_default();
            let Some(exe) = resolve_applet(applet, &path_var) else {
                return Err(format!(
                    "applet '{applet}' not found (no sigmaos-{applet} on PATH)"
                ));
            };
            // argv[0] for the child is the applet name so tools that
            // inspect their invocation name behave correctly.
            let status = Command::new(&exe)
                .args(&argv[1..])
                .arg0(format!("sigmaos-{applet}"))
                .status()
                .map_err(|e| format!("failed to run {}: {e}", exe.display()))?;
            exit(status.code().unwrap_or(1));
        }
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("sigmaos-coreutils: {e}");
        exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_exe(dir: &Path, name: &str) {
        let p = dir.join(name);
        fs::write(&p, "#!/bin/sh\nexit 0\n").unwrap();
        let mut perm = fs::metadata(&p).unwrap().permissions();
        perm.set_mode(0o755);
        fs::set_permissions(&p, perm).unwrap();
    }

    #[test]
    fn find_in_dir_requires_executable() {
        let dir = env::temp_dir().join(format!("sosc-exe-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fake_exe(&dir, "sigmaos-echo");
        fs::write(dir.join("sigmaos-cat"), "not exec").unwrap();
        assert!(find_in_dir(&dir, "sigmaos-echo").is_some());
        assert!(find_in_dir(&dir, "sigmaos-cat").is_none());
        assert!(find_in_dir(&dir, "sigmaos-missing").is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_applet_prefers_sigmaos_prefix() {
        let dir = env::temp_dir().join(format!("sosc-res-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fake_exe(&dir, "sigmaos-seq");
        let path = OsString::from(dir.to_string_lossy().to_string());
        assert_eq!(
            resolve_applet("seq", &path).unwrap().file_name().unwrap(),
            "sigmaos-seq"
        );
        assert!(resolve_applet("nonexistent", &path).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn list_applets_scans_path() {
        let dir = env::temp_dir().join(format!("sosc-list-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fake_exe(&dir, "sigmaos-echo");
        fake_exe(&dir, "sigmaos-cat");
        fake_exe(&dir, "sigmaos-echo"); // dup across dirs handled by dedup
        let path = OsString::from(format!("{}:{}", dir.display(), dir.display()));
        let applets = list_applets(&path);
        assert_eq!(applets, vec!["cat".to_string(), "echo".to_string()]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn usage_lists_commands() {
        for cmd in ["--list", "--help", "--version"] {
            assert!(USAGE.contains(cmd));
        }
    }
}
