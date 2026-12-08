use legacy_application_support::*;
use std::path::Path;
use std::process::Command;

fn sh(cmd: &str) -> String {
    Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

fn main() {
    let native = sh("dpkg --print-architecture").trim().to_string();
    let foreign = parse_arch_list(&sh("dpkg --print-foreign-architectures"));
    let inv = inventory(&native, &foreign, Path::new("/"));
    println!("native={native} foreign={foreign:?}");
    for a in &inv {
        println!(
            "  {} multiarch={} libs={} loader={:?}",
            a.name,
            a.multiarch,
            a.lib_dirs.len(),
            a.loader
        );
    }
    println!("i386 runnable: {}", can_run_i386(Path::new("/")));
    for d in ["/lib32", "/libx32", "/usr/lib32"] {
        println!(
            "  {d}: {}",
            if Path::new(d).exists() {
                "present"
            } else {
                "absent"
            }
        );
    }
}
