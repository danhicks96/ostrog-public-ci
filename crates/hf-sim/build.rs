//! Records the git commit for the debug log header (#565). Outside a checkout it is `unknown`.
use std::{
    path::{Path, PathBuf},
    process::Command,
};

fn git(args: &[&str]) -> Option<String> {
    let o = Command::new("git").args(args).output().ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

fn git_path(name: &str) -> Option<PathBuf> {
    git(&["rev-parse", "--git-path", name]).map(PathBuf::from)
}

fn watch(path: &Path) {
    println!("cargo:rerun-if-changed={}", path.display());
}

fn main() {
    let commit = git(&["rev-parse", "--short=10", "HEAD"]).unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=HF_GIT_COMMIT={commit}");
    println!("cargo:rerun-if-changed=build.rs");
    if let Some(path) = git_path("HEAD") {
        watch(&path);
    }
    let Some(reference) = git(&["symbolic-ref", "-q", "HEAD"]) else {
        return; // A detached checkout's revision is stored in HEAD itself.
    };
    if let Some(path) = git_path(&reference).filter(|path| path.is_file()) {
        // The current branch's loose ref changes when it advances or is packed.
        // Unrelated refs in the common worktree directory cannot change this pin.
        watch(&path);
        return;
    }
    // A branch without a loose ref may be packed, unborn, or use reftable. Watch
    // existing storage and ref creation until this checkout gets a loose ref.
    for name in ["packed-refs", "refs", "reftable"] {
        if let Some(path) = git_path(name).filter(|path| path.exists()) {
            watch(&path);
        }
    }
}
