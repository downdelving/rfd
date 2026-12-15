//! Reads RFDs, the approvals and delegated files and the registry from a base git revision, for the
//! checks that compare base and head.

use crate::{
    parse_approvals, parse_delegated, parse_rfd, parse_rules, ApprovalLine, DelegatedLine, Meta,
    Problem, Rules, State,
};
use std::collections::{BTreeMap, BTreeSet};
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
    /// The lines of `registry/delegated.toml` at the base (RFD 0034 D6), as
    /// `approvals`: empty if absent, `None` if unreadable.
    pub delegated: Option<Vec<DelegatedLine>>,
    /// Every file under `registry/` at the base, by path from `root`, with
    /// its git mode (`100644`, `100755`, `120000`) and
    /// its bytes: what D6's fourth case compares the head against.
    pub registry: BTreeMap<String, (String, Vec<u8>)>,
    /// Whether this is a real base revision (set by `read_base`), rather than
    /// the empty stand-in of a run with none. RFD 0034 D6's key is judged
    /// only for what a pull request adds or changes against a real base.
    pub given: bool,
    /// `registry/ratification.toml` at the base, if present and readable. A
    /// kind needs approval if the base's or the head's registry says so
    /// (RFD 0002 proposal 4: a registry change is judged under the rule on
    /// `main`).
    pub rules: Option<Rules>,
    /// Whether the base's `registry/ratification.toml` exists but could not
    /// be read. Then every kind needs approval (fails closed).
    pub rules_unreadable: bool,
    /// Numbers, read from the directory name, of RFDs whose base `README.md`
    /// could not be read. A change to one needs a line (fails closed).
    pub unreadable: BTreeSet<u32>,
}

impl Base {
    /// The state of each RFD at the base, for the transition check.
    pub fn states(&self) -> BTreeMap<u32, State> {
        self.rfds.iter().map(|(&n, r)| (n, r.meta.state)).collect()
    }
}

/// Reads the RFDs and approvals file at `base`, plus warnings for old files
/// that could not be read or parsed. An unreadable RFD is left out of `rfds`
/// and its number recorded in `unreadable`. A base with no `rfd/` directory, or a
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
    let mut unreadable = BTreeSet::new();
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
            Err(reason) => {
                // `rfd/NNNN-...`: the number, if the name has one.
                let name = dir.rsplit('/').next().unwrap_or_default();
                if let Some(n) = name.get(..4).and_then(|d| d.parse().ok()) {
                    unreadable.insert(n);
                }
                warnings.push(Problem {
                    path: PathBuf::from(&readme),
                    message: format!("cannot read this RFD's state at {base}: {reason}"),
                })
            }
        }
    }

    // An unreadable approvals file counts no line as added (fails closed).
    // Unreadable base rules make every kind need approval (fails closed).
    let approvals = read_registry(
        root,
        base,
        "approvals.toml",
        parse_approvals,
        "no line counts as added",
        &mut warnings,
    )?
    .unwrap_or(Some(Vec::new()));
    let delegated = read_registry(
        root,
        base,
        "delegated.toml",
        parse_delegated,
        "no line counts as added",
        &mut warnings,
    )?
    .unwrap_or(Some(Vec::new()));
    let mut registry = BTreeMap::new();
    let listing = git(
        root,
        &format!("cannot list registry/ at {base:?}"),
        &["ls-tree", "-r", "-z", base, "registry/"],
    )?;
    for entry in listing.split(|b| *b == 0) {
        let entry = String::from_utf8_lossy(entry);
        let Some((info, path)) = entry.split_once('\t') else {
            continue;
        };
        let mut info = info.split(' ');
        let (Some(mode), Some("blob")) = (info.next(), info.next()) else {
            continue;
        };
        let bytes = git(
            root,
            &format!("cannot read {path} at {base:?}"),
            &["show", &format!("{base}:./{path}")],
        )?;
        registry.insert(path.to_string(), (mode.to_string(), bytes));
    }
    let rules = read_registry(
        root,
        base,
        "ratification.toml",
        parse_rules,
        "every kind needs approval",
        &mut warnings,
    )?;
    let rules_unreadable = matches!(rules, Some(None));
    Ok((
        Base {
            rfds,
            approvals,
            delegated,
            registry,
            given: true,
            rules: rules.flatten(),
            rules_unreadable,
            unreadable,
        },
        warnings,
    ))
}

/// Reads and parses `registry/<name>` at `base`: `None` if absent,
/// `Some(None)` with a warning if it cannot be parsed.
fn read_registry<T>(
    root: &Path,
    base: &str,
    name: &str,
    parse: fn(&Path, &str) -> Result<T, Problem>,
    then: &str,
    warnings: &mut Vec<Problem>,
) -> Result<Option<Option<T>>, String> {
    let path = format!("registry/{name}");
    let Some(bytes) = read_blob(root, base, "registry/", &path)? else {
        return Ok(None);
    };
    let parsed = String::from_utf8(bytes)
        .map_err(|e| format!("not valid UTF-8: {e}"))
        .and_then(|text| parse(Path::new(&path), &text).map_err(|p| p.message));
    Ok(Some(match parsed {
        Ok(value) => Some(value),
        Err(reason) => {
            warnings.push(Problem {
                path: PathBuf::from(&path),
                message: format!("cannot read this file at {base}, so {then}: {reason}"),
            });
            None
        }
    }))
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
