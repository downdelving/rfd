//! Loads every RFD from disk and checks directory and numbering rules.

use crate::{parse_rfd, Meta, Problem};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// A loaded RFD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rfd {
    /// Directory of the RFD, relative to the repository root (e.g. `rfd/0003-a`).
    pub dir: PathBuf,
    pub meta: Meta,
    pub body: String,
    /// The whole `README.md`, front matter included, as read from disk.
    pub text: String,
}

/// True for `NNNN-slug`: four ASCII digits, `-`, then a non-empty run of
/// lowercase ASCII letters, digits and hyphens.
fn valid_dir_name(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() > 5
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..]
            .iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

/// Reads `root/rfd/*/README.md`, sorted by directory name. Structural problems
/// are returned alongside the RFDs that did load.
pub fn load_all(root: &Path) -> (Vec<Rfd>, Vec<Problem>) {
    let mut rfds = Vec::new();
    let mut problems = Vec::new();
    let rel_root = PathBuf::from("rfd");
    let problem = |path: PathBuf, message: String| Problem { path, message };

    let abs_root = root.join(&rel_root);
    if !abs_root.exists() {
        return (rfds, problems);
    }
    let read = match fs::read_dir(&abs_root) {
        Ok(read) => read,
        Err(e) => {
            problems.push(problem(rel_root, format!("cannot read directory: {e}")));
            return (rfds, problems);
        }
    };

    let mut names = Vec::new();
    for entry in read {
        match entry {
            Ok(entry) => names.push(entry.file_name()),
            Err(e) => problems.push(problem(rel_root.clone(), format!("cannot read entry: {e}"))),
        }
    }
    names.sort();

    for os_name in names {
        let name = os_name.to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let rel_dir = rel_root.join(&os_name);
        let abs_dir = root.join(&rel_dir);
        if !abs_dir.is_dir() {
            problems.push(problem(
                rel_dir,
                "only directories named NNNN-slug are allowed under rfd/".to_string(),
            ));
            continue;
        }
        if !valid_dir_name(&name) {
            problems.push(problem(
                rel_dir,
                "directory name must be NNNN-slug: four digits, a hyphen, then lowercase ASCII letters, digits and hyphens".to_string(),
            ));
            continue;
        }
        let readme_rel = rel_dir.join("README.md");
        let text = match fs::read_to_string(root.join(&readme_rel)) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                problems.push(problem(rel_dir, "directory has no README.md".to_string()));
                continue;
            }
            Err(e) => {
                problems.push(problem(readme_rel, format!("cannot read README.md: {e}")));
                continue;
            }
        };
        match parse_rfd(&readme_rel, &text) {
            Ok((meta, body)) => rfds.push(Rfd {
                dir: rel_dir,
                meta,
                body,
                text,
            }),
            Err(p) => problems.push(p),
        }
    }
    (rfds, problems)
}

/// Checks numbering across the loaded set: directory number versus
/// `meta.number`, number 0, and duplicate numbers.
pub fn check_numbering(rfds: &[Rfd]) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut by_number: BTreeMap<u32, Vec<&Rfd>> = BTreeMap::new();

    for rfd in rfds {
        let readme = rfd.dir.join("README.md");
        let dir_name = rfd
            .dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if rfd.meta.number == 0 {
            problems.push(Problem {
                path: readme.clone(),
                message: "RFD number 0000 is not allowed".to_string(),
            });
        }
        let dir_number = dir_name.get(..4).and_then(|s| s.parse::<u32>().ok());
        if let Some(n) = dir_number {
            if n != rfd.meta.number {
                problems.push(Problem {
                    path: readme,
                    message: format!(
                        "directory number {n:04} does not match number {} in front matter",
                        rfd.meta.number
                    ),
                });
            }
        }
        by_number.entry(rfd.meta.number).or_default().push(rfd);
    }

    for (number, group) in by_number {
        if number == 0 || group.len() < 2 {
            continue;
        }
        let names: Vec<String> = group.iter().map(|r| r.dir.display().to_string()).collect();
        problems.push(Problem {
            path: group[0].dir.join("README.md"),
            message: format!(
                "number {number} is used by more than one RFD: {}",
                names.join(", ")
            ),
        });
    }
    problems
}
