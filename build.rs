//! Records which code the program was built from, so that results can name it even if the
//! repository has moved on since the build.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    for path in ["build.rs", "src", "Cargo.toml", "Cargo.lock", ".git/logs/HEAD", ".git/index"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let commit = git(&["rev-parse", "HEAD"]).unwrap_or_default();
    // Experiments and cities are stored in the results, so only the code counts here.
    let changed = git(&["status", "--porcelain", "--", "build.rs", "src", "Cargo.toml", "Cargo.lock"]);
    println!("cargo:rustc-env=BUILT_FROM={commit}");
    println!("cargo:rustc-env=BUILT_CHANGED={}", changed.map_or(true, |s| !s.is_empty()));
}
