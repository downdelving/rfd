//! Runs every check against a repository tree.

use crate::{
    check_approval_lines, check_back_doors, check_front_doors, check_marking, check_numbering,
    check_ratification_at, check_supersession, check_transitions, load_all, load_approvals,
    load_back_doors, load_front_doors, load_rules, Base, Problem, Rules,
};
use std::collections::BTreeMap;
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

    problems.extend(check_supersession(&rfds));
    if let Some(old) = old {
        problems.extend(check_transitions(&old.states(), &rfds));
        problems.extend(check_approval_lines(&rfds, old, &lines, &rules));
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
