//! Reads RFDs and the approvals file from a base git revision, for the
//! checks that compare base and head.

use crate::{parse_approvals, parse_rfd, ApprovalLine, Meta, Problem, State};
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

/// An RFD as it stands at the base: its front matter and its whole `README.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseRfd {
    pub meta: Meta,
    pub text: String,
}

/// What the checks need from the base revision.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Base {
    /// The RFDs at the base, keyed by number, so that a renamed directory is
    /// still the same RFD (RFD 0017 T2.1).
    pub rfds: BTreeMap<u32, BaseRfd>,
    /// The lines of `registry/approvals.toml` at the base: empty if the file
    /// is absent, `None` if it could not be read, in which case no line in
    /// the head counts as added.
    pub approvals: Option<Vec<ApprovalLine>>,
}

impl Base {
    /// The state of each RFD at the base, for the transition check.
    pub fn states(&self) -> BTreeMap<u32, State> {
        self.rfds.iter().map(|(&n, r)| (n, r.meta.state)).collect()
    }
}

/// Reads the RFDs and approvals file at `base`, plus warnings for old files
/// that could not be read or parsed (an unreadable RFD is left out, so it
/// cannot block later changes). A base with no `rfd/` directory, or a
/// directory under `rfd/` with no `README.md`, is skipped silently. Works for
/// any `root` inside a repository: all object paths are relative to `root`.
/// Fails if `base` is not a commit, or if git fails after that.
pub fn read_base(root: &Path, base: &str) -> Result<(Base, Vec<Problem>), String> {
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

    let mut rfds = BTreeMap::new();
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
        let Some(bytes) = read_blob(root, base, &format!("{dir}/"), &readme)? else {
            continue;
        };
        let parsed = String::from_utf8(bytes)
            .map_err(|e| format!("not valid UTF-8: {e}"))
            .and_then(|text| {
                parse_rfd(Path::new(&readme), &text)
                    .map(|(meta, _)| (meta, text))
                    .map_err(|p| p.message)
            });
        match parsed {
            Ok((meta, text)) => {
                rfds.insert(meta.number, BaseRfd { meta, text });
            }
            Err(reason) => warnings.push(Problem {
                path: PathBuf::from(&readme),
                message: format!("cannot read this RFD's state at {base}: {reason}"),
            }),
        }
    }

    let path = "registry/approvals.toml";
    let approvals = match read_blob(root, base, "registry/", path)? {
        None => Some(Vec::new()),
        Some(bytes) => {
            let parsed = String::from_utf8(bytes)
                .map_err(|e| format!("not valid UTF-8: {e}"))
                .and_then(|text| parse_approvals(Path::new(path), &text).map_err(|p| p.message));
            match parsed {
                Ok(lines) => Some(lines),
                Err(reason) => {
                    warnings.push(Problem {
                        path: PathBuf::from(path),
                        message: format!(
                            "cannot read the approvals file at {base}, so no line counts as added: {reason}"
                        ),
                    });
                    None
                }
            }
        }
    };
    Ok((Base { rfds, approvals }, warnings))
}

/// The blob `file` at `base`, if `dir` (with a trailing `/`) lists it.
fn read_blob(root: &Path, base: &str, dir: &str, file: &str) -> Result<Option<Vec<u8>>, String> {
    let children = git(
        root,
        &format!("cannot list {dir} at {base:?}"),
        &["ls-tree", "-z", base, dir],
    )?;
    if !tree_entries(&children)
        .iter()
        .any(|(kind, path)| kind == "blob" && path == file)
    {
        return Ok(None);
    }
    git(
        root,
        &format!("cannot read {file} at {base:?}"),
        &["show", &format!("{base}:./{file}")],
    )
    .map(Some)
}
