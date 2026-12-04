//! Back-door registry. A back door is a temporary shortcut, allowed while the
//! project bootstraps, registered with a reason and a condition for removal.
//! The check fails once an entry's removal condition is met, so that the
//! shortcut is removed together with the entry.

use crate::{Problem, Rfd, State};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Where the registry lives, relative to the repository root. Used as the
/// path of problems found by [`check_back_doors`].
const REGISTRY_PATH: &str = "registry/back-doors.toml";

/// When a back door must be removed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Removal {
    /// Due once the named RFD is committed.
    RfdCommitted { rfd: u32 },
    /// Due on this date (`YYYY-MM-DD`), inclusive.
    Date { on: String },
    /// Due once someone sets `done = true` by hand.
    Manual { done: bool },
}

/// One registered back door.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackDoor {
    pub id: String,
    /// Either `"tool"` or `"process"`.
    pub kind: String,
    /// What the shortcut is.
    pub what: String,
    /// Why it is allowed.
    pub why: String,
    pub added_by: String,
    /// `YYYY-MM-DD`.
    pub added: String,
    /// `YYYY-MM-DD`; past this date the entry draws a warning.
    pub review_by: String,
    pub removal: Removal,
}

/// The file as written: a list of `[[door]]` tables.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Registry {
    #[serde(default)]
    door: Vec<BackDoor>,
}

/// Reads the registry. Fails on unreadable or unparseable input and unknown
/// keys; problems are reported against `path`. An empty file has no doors.
pub fn load_back_doors(path: &Path) -> Result<Vec<BackDoor>, Problem> {
    let problem = |message: String| Problem {
        path: path.to_path_buf(),
        message,
    };
    let text =
        fs::read_to_string(path).map_err(|e| problem(format!("cannot read back doors: {e}")))?;
    let registry: Registry =
        toml::from_str(&text).map_err(|e| problem(format!("invalid back-door registry: {e}")))?;
    Ok(registry.door)
}

/// Outcome of checking the registry.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DoorReport {
    pub problems: Vec<Problem>,
    pub warnings: Vec<Problem>,
}

/// True for `YYYY-MM-DD` with digits in the right places, month 01-12, day 01-31.
fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if !(digits(0..4) && digits(5..7) && digits(8..10)) {
        return false;
    }
    let month = (b[5] - b'0') * 10 + (b[6] - b'0');
    let day = (b[8] - b'0') * 10 + (b[9] - b'0');
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

/// Checks every door. `today` is a trusted `YYYY-MM-DD` string.
pub fn check_back_doors(doors: &[BackDoor], rfds: &[Rfd], today: &str) -> DoorReport {
    let mut report = DoorReport::default();
    let mut seen = BTreeSet::new();
    let path = PathBuf::from(REGISTRY_PATH);

    for door in doors {
        let id = &door.id;
        let mut problems = Vec::new();

        if !seen.insert(id.as_str()) {
            problems.push(format!("back door {id:?}: duplicate id"));
        }
        if !matches!(door.kind.as_str(), "tool" | "process") {
            problems.push(format!(
                "back door {id:?}: kind {:?} must be \"tool\" or \"process\"",
                door.kind
            ));
        }
        for (field, value) in [
            ("what", &door.what),
            ("why", &door.why),
            ("added_by", &door.added_by),
        ] {
            if value.trim().is_empty() {
                problems.push(format!("back door {id:?}: {field} must not be empty"));
            }
        }
        for (field, value) in [("added", &door.added), ("review_by", &door.review_by)] {
            if !is_date(value) {
                problems.push(format!(
                    "back door {id:?}: {field} {value:?} is not a date shaped YYYY-MM-DD"
                ));
            }
        }

        const DUE: &str = "remove this entry and the thing it permits";
        match &door.removal {
            Removal::RfdCommitted { rfd } => match rfds.iter().find(|r| r.meta.number == *rfd) {
                None => problems.push(format!(
                    "back door {id:?}: removal names RFD {rfd}, which does not exist"
                )),
                Some(r) if r.meta.state == State::Committed => {
                    problems.push(format!("back door {id:?}: RFD {rfd} is committed; {DUE}"))
                }
                Some(_) => {}
            },
            Removal::Date { on } => {
                if !is_date(on) {
                    problems.push(format!(
                        "back door {id:?}: removal date {on:?} is not a date shaped YYYY-MM-DD"
                    ));
                } else if today >= on.as_str() {
                    problems.push(format!(
                        "back door {id:?}: removal date {on} has been reached; {DUE}"
                    ));
                }
            }
            Removal::Manual { done } => {
                if *done {
                    problems.push(format!("back door {id:?}: marked done; {DUE}"));
                }
            }
        }

        report
            .problems
            .extend(problems.into_iter().map(|message| Problem {
                path: path.clone(),
                message,
            }));

        if is_date(&door.review_by) && today > door.review_by.as_str() {
            report.warnings.push(Problem {
                path: path.clone(),
                message: format!(
                    "back door {id:?}: review_by {} has passed; review it, and renew or remove it",
                    door.review_by
                ),
            });
        }
    }
    report
}
