//! RFD 0034 D6: the controller's acceptance of a delegated `gate` RFD, and
//! `registry/delegated.toml`, its lines. The check sees only the record's
//! form; that a delegated RFD is what D1 says rests on its reviewers and the
//! merging session (RFD 0034 R3).
//!
//! A `gate` RFD whose `supersedes`, at base and at head, names no `founding`
//! RFD may carry `[controller_acceptance]` (`by = "controller"`) in place of
//! `[human_approval]`, and a line added here in the pull request's own diff
//! stands in place of his line in `registry/approvals.toml`.
//!
//! A line stands only for an RFD carrying a `[controller_acceptance]` that D6
//! allows (its acceptance, or the correction and leaving of a delegated RFD,
//! D3.5), or for D3.3's supersession bookkeeping: a `gate` RFD whose only
//! change is `state = "superseded"` and `superseded_by = m`, where `m` adds
//! its `[controller_acceptance]`, with a line that stands, in the same pull
//! request and names it in `supersedes`, and the superseded RFD carries no
//! approval of his (no `[human_approval]` at base or head). That change must touch no other
//! byte of the superseded RFD's file, comments included, and the superseded
//! RFD may not have a line of his in `registry/approvals.toml`, be
//! `founding`, or be RFD 0033 or 0034 (RFD 0033 DG2 item 6, by number; no
//! delegated RFD is one of them or supersedes one). Never for a correction or
//! leaving of an RFD he approved: only his line covers that.
//!
//! **The key.** `registry/ratification.toml`'s `[kinds.gate]`
//! `controller_may_accept = true` is needed, at head and at base (RFD 0033
//! DG5: the check on `main` first), for what a pull request adds or changes:
//! a `[controller_acceptance]` added or changed since the base, and every
//! line added here. A record already merged, or any record on a run with no
//! base, is checked for its form only, so turning the key off stops new
//! delegated acceptances and leaves merged ones valid: a merged delegated RFD
//! is reversed by a later RFD (RFD 0033 DG4, RFD 0034 D5).
//!
//! `ratify.rs` checks the table; `reserve.rs` checks the lines in the diff,
//! and fails on each of D6's four cases; `check_delegated_records` checks
//! the whole tree, records against lines.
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

use crate::{is_commit, Base, Meta, Problem, Rfd, Rules, State};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The only kind the controller may accept (RFD 0033 DG2, RFD 0034 D1).
pub const DELEGABLE_KIND: &str = "gate";

/// RFD 0033 DG2 item 6 keeps "RFDs 0033 and 0034" his by number: no
/// delegated RFD is one of them or supersedes one, at head or base.
pub const HIS_BY_NUMBER: [u32; 2] = [33, 34];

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

/// Why the key does not allow a new delegated record or line, or `None`.
pub fn key_refusal(rules: &Rules, base: &Base) -> Option<String> {
    (!controller_may_accept(rules, base)).then(|| format!(
        "registry/ratification.toml does not give [kinds.{DELEGABLE_KIND}] controller_may_accept = true, at head and base"
    ))
}

/// Why `meta` may not be accepted by the controller, judged at head and
/// base, or `None` if it may: the key is on (`key_refusal`), and its form
/// allows it (`form_refusal`).
pub fn not_delegable(meta: &Meta, head: &[Rfd], base: &Base, rules: &Rules) -> Option<String> {
    key_refusal(rules, base).or_else(|| form_refusal(meta, head, base))
}

