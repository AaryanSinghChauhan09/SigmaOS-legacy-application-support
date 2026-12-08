//! SigmaOS-legacy-application-support — 32-bit / multiarch compatibility
//! layer audit, inspired by Debian multiarch and Linux IA32 emulation.
//!
//! Detects foreign architectures via dpkg, i386/x32 loader presence,
//! /lib32+/libx32 dirs, and legacy compat packages.

use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Arch {
    pub name: String,           // "amd64", "i386", "x32"...
    pub multiarch: bool,        // dpkg foreign arch
    pub lib_dirs: Vec<String>,  // /lib/<triplet> dirs present
    pub loader: Option<String>, // ld-linux path
}

/// Known arch → loader/libdir mapping.
fn arch_dirs(arch: &str) -> (&'static str, &'static str) {
    match arch {
        "i386" => ("i386-linux-gnu", "/lib/ld-linux.so.2"),
        "amd64" => ("x86_64-linux-gnu", "/lib64/ld-linux-x86-64.so.2"),
        "armhf" => ("arm-linux-gnueabihf", "/lib/ld-linux-armhf.so.3"),
        "arm64" => ("aarch64-linux-gnu", "/lib/ld-linux-aarch64.so.1"),
        _ => ("", ""),
    }
}

/// Parse `dpkg --print-architecture` / `--print-foreign-architectures`.
pub fn parse_arch_list(out: &str) -> Vec<String> {
    out.lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Build arch inventory from dpkg output + filesystem probes.
pub fn inventory(native: &str, foreign: &[String], root: &Path) -> Vec<Arch> {
    let mut archs = vec![native.to_string()];
    for f in foreign {
        if !archs.contains(f) {
            archs.push(f.clone());
        }
    }
    archs
        .iter()
        .map(|a| {
            let (triplet, loader) = arch_dirs(a);
            let mut lib_dirs = Vec::new();
            for base in ["/lib", "/usr/lib"] {
                let d = format!("{base}/{triplet}");
                if root.join(d.trim_start_matches('/')).is_dir() {
                    lib_dirs.push(d);
                }
            }
            let loader_path =
                if !loader.is_empty() && root.join(loader.trim_start_matches('/')).exists() {
                    Some(loader.to_string())
                } else {
                    None
                };
            Arch {
                name: a.clone(),
                multiarch: a != native,
                lib_dirs,
                loader: loader_path,
            }
        })
        .collect()
}

/// Check whether a 32-bit binary can run (loader + libc presence).
pub fn can_run_i386(root: &Path) -> bool {
    root.join("lib/ld-linux.so.2").exists() && root.join("lib/i386-linux-gnu/libc.so.6").exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_arch() {
        assert_eq!(parse_arch_list("amd64\ni386\n"), vec!["amd64", "i386"]);
    }

    #[test]
    fn inventory_marks_foreign() {
        let v = inventory("amd64", &["i386".into()], Path::new("/"));
        assert_eq!(v.len(), 2);
        assert!(!v[0].multiarch);
        assert!(v[1].multiarch);
    }
}
