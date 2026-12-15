//! Runs every check against a repository tree.

use crate::{
    check_back_doors, check_delegated_records, check_front_doors, check_lines, check_marking,
    check_numbering, check_ratification_at, check_supersession, check_transitions, load_all,
    load_approvals, load_back_doors, load_delegated, load_front_doors, load_rules, Base, Problem,
    Rules,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Runs all checks and returns `(problems, warnings)`. Nothing stops early:
/// every check that can run does. Paths are relative to `root`. `old` is the
/// base revision; without it the checks that compare base and head are
/// skipped.
pub fn run_checks(root: &Path, old: Option<&Base>, today: &str) -> (Vec<Problem>, Vec<Problem>) {
    let (rfds, mut problems) = load_all(root);
    problems.extend(check_numbering(&rfds));

    let no_base = Base::default();
    let base = old.unwrap_or(&no_base);
    // Unreadable rules still leave RFD 0017's marking, which is in the code.
    let rules = match load_rules(&root.join("registry/ratification.toml")) {
        Ok(rules) => {
            problems.extend(check_ratification_at(&rfds, &rules, base));
            rules
        }
        Err(p) => {
            problems.push(p);
            Rules {
                kinds: BTreeMap::new(),
                roles: BTreeMap::new(),
            }
        }
    };
    problems.extend(check_marking(&rfds, old));

    let lines = match load_approvals(&root.join("registry/approvals.toml")) {
        Ok(lines) => lines,
        Err(p) => {
            problems.push(p);
            Vec::new()
        }
    };

    let delegated = match load_delegated(&root.join("registry/delegated.toml")) {
        Ok(lines) => lines,
        Err(p) => {
            problems.push(p);
            Vec::new()
        }
    };

    problems.extend(check_delegated_records(&rfds, &delegated));
    problems.extend(check_supersession(&rfds));
    if let Some(old) = old {
        problems.extend(check_transitions(&old.states(), &rfds));
        let changes = registry_changes(root, old);
        problems.extend(check_lines(
            &rfds, old, &lines, &delegated, &changes, &rules,
        ));
    }

    let mut warnings = Vec::new();
    let back = match load_back_doors(&root.join("registry/back-doors.toml")) {
        Ok(doors) => {
            let report = check_back_doors(&doors, &rfds, today);
            problems.extend(report.problems);
            warnings.extend(report.warnings);
            doors
        }
        Err(p) => {
            problems.push(p);
            Vec::new()
        }
    };
    // RFD 0022, S3: checked on every run, so a malformed entry fails here
    // and not first on a build of `server`.
    match load_front_doors(&root.join("registry/front-doors.toml")) {
        Ok(front) => problems.extend(check_front_doors(&front, &back, &rfds)),
        Err(p) => problems.push(p),
    }

    // Registry loaders report the path they were given; show it relative.
    for p in problems.iter_mut().chain(warnings.iter_mut()) {
        if let Ok(rel) = p.path.strip_prefix(root) {
            p.path = rel.to_path_buf();
        }
    }
    (problems, warnings)
}

/// The files under `registry/`, other than `registry/delegated.toml`, that
/// differ between `base` and the tree at `root`: added, removed or changed
/// (RFD 0034 D6, fourth case), in content or in git's mode, so a mode-only
/// change counts. A file that cannot be read counts as changed.
pub fn registry_changes(root: &Path, base: &Base) -> Vec<String> {
    let mut head = BTreeMap::new();
    let mut unreadable = Vec::new();
    let mut dirs = vec![root.join("registry")];
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            if dir.exists() {
                unreadable.push(dir.strip_prefix(root).unwrap_or(&dir).display().to_string());
            }
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let rel = path.strip_prefix(root).unwrap_or(&path);
            let rel = rel.to_string_lossy().replace('\\', "/");
            // Not followed: a link is compared as git stores it, by target.
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                unreadable.push(rel);
                continue;
            };
            if meta.is_dir() {
                dirs.push(path);
                continue;
            }
            let read = if meta.file_type().is_symlink() {
                std::fs::read_link(&path).map(|t| {
                    (
                        "120000".to_string(),
                        t.to_string_lossy().into_owned().into_bytes(),
                    )
                })
            } else {
                std::fs::read(&path).map(|bytes| (git_mode(&meta), bytes))
            };
            match read {
                Ok(file) => {
                    head.insert(rel, file);
                }
                Err(_) => unreadable.push(rel),
            }
        }
    }
    let mut changed: BTreeSet<String> = unreadable.into_iter().collect();
    for (path, file) in &head {
        if base.registry.get(path) != Some(file) {
            changed.insert(path.clone());
        }
    }
    for path in base.registry.keys() {
        if !head.contains_key(path) {
            changed.insert(path.clone());
        }
    }
    changed.remove("registry/delegated.toml");
    changed.into_iter().collect()
}

/// The mode git would record for a regular file: executable or not.
#[cfg(unix)]
fn git_mode(meta: &std::fs::Metadata) -> String {
    use std::os::unix::fs::PermissionsExt;
    if meta.permissions().mode() & 0o100 != 0 {
        "100755"
    } else {
        "100644"
    }
    .to_string()
}

#[cfg(not(unix))]
fn git_mode(_: &std::fs::Metadata) -> String {
    "100644".to_string()
}
