//! Runs every check against a repository tree.

use crate::{
    check_back_doors, check_numbering, check_ratification, check_supersession, check_transitions,
    load_all, load_back_doors, load_rules, Problem, State,
};
use std::collections::BTreeMap;
use std::path::Path;

/// Runs all checks and returns `(problems, warnings)`. Nothing stops early:
/// every check that can run does. Paths are relative to `root`. `old` holds
/// the states in the base revision; without it the transition check is skipped.
pub fn run_checks(
    root: &Path,
    old: Option<&BTreeMap<u32, State>>,
    today: &str,
) -> (Vec<Problem>, Vec<Problem>) {
    let (rfds, mut problems) = load_all(root);
    problems.extend(check_numbering(&rfds));

    match load_rules(&root.join("registry/ratification.toml")) {
        Ok(rules) => problems.extend(check_ratification(&rfds, &rules)),
        Err(p) => problems.push(p),
    }

    problems.extend(check_supersession(&rfds));
    if let Some(old) = old {
        problems.extend(check_transitions(old, &rfds));
    }

    let mut warnings = Vec::new();
    match load_back_doors(&root.join("registry/back-doors.toml")) {
        Ok(doors) => {
            let report = check_back_doors(&doors, &rfds, today);
            problems.extend(report.problems);
            warnings.extend(report.warnings);
        }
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
