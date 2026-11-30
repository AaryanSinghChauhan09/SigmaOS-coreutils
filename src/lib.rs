//! SigmaOS Coreutils
//!
//! Shared library backing the core userland utilities: path
//! manipulation, text processing, and file helpers used by the
//! sigmaos-* command family.

#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Human-readable byte sizes (IEC units).
pub fn human_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit + 1 < UNITS.len() {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} B", bytes)
    } else {
        format!("{:.1} {}", size, UNITS[unit])
    }
}

/// Split a path into (parent, file_name) components as owned strings.
pub fn split_path(path: &str) -> (String, String) {
    let p = Path::new(path);
    let parent = p
        .parent()
        .map(|d| d.display().to_string())
        .unwrap_or_else(|| "/".into());
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    (parent, name)
}

/// Join path components, normalizing away `.` and resolving `..`
/// lexically (no filesystem access).
pub fn join_normalized(base: &str, rel: &str) -> PathBuf {
    let mut out = PathBuf::from(base);
    for comp in Path::new(rel).components() {
        match comp {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::Normal(c) => out.push(c),
            _ => out.push(comp.as_os_str()),
        }
    }
    out
}

/// Read a file fully as a string, trimming trailing whitespace
/// optionally.
pub fn read_text(path: &Path, trim: bool) -> io::Result<String> {
    let s = fs::read_to_string(path)?;
    Ok(if trim { s.trim().to_string() } else { s })
}

/// Count lines in a file efficiently (no full read into memory
/// beyond buffering).
pub fn count_lines(path: &Path) -> io::Result<u64> {
    use std::io::BufRead;
    let f = fs::File::open(path)?;
    let mut n = 0u64;
    for line in io::BufReader::new(f).lines() {
        line?;
        n += 1;
    }
    Ok(n)
}

/// Byte size of a file or directory (recursive for dirs).
pub fn path_size(path: &Path) -> io::Result<u64> {
    if path.is_file() {
        return Ok(fs::metadata(path)?.len());
    }
    let mut total = 0u64;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        total += path_size(&entry.path())?;
    }
    Ok(total)
}

/// Expand a leading `~` to the user's home directory.
pub fn expand_tilde(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(path)
}

/// Check whether `name` is a safe filename (no separators, no `..`).
pub fn valid_filename(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains('\0')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(2048), "2.0 KiB");
        assert_eq!(human_size(5 * 1024 * 1024), "5.0 MiB");
    }

    #[test]
    fn split_paths() {
        assert_eq!(split_path("/usr/bin/ls"), ("/usr/bin".into(), "ls".into()));
        assert_eq!(split_path("/"), ("/".into(), "".into()));
    }

    #[test]
    fn join_normalizes() {
        assert_eq!(join_normalized("/a/b", "../c/./d"), PathBuf::from("/a/c/d"));
    }

    #[test]
    fn read_and_count_lines() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("f.txt");
        fs::write(&f, "one\ntwo\nthree\n").unwrap();
        assert_eq!(read_text(&f, true).unwrap(), "one\ntwo\nthree");
        assert_eq!(count_lines(&f).unwrap(), 3);
    }

    #[test]
    fn path_size_counts() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a"), "12345").unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("sub/b"), "123").unwrap();
        assert_eq!(path_size(dir.path()).unwrap(), 8);
    }

    #[test]
    fn tilde_expansion() {
        std::env::set_var("HOME", "/home/test");
        assert_eq!(expand_tilde("~/x"), PathBuf::from("/home/test/x"));
        assert_eq!(expand_tilde("/abs"), PathBuf::from("/abs"));
    }

    #[test]
    fn filename_validation() {
        assert!(valid_filename("ok.txt"));
        assert!(!valid_filename("../evil"));
        assert!(!valid_filename("a/b"));
        assert!(!valid_filename(""));
    }
}