/// Why `meta`'s form does not allow the controller's acceptance, whatever
/// the key, or `None`: it must be `gate` at head and at base, and its
/// `supersedes` names no `founding` RFD at either. A number it supersedes
/// that is in neither tree counts as founding (fails closed). Neither it nor
/// any RFD it supersedes may be one of `HIS_BY_NUMBER`.
pub fn form_refusal(meta: &Meta, head: &[Rfd], base: &Base) -> Option<String> {
    if HIS_BY_NUMBER.contains(&meta.number) {
        return Some(format!(
            "RFD {:04} is his by number (RFD 0033 DG2 item 6)",
            meta.number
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
        if HIS_BY_NUMBER.contains(&t) {
            return Some(format!(
                "it supersedes RFD {t:04}, which is his by number (RFD 0033 DG2 item 6)"
            ));
        }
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

/// Whether `meta` adds or changes `[controller_acceptance]` against the base.
/// On a run with no base, never: there is nothing to compare.
pub fn record_is_new(meta: &Meta, base: &Base) -> bool {
    base.given
        && meta.controller_acceptance.is_some()
        && base
            .rfds
            .get(&meta.number)
            .is_none_or(|b| b.meta.controller_acceptance != meta.controller_acceptance)
}

/// Why a line added to `registry/delegated.toml` for `rfd` cannot stand in
/// place of his line, or `None` if it can (see the module's documentation).
/// `added` holds the numbers of every RFD with a line added in this diff.
pub fn line_refusal(
    rfd: &Rfd,
    head: &[Rfd],
    base: &Base,
    rules: &Rules,
    needs: &BTreeMap<u32, String>,
    added: &std::collections::BTreeSet<u32>,
) -> Option<String> {
    if let Some(why) = key_refusal(rules, base) {
        return Some(why);
    }
    let meta = &rfd.meta;
    if meta.controller_acceptance.is_some() {
        return form_refusal(meta, head, base).or_else(|| his_reason(meta, head, base, needs));
    }
    let no_record = "it carries no [controller_acceptance]".to_string();
    if base
        .rfds
        .get(&meta.number)
        .is_some_and(|b| b.meta.controller_acceptance.is_some())
    {
        return Some(format!("{no_record}, which it had at the base"));
    }
    if let Some(why) = form_refusal(meta, head, base) {
        return Some(why);
    }
    // D3.3: the supersession bookkeeping of a delegated acceptance.
    let bookkeeping = || -> Result<(), String> {
        let old = base.rfds.get(&meta.number).ok_or("it is not on the base")?;
        let m = meta
            .superseded_by
            .filter(|_| meta.state == State::Superseded && old.meta.state != State::Superseded);
        let m = m.ok_or("it is not moved to superseded here")?;
        // A whitelist: only an RFD that carries no approval of his at all.
        // A delegated RFD (with [controller_acceptance]) never reaches here;
        // its leaving is D3.5's. So refused: [human_approval] at base or
        // head (approved before approvals.toml lines existed, as RFD 0017),
        // a line of his, founding (form_refusal above), and his by number
        // (HIS_BY_NUMBER, also in form_refusal).
        if old.meta.human_approval.is_some() || meta.human_approval.is_some() {
            return Err("it carries [human_approval], so he approved it".into());
        }
        match &base.approvals {
            None => return Err("registry/approvals.toml at the base cannot be read".into()),
            Some(lines) if lines.iter().any(|l| l.rfd == meta.number) => {
                return Err("it has a line of his in registry/approvals.toml".into())
            }
            Some(_) => {}
        }
        if !only_state_moved(&old.text, &rfd.text, m) {
            return Err("its file changes in more than its state and superseded_by lines".into());
        }
        let by = head
            .iter()
            .find(|r| r.meta.number == m)
            .ok_or(format!("RFD {m:04}, which supersedes it, is not here"))?;
        if !by.meta.supersedes.contains(&meta.number) {
            return Err(format!("RFD {m:04} does not name it in supersedes"));
        }
        if !record_is_new(&by.meta, base) {
            return Err(format!(
                "RFD {m:04} does not add its [controller_acceptance] in this pull request"
            ));
        }
        if !added.contains(&m) || line_refusal(by, head, base, rules, needs, added).is_some() {
            return Err(format!("RFD {m:04} has no line added here that stands"));
        }
        Ok(())
    };
    bookkeeping().err().map(|why| {
        format!(
            "{no_record}, and it is not RFD 0034 D3.3's supersession bookkeeping by a delegated RFD accepted in this pull request: {why}"
        )
    })
}

/// The whole tree, records against lines (no base needed): every RFD with
/// `[controller_acceptance]` has a line in `registry/delegated.toml`, and
/// every line names an RFD that has one, or one superseded by an RFD that
/// has one and names it in `supersedes` (D3.3).
pub fn check_delegated_records(rfds: &[Rfd], lines: &[DelegatedLine]) -> Vec<Problem> {
    let mut problems = Vec::new();
    let has_record = |n: u32| {
        rfds.iter()
            .find(|r| r.meta.number == n)
            .filter(|r| r.meta.controller_acceptance.is_some())
    };
    for rfd in rfds {
        let n = rfd.meta.number;
        if rfd.meta.controller_acceptance.is_some() && !lines.iter().any(|l| l.rfd == n) {
            problems.push(Problem {
                path: rfd.dir.join("README.md"),
                message: format!(
                    "it carries [controller_acceptance], but registry/delegated.toml has no line for RFD {n} (RFD 0034 D6)"
                ),
            });
        }
    }
    let mut named: Vec<u32> = lines.iter().map(|l| l.rfd).collect();
    named.sort_unstable();
    named.dedup();
    for n in named {
        let target = rfds.iter().find(|r| r.meta.number == n);
        let fits = target.is_some_and(|t| {
            t.meta.controller_acceptance.is_some()
                || t.meta
                    .superseded_by
                    .and_then(has_record)
                    .is_some_and(|by| by.meta.supersedes.contains(&n))
        });
        if !fits {
            problems.push(Problem {
                path: std::path::PathBuf::from("registry/delegated.toml"),
                message: format!(
                    "a line names RFD {n}, which carries no [controller_acceptance] and is not superseded by an RFD that does (RFD 0034 D3.3, D6)"
                ),
            });
        }
    }
    problems
}

/// Whether `new` is `old` with exactly the bookkeeping of D3.3 and no other
/// byte: one `state = ...` line of `old` reads `state = "superseded"`, and
/// one line `superseded_by = m` is added. `old` may have no `superseded_by`
/// line, and nothing else may differ, comments and blank lines included.
pub fn only_state_moved(old: &str, new: &str, m: u32) -> bool {
    let added = format!("superseded_by = {m}");
    let old: Vec<&str> = old.split('\n').collect();
    let new: Vec<&str> = new.split('\n').collect();
    if old.iter().any(|l| l.starts_with("superseded_by")) {
        return false;
    }
    let Some(at) = new.iter().position(|l| *l == added) else {
        return false;
    };
    let mut new = new;
    new.remove(at);
    if new.len() != old.len() {
        return false;
    }
    let differ: Vec<usize> = (0..old.len()).filter(|&i| old[i] != new[i]).collect();
    match differ.as_slice() {
        [i] => old[*i].starts_with("state = ") && new[*i] == "state = \"superseded\"",
        _ => false,
    }
}
