//! Reads RFD states from a base git revision, for the transition check.

use crate::{parse_rfd, State};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs `git -C root <args>`; returns stdout on success, stderr text on failure.
fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// States of the RFDs at `base`, keyed by RFD number. A base with no `rfd/`
/// directory gives an empty map; old files that fail to parse are skipped.
/// Fails if `base` is not a commit in the repository at `root`.
pub fn read_base_states(root: &Path, base: &str) -> Result<BTreeMap<u32, State>, String> {
    if base.starts_with('-') {
        return Err(format!("cannot resolve base revision {base:?}"));
    }
    let commit = format!("{base}^{{commit}}");
    git(root, &["rev-parse", "--verify", "--quiet", &commit])
        .map_err(|e| format!("cannot resolve base revision {base:?}: {e}"))?;

    let listing = git(root, &["ls-tree", "--name-only", "-z", base, "rfd/"])
        .map_err(|e| format!("cannot list rfd/ at {base:?}: {e}"))?;
    let mut states = BTreeMap::new();
    for entry in listing.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let dir = String::from_utf8_lossy(entry).into_owned();
        let readme = format!("{dir}/README.md");
        let Ok(bytes) = git(root, &["show", &format!("{base}:{readme}")]) else {
            continue;
        };
        let Ok(text) = String::from_utf8(bytes) else {
            continue;
        };
        if let Ok((meta, _)) = parse_rfd(&PathBuf::from(&readme), &text) {
            states.insert(meta.number, meta.state);
        }
    }
    Ok(states)
}
