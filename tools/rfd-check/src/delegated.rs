//! RFD 0034 D6: the controller's acceptance of a delegated `gate` RFD, and
//! `registry/delegated.toml`, its lines. The check sees only the record's
//! form; that a delegated RFD is what D1 says rests on its reviewers and the
//! merging session (RFD 0034 R3).
//!
//! A `gate` RFD whose `supersedes`, at base and at head, names no `founding`
//! RFD may carry `[controller_acceptance]` (`by = "controller"`) in place of
//! `[human_approval]`, and a line added here in the pull request's own diff
//! stands in place of his line in `registry/approvals.toml`. That holds only
//! while `registry/ratification.toml` gives `[kinds.gate]`
//! `controller_may_accept = true`, at head and, with a base, at the base too
//! (RFD 0033 DG5: the check on `main` first). `ratify.rs` checks the table;
//! `reserve.rs` checks the lines, and fails on each of D6's four cases.
//!
//! # Format
//!
//! The same as `registry/approvals.toml`'s, under its own table name and with
//! RFD 0034 D3.3's `by`:
//!
//! ```toml
//! [[acceptance]]
//! rfd = 35                 # required: the RFD's number
//! commit = "6690bdf"       # required: the commit P accepted, 7 to 40
//!                          # lowercase hex digits
//! by = "controller"        # required, and nothing else
//! ```
//!
//! Every other key is an error. An absent file reads as empty.

use crate::{is_commit, Base, Meta, Problem, Rfd, Rules};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The only kind the controller may accept (RFD 0033 DG2, RFD 0034 D1).
pub const DELEGABLE_KIND: &str = "gate";

/// The only `by` a controller's record or line may give (RFD 0034 D3.3).
pub const CONTROLLER: &str = "controller";

/// One line: the controller's acceptance of RFD `rfd` as at `commit`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DelegatedLine {
    pub rfd: u32,
    pub commit: String,
    pub by: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DelegatedFile {
    #[serde(default)]
    acceptance: Vec<DelegatedLine>,
}

/// Parses the text of a delegated file. Problems are reported against `path`.
/// `rfd` and `commit` are held to the approvals file's rules; `by` must be
/// `"controller"`.
pub fn parse_delegated(path: &Path, text: &str) -> Result<Vec<DelegatedLine>, Problem> {
    let problem = |message: String| Problem {
        path: path.to_path_buf(),
        message,
    };
    let file: DelegatedFile =
        toml::from_str(text).map_err(|e| problem(format!("invalid delegated file: {e}")))?;
    for line in &file.acceptance {
        if line.rfd == 0 {
            return Err(problem("a delegated line names RFD 0000".to_string()));
        }
        if !is_commit(&line.commit) {
            return Err(problem(format!(
                "delegated line for RFD {:04}: commit {:?} must be 7 to 40 lowercase hex digits",
                line.rfd, line.commit
            )));
        }
        if line.by != CONTROLLER {
            return Err(problem(format!(
                "delegated line for RFD {:04}: by must be {CONTROLLER:?}, not {:?} (RFD 0034 D6)",
                line.rfd, line.by
            )));
        }
    }
    Ok(file.acceptance)
}

/// Reads the delegated file at `path`; an absent file is empty.
pub fn load_delegated(path: &Path) -> Result<Vec<DelegatedLine>, Problem> {
    match fs::read_to_string(path) {
        Ok(text) => parse_delegated(path, &text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(Problem {
            path: path.to_path_buf(),
            message: format!("cannot read delegated acceptances: {e}"),
        }),
    }
}

/// Whether `registry/ratification.toml` lets the controller accept a `gate`
/// RFD: at head and, if there is a base, at the base too. An unreadable base
/// registry says no (fails closed).
pub fn controller_may_accept(rules: &Rules, base: &Base) -> bool {
    let says = |r: &Rules| {
        r.kinds
            .get(DELEGABLE_KIND)
            .is_some_and(|k| k.controller_may_accept)
    };
    says(rules) && !base.rules_unreadable && base.rules.as_ref().is_none_or(says)
}

/// The kinds RFD `n` has at head and at base. Empty if it is in neither.
fn kinds_of<'a>(n: u32, head: &'a [Rfd], base: &'a Base) -> Vec<&'a str> {
    head.iter()
        .filter(|r| r.meta.number == n)
        .map(|r| r.meta.kind.as_str())
        .chain(base.rfds.get(&n).map(|b| b.meta.kind.as_str()))
        .collect()
}

/// What RFD `meta.number` supersedes, at head and at base.
fn superseded(meta: &Meta, base: &Base) -> Vec<u32> {
    let mut all = meta.supersedes.clone();
    if let Some(b) = base.rfds.get(&meta.number) {
        all.extend(&b.meta.supersedes);
    }
    all.sort_unstable();
    all.dedup();
    all
}

/// Why `meta` may not be accepted by the controller, judged at head and
/// base, or `None` if it may: the key is on, it is `gate` at head and at
/// base, and its `supersedes` names no `founding` RFD at either. A number it
/// supersedes that is in neither tree counts as founding (fails closed).
pub fn not_delegable(meta: &Meta, head: &[Rfd], base: &Base, rules: &Rules) -> Option<String> {
    if !controller_may_accept(rules, base) {
        return Some(format!(
            "registry/ratification.toml does not give [kinds.{DELEGABLE_KIND}] controller_may_accept = true, at head and base"
        ));
    }
    if meta.kind != DELEGABLE_KIND {
        return Some(format!(
            "it is of kind {:?}, not {DELEGABLE_KIND:?}",
            meta.kind
        ));
    }
    if let Some(b) = base.rfds.get(&meta.number) {
        if b.meta.kind != DELEGABLE_KIND {
            return Some(format!(
                "at the base it is of kind {:?}, not {DELEGABLE_KIND:?}",
                b.meta.kind
            ));
        }
    }
    for t in superseded(meta, base) {
        let kinds = kinds_of(t, head, base);
        if kinds.is_empty() {
            return Some(format!(
                "it supersedes RFD {t:04}, which cannot be found, so it may be founding"
            ));
        }
        if kinds.contains(&"founding") {
            return Some(format!("it supersedes RFD {t:04}, which is founding"));
        }
    }
    None
}

/// What else, beyond being a `gate` RFD, makes RFD `meta.number` need a line
/// of his in this pull request, or `None`. Only his line covers these
/// (RFD 0034 D6, third case): its `[human_approval]` is added, changed or
/// removed; `reserve = true` is removed; or it supersedes an RFD, at head or
/// base, that needs his approval and is not `gate` at head and base.
pub fn his_reason(
    meta: &Meta,
    head: &[Rfd],
    base: &Base,
    needs: &BTreeMap<u32, String>,
) -> Option<String> {
    let old = base.rfds.get(&meta.number);
    if old.map_or(meta.human_approval.is_some(), |b| {
        b.meta.human_approval != meta.human_approval
    }) {
        return Some("its [human_approval] is added, changed or removed".to_string());
    }
    if old.is_some_and(|b| b.meta.reserve == Some(true)) && meta.reserve != Some(true) {
        return Some("it removes or reverses reserve = true".to_string());
    }
    for t in superseded(meta, base) {
        if needs.contains_key(&t) && kinds_of(t, head, base).iter().any(|k| *k != DELEGABLE_KIND) {
            return Some(format!(
                "it supersedes RFD {t:04}, which needs his approval and is not {DELEGABLE_KIND:?}"
            ));
        }
    }
    None
}
