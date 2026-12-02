//! R-0024: every crate of the workspace resolves as a git dependency of
//! another repository. Cargo checks a git dependency out alone, so no
//! manifest may name a path outside the repository (AC1), and garust comes
//! by git rev, declared once and recorded in the lock (AC2).

use std::fs;
use std::path::{Component, Path, PathBuf};

const GARUST_GIT: &str = "https://github.com/westerngazoo/garust";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the workspace root exists")
}

/// The root manifest and every member's, read from disk.
fn manifests() -> Vec<(PathBuf, String)> {
    let root = root();
    let mut dirs = vec![root.clone()];
    for entry in fs::read_dir(root.join("crates")).expect("read crates/") {
        let dir = entry.expect("a crates/ entry").path();
        if dir.join("Cargo.toml").is_file() {
            dirs.push(dir);
        }
    }
    dirs.into_iter()
        .map(|dir| {
            let text = fs::read_to_string(dir.join("Cargo.toml")).expect("read a manifest");
            (dir, text)
        })
        .collect()
}

/// Every `path = "..."` value in a manifest's text.
fn path_values(manifest: &str) -> Vec<&str> {
    manifest
        .match_indices("path = \"")
        .map(|(at, key)| {
            let rest = &manifest[at + key.len()..];
            &rest[..rest.find('"').expect("a closed path string")]
        })
        .collect()
}

/// `value` resolved against `dir` by its components alone, as Cargo reads a
/// `path` before it exists: each `..` drops one component.
fn resolve(dir: &Path, value: &str) -> PathBuf {
    let mut out = PathBuf::new();
    for part in dir.join(value).components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

/// The `rev` of the root's `garust` workspace dependency, if it is a git one.
fn garust_rev(root_manifest: &str) -> Option<&str> {
    let line = root_manifest
        .lines()
        .find(|l| l.trim_start().starts_with("garust = {"))?;
    if !line.contains(&format!("git = \"{GARUST_GIT}\"")) {
        return None;
    }
    let rest = &line[line.find("rev = \"")? + "rev = \"".len()..];
    Some(&rest[..rest.find('"')?])
}

#[test]
fn ac1_no_path_dependency_leaves_the_repository() {
    let root = root();
    let mut checked = 0;
    for (dir, text) in manifests() {
        for value in path_values(&text) {
            assert!(
                resolve(&dir, value).starts_with(&root),
                "{}: `{value}` leaves the repository",
                dir.display()
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "the members' path dependencies were read");
}

#[test]
fn ac1_the_walk_catches_a_sibling_path() {
    let sibling = "garust = { path = \"../../../garust\" }\n";
    assert_eq!(path_values(sibling), ["../../../garust"]);
    let member = root().join("crates/motoreel");
    assert!(!resolve(&member, "../../../garust").starts_with(root()));
    assert!(resolve(&member, "../motoreel-typeset").starts_with(root()));
}

#[test]
fn ac2_garust_is_one_git_rev_recorded_in_the_lock() {
    let all = manifests();
    let (_, root_manifest) = &all[0];
    let rev = garust_rev(root_manifest).expect("garust by git in [workspace.dependencies]");
    assert_eq!(rev.len(), 40, "a full commit id, not a short one");
    assert!(rev
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
    for (dir, text) in &all[1..] {
        for line in text.lines().filter(|l| l.starts_with("garust =")) {
            assert!(
                line.contains("workspace = true"),
                "{}: garust is inherited, not declared again",
                dir.display()
            );
        }
    }
    let lock = fs::read_to_string(root().join("Cargo.lock")).expect("read Cargo.lock");
    assert!(
        lock.contains(&format!("source = \"git+{GARUST_GIT}?rev={rev}#{rev}\"")),
        "Cargo.lock records garust at the pinned rev"
    );
}

#[test]
fn ac2_a_branch_or_a_path_is_not_a_pin() {
    let by_path = "garust = { path = \"../garust\" }";
    let by_branch =
        "garust = { git = \"https://github.com/westerngazoo/garust\", branch = \"main\" }";
    assert_eq!(garust_rev(by_path), None);
    assert_eq!(garust_rev(by_branch), None);
}
