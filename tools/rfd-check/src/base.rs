//! Reads RFD states from a base git revision, for the transition check.

use crate::{parse_rfd, Problem, State};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs `git -C root <args>`; returns stdout on success. On failure the error
/// names `purpose` and carries git's own message when it has one.
fn git(root: &Path, purpose: &str, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("{purpose}: cannot run git: {e}"))?;
    if out.status.success() {
        return Ok(out.stdout);
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stderr = stderr.trim();
    if stderr.is_empty() {
        Err(format!("{purpose}: git {} failed", args[0]))
    } else {
        Err(format!("{purpose}: {stderr}"))
    }
}

/// One entry of `git ls-tree -z` output: `(object type, path)`. Paths are
/// relative to the directory git was run in (`root`).
fn tree_entries(listing: &[u8]) -> Vec<(String, String)> {
    listing
        .split(|b| *b == 0)
        .filter_map(|entry| {
            let entry = String::from_utf8_lossy(entry);
            let (info, path) = entry.split_once('\t')?;
            let kind = info.split(' ').nth(1)?;
            Some((kind.to_string(), path.to_string()))
        })
        .collect()
}

/// States of the RFDs at `base`, keyed by RFD number, plus warnings for old
/// `README.md` files that could not be read or parsed (their state is not
/// known, but they must not block later changes). A base with no `rfd/`
/// directory, or a directory under `rfd/` with no `README.md`, is skipped
/// silently. Works for any `root` inside a repository: all object paths are
/// relative to `root`. Fails if `base` is not a commit, or if git fails after
/// that.
pub fn read_base_states(
    root: &Path,
    base: &str,
) -> Result<(BTreeMap<u32, State>, Vec<Problem>), String> {
    if base.starts_with('-') {
        return Err(format!("cannot resolve base revision {base:?}"));
    }
    git(
        root,
        &format!("cannot resolve base revision {base:?}"),
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{base}^{{commit}}"),
        ],
    )?;

    let mut states = BTreeMap::new();
    let mut warnings = Vec::new();

    let listing = git(
        root,
        &format!("cannot list rfd/ at {base:?}"),
        &["ls-tree", "-z", base, "rfd/"],
    )?;
    for (kind, dir) in tree_entries(&listing) {
        if kind != "tree" {
            continue;
        }
        let readme = format!("{dir}/README.md");
        let children = git(
            root,
            &format!("cannot list {dir} at {base:?}"),
            &["ls-tree", "-z", base, &format!("{dir}/")],
        )?;
        if !tree_entries(&children)
            .iter()
            .any(|(kind, path)| kind == "blob" && *path == readme)
        {
            continue;
        }
        let bytes = git(
            root,
            &format!("cannot read {readme} at {base:?}"),
            &["show", &format!("{base}:./{readme}")],
        )?;
        let parsed = String::from_utf8(bytes)
            .map_err(|e| format!("not valid UTF-8: {e}"))
            .and_then(|text| parse_rfd(Path::new(&readme), &text).map_err(|p| p.message));
        match parsed {
            Ok((meta, _)) => {
                states.insert(meta.number, meta.state);
            }
            Err(reason) => warnings.push(Problem {
                path: PathBuf::from(&readme),
                message: format!("cannot read this RFD's state at {base}: {reason}"),
            }),
        }
    }
    Ok((states, warnings))
}
