//! Back-door registry. A back door is a temporary shortcut, allowed while the
//! project bootstraps, registered with a reason and a condition for removal.
//! The check fails once an entry's removal condition is met, so that the
//! shortcut is removed together with the entry.
//!
//! RFD 0011, Z4, adds keys; this module requires them. The shape, which the
//! comment at the top of `registry/back-doors.toml` repeats:
//!
//! - Every entry: `id`, `kind` (`tool` or `process`), `what`, `why`,
//!   `added_by`, `added`, `review_by`, `removal`, as before.
//! - `word`: one or more `[[door.word]]` tables, each a quotation of the
//!   project owner: `quote` (his words, verbatim), `where` (where they are
//!   recorded), `when` (`YYYY-MM-DD`), and optionally `asked` (the question
//!   put to him, verbatim). Required of every `tool` entry, and of every
//!   entry whose `added` date is on or after [`RFD_0011_ACCEPTED`].
//! - A `tool` entry also needs `transport` (one of [`TRANSPORTS`]), `routes`
//!   (prose, RFD 0011 Z9), and one or more `[[door.tool]]` tables. Each tool
//!   has `name`; `arguments`, a list (possibly empty) of `{ name, type }`,
//!   `type` one of [`ARGUMENT_TYPES`], with `values` (the stated set) for
//!   `one-of` and `justification` for `text`; and its terms (RFD 0011 Z14),
//!   `who`, `instruction`, `records`, `pair` and `review`, each prose.
//! - A `process` entry carries none of `transport`, `routes` or `tool`
//!   (RFD 0011: only Z3, Z4 and Z7 apply to it).
//! - Any entry may carry `expires = { on, what }`: the date on which
//!   something outside the registry lapses, and what (RFD 0011 Z7).
//!
//! Dates in time (RFD 0011 Z7): `review_by` passed warns, and thirty days
//! after it fails; `expires.on` warns from thirty days before and fails from
//! seven days before. The thresholds are the RFD's labelled guesses.

use crate::{Problem, Rfd, State};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Where the registry lives, relative to the repository root. Used as the
/// path of problems found by [`check_back_doors`].
pub const REGISTRY_PATH: &str = "registry/back-doors.toml";

/// The day RFD 0011 was accepted (its acceptance pull request, #40, merged
/// that day; the owner's approval in its front matter has the same date).
/// Z4 requires `word` of "every entry added after this RFD is accepted". The
/// registry records only a day, `added`, so an entry added on this day is
/// read as added after: the reading that asks for the record rather than
/// excuses it.
pub const RFD_0011_ACCEPTED: &str = "2026-12-06";

/// RFD 0011 Z4: "a closed list with one value today, `unix-socket`".
pub const TRANSPORTS: &[&str] = &["unix-socket"];

/// RFD 0011 Z4's closed list of argument types. `one-of` is "one of a stated
/// set of values" (the set is the argument's `values`); `text` needs a
/// `justification` in the entry.
pub const ARGUMENT_TYPES: &[&str] = &[
    "identifier",
    "identifiers",
    "integer",
    "issue",
    "one-of",
    "text",
];

/// RFD 0011 Z7: review-by fails this many days after it passes.
pub const REVIEW_BY_GRACE_DAYS: i64 = 30;
/// RFD 0011 Z7: `expires.on` warns from this many days before.
pub const EXPIRES_WARN_DAYS: i64 = 30;
/// RFD 0011 Z7: `expires.on` fails from this many days before.
pub const EXPIRES_FAIL_DAYS: i64 = 7;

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

/// One quotation of the project owner (RFD 0011 Z4, `word`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Word {
    /// His words, verbatim and whole.
    pub quote: String,
    /// Where they are recorded: the owner record's section, or a link.
    pub r#where: String,
    /// `YYYY-MM-DD`.
    pub when: String,
    /// The question put to him, verbatim, where there was one.
    #[serde(default)]
    pub asked: Option<String>,
}

/// One argument of a tool, typed from [`ARGUMENT_TYPES`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Argument {
    pub name: String,
    pub r#type: String,
    /// The stated set, for `one-of` only.
    #[serde(default)]
    pub values: Vec<String>,
    /// Why free text is needed, for `text` only.
    #[serde(default)]
    pub justification: Option<String>,
}

/// One tool of a `tool` entry, with its arguments and its terms (Z14).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    pub name: String,
    /// Required, so that "takes no arguments" is stated, as `[]`.
    pub arguments: Vec<Argument>,
    /// Who may call it.
    pub who: String,
    /// On what instruction.
    pub instruction: String,
    /// What it records.
    pub records: String,
    /// What it is paired with, or that the act cannot be undone.
    pub pair: String,
    /// What review follows.
    pub review: String,
}

/// RFD 0011 Z7: the date something outside the registry lapses, and what.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expires {
    pub on: String,
    pub what: String,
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
    /// `YYYY-MM-DD`; past this date the entry draws a warning, and thirty
    /// days past it a problem.
    pub review_by: String,
    pub removal: Removal,
    /// The project owner's words allowing it.
    #[serde(default)]
    pub word: Vec<Word>,
    /// `tool` entries: one of [`TRANSPORTS`].
    #[serde(default)]
    pub transport: Option<String>,
    /// `tool` entries: every way of becoming a process that can reach it.
    #[serde(default)]
    pub routes: Option<String>,
    /// `tool` entries: its tools, as `[[door.tool]]`.
    #[serde(default)]
    pub tool: Vec<Tool>,
    #[serde(default)]
    pub expires: Option<Expires>,
}

/// The file as written: a list of `[[door]]` tables.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Registry {
    #[serde(default)]
    door: Vec<BackDoor>,
}

/// Parses registry text. Fails on unparseable input, unknown keys and missing
/// required keys of a tool or argument.
pub fn parse_back_doors(text: &str) -> Result<Vec<BackDoor>, String> {
    toml::from_str::<Registry>(text)
        .map(|r| r.door)
        .map_err(|e| format!("invalid back-door registry: {e}"))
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
    parse_back_doors(&text).map_err(problem)
}

/// Outcome of checking the registry.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DoorReport {
    pub problems: Vec<Problem>,
    pub warnings: Vec<Problem>,
}

/// What a finding about one entry is. The registry check reports every
/// class; Z6's check of a binary's doors uses only some (see
/// [`crate::check_exposed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindingClass {
    /// The entry is not well formed: the registry is malformed.
    Malformed,
    /// The entry's removal condition is met.
    Due,
    /// `review_by` passed thirty days ago or more: a problem on `rfd` only.
    ReviewOverdue,
    /// `expires.on` is seven days off or less: a problem on `rfd` only.
    Expiring,
    /// A warning: `review_by` passed, or `expires.on` is thirty days off or less.
    Warning,
}

/// One finding about one entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub id: String,
    pub class: FindingClass,
    pub message: String,
}

/// True for `YYYY-MM-DD` naming a real day of the proleptic Gregorian
/// calendar: month 01-12, and a day that month has (29 February only in a
/// leap year).
pub fn is_date(s: &str) -> bool {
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
    let year = s[0..4].parse::<u32>().unwrap_or(0);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (1..=12).contains(&month) && (1..=days).contains(&day)
}

/// Days since 1970-01-01 of a date that [`is_date`] accepts (proleptic
/// Gregorian).
fn day_number(s: &str) -> i64 {
    let n = |r: std::ops::Range<usize>| s[r].parse::<i64>().unwrap_or(0);
    let (y, m, d) = (n(0..4), n(5..7), n(8..10));
    // Howard Hinnant's days_from_civil.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `to - from` in days, for two dates [`is_date`] accepts.
fn days_between(from: &str, to: &str) -> i64 {
    day_number(to) - day_number(from)
}

/// What [`argument_problems`] reads of an argument, from either registry.
pub(crate) struct ArgumentShape<'a> {
    pub name: &'a str,
    pub r#type: &'a str,
    pub values: &'a [String],
    pub justification: Option<&'a str>,
}

/// Z4's checks of one tool's arguments: names unique and not empty, the type
/// on the closed list, `values` for `one-of` only, `justification` for
/// `text` only. Shared by both registries (RFD 0022, S3: "in Z4's types").
pub(crate) fn argument_problems<'a>(
    t: &str,
    arguments: impl Iterator<Item = ArgumentShape<'a>>,
) -> Vec<String> {
    let mut out = Vec::new();
    let blank = |s: &str| s.trim().is_empty();
    let mut arg_names = BTreeSet::new();
    for arg in arguments {
        let a = arg.name;
        if blank(a) {
            out.push(format!("tool {t:?}: an argument's name must not be empty"));
        } else if !arg_names.insert(a) {
            out.push(format!("tool {t:?}: argument {a:?}: duplicate name"));
        }
        let ty = arg.r#type;
        if !ARGUMENT_TYPES.contains(&ty) {
            out.push(format!(
                "tool {t:?}: argument {a:?}: type {ty:?} is not on the closed list {ARGUMENT_TYPES:?} (RFD 0011, Z4)"
            ));
        }
        if ty == "one-of" {
            if arg.values.is_empty() || arg.values.iter().any(|v| blank(v)) {
                out.push(format!(
                    "tool {t:?}: argument {a:?}: a one-of argument states its values, none empty"
                ));
            }
        } else if !arg.values.is_empty() {
            out.push(format!(
                "tool {t:?}: argument {a:?}: values belong only to a one-of argument"
            ));
        }
        if ty == "text" {
            if arg.justification.is_none_or(blank) {
                out.push(format!(
                    "tool {t:?}: argument {a:?}: a text argument needs a justification (RFD 0011, Z4)"
                ));
            }
        } else if arg.justification.is_some() {
            out.push(format!(
                "tool {t:?}: argument {a:?}: justification belongs only to a text argument"
            ));
        }
    }
    out
}

/// Checks the keys RFD 0011 Z4 adds. Returns messages without the id prefix.
fn z4_problems(door: &BackDoor) -> Vec<String> {
    let mut out = Vec::new();
    let blank = |s: &str| s.trim().is_empty();
    let is_tool = door.kind == "tool";

    let word_required =
        is_tool || (is_date(&door.added) && door.added.as_str() >= RFD_0011_ACCEPTED);
    if door.word.is_empty() && word_required {
        out.push(if is_tool {
            "word is required of every tool entry: the project owner's words, quoted with where and when (RFD 0011, Z4)".to_string()
        } else {
            format!(
                "word is required of every entry added on or after {RFD_0011_ACCEPTED}, when RFD 0011 was accepted (Z4)"
            )
        });
    }
    for (i, w) in door.word.iter().enumerate() {
        let n = i + 1;
        if blank(&w.quote) {
            out.push(format!("word {n}: quote must not be empty"));
        }
        if blank(&w.r#where) {
            out.push(format!("word {n}: where must not be empty"));
        }
        if !is_date(&w.when) {
            out.push(format!(
                "word {n}: when {:?} is not a date shaped YYYY-MM-DD",
                w.when
            ));
        }
        if w.asked.as_deref().is_some_and(blank) {
            out.push(format!("word {n}: asked, where given, must not be empty"));
        }
    }

    if !is_tool {
        for (key, present) in [
            ("transport", door.transport.is_some()),
            ("routes", door.routes.is_some()),
            ("tool", !door.tool.is_empty()),
        ] {
            if present {
                out.push(format!("{key} belongs only to a tool entry"));
            }
        }
    } else {
        match door.transport.as_deref() {
            None => out.push(format!(
                "transport is required of a tool entry: one of {TRANSPORTS:?} (RFD 0011, Z4)"
            )),
            Some(t) if !TRANSPORTS.contains(&t) => out.push(format!(
                "transport {t:?} is not on the closed list {TRANSPORTS:?} (RFD 0011, Z4)"
            )),
            Some(_) => {}
        }
        match door.routes.as_deref() {
            None => out.push("routes is required of a tool entry (RFD 0011, Z4 and Z9)".into()),
            Some(r) if blank(r) => out.push("routes must not be empty".into()),
            Some(_) => {}
        }
        if door.tool.is_empty() {
            out.push(
                "a tool entry states its tools, as one or more [[door.tool]] tables (RFD 0011, K1 and Z4)"
                    .into(),
            );
        }
    }

    let mut tool_names = BTreeSet::new();
    for tool in &door.tool {
        let t = &tool.name;
        if blank(t) {
            out.push("a tool's name must not be empty".into());
        } else if !tool_names.insert(t.as_str()) {
            out.push(format!("tool {t:?}: duplicate name"));
        }
        for (term, value) in [
            ("who", &tool.who),
            ("instruction", &tool.instruction),
            ("records", &tool.records),
            ("pair", &tool.pair),
            ("review", &tool.review),
        ] {
            if blank(value) {
                out.push(format!(
                    "tool {t:?}: {term} must not be empty (RFD 0011, Z14)"
                ));
            }
        }
        out.extend(argument_problems(
            t,
            tool.arguments.iter().map(|a| ArgumentShape {
                name: &a.name,
                r#type: &a.r#type,
                values: &a.values,
                justification: a.justification.as_deref(),
            }),
        ));
    }

    if let Some(e) = &door.expires {
        if !is_date(&e.on) {
            out.push(format!(
                "expires.on {:?} is not a date shaped YYYY-MM-DD",
                e.on
            ));
        }
        if blank(&e.what) {
            out.push("expires.what must not be empty".into());
        }
    }
    out
}

/// Every finding about every entry. `today` is a trusted `YYYY-MM-DD` string.
pub fn assess_back_doors(doors: &[BackDoor], rfds: &[Rfd], today: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut seen = BTreeSet::new();

    for door in doors {
        let id = &door.id;
        let mut add = |class: FindingClass, message: String| {
            findings.push(Finding {
                id: id.clone(),
                class,
                message: format!("back door {id:?}: {message}"),
            })
        };
        use FindingClass::*;

        if !seen.insert(id.as_str()) {
            add(Malformed, "duplicate id".into());
        }
        if !matches!(door.kind.as_str(), "tool" | "process") {
            add(
                Malformed,
                format!("kind {:?} must be \"tool\" or \"process\"", door.kind),
            );
        }
        for (field, value) in [
            ("what", &door.what),
            ("why", &door.why),
            ("added_by", &door.added_by),
        ] {
            if value.trim().is_empty() {
                add(Malformed, format!("{field} must not be empty"));
            }
        }
        for (field, value) in [("added", &door.added), ("review_by", &door.review_by)] {
            if !is_date(value) {
                add(
                    Malformed,
                    format!("{field} {value:?} is not a date shaped YYYY-MM-DD"),
                );
            }
        }
        for message in z4_problems(door) {
            add(Malformed, message);
        }

        const DUE: &str = "remove this entry and the thing it permits";
        match &door.removal {
            Removal::RfdCommitted { rfd } => match rfds.iter().find(|r| r.meta.number == *rfd) {
                None => add(
                    Malformed,
                    format!("removal names RFD {rfd}, which does not exist"),
                ),
                Some(r) if r.meta.state == State::Committed => {
                    add(Due, format!("RFD {rfd} is committed; {DUE}"))
                }
                Some(_) => {}
            },
            Removal::Date { on } => {
                if !is_date(on) {
                    add(
                        Malformed,
                        format!("removal date {on:?} is not a date shaped YYYY-MM-DD"),
                    );
                } else if today >= on.as_str() {
                    add(Due, format!("removal date {on} has been reached; {DUE}"));
                }
            }
            Removal::Manual { done } => {
                if *done {
                    add(Due, format!("marked done; {DUE}"));
                }
            }
        }

        if is_date(&door.review_by) && is_date(today) && today > door.review_by.as_str() {
            let late = days_between(&door.review_by, today);
            if late >= REVIEW_BY_GRACE_DAYS {
                add(
                    ReviewOverdue,
                    format!(
                        "review_by {} passed {late} days ago, {REVIEW_BY_GRACE_DAYS} or more (RFD 0011, Z7); review it, and renew or remove it",
                        door.review_by
                    ),
                );
            } else {
                add(
                    Warning,
                    format!(
                        "review_by {} has passed; review it, and renew or remove it",
                        door.review_by
                    ),
                );
            }
        }

        if let Some(e) = &door.expires {
            if is_date(&e.on) && is_date(today) {
                let left = days_between(today, &e.on);
                let what = &e.what;
                if left <= EXPIRES_FAIL_DAYS {
                    add(
                        Expiring,
                        format!(
                            "expires.on {} ({what}) is {left} days off, {EXPIRES_FAIL_DAYS} or fewer (RFD 0011, Z7); renew it and move the date forward, or remove the entry",
                            e.on
                        ),
                    );
                } else if left <= EXPIRES_WARN_DAYS {
                    add(
                        Warning,
                        format!(
                            "expires.on {} ({what}) is {left} days off; renew it and move the date forward, or remove the entry",
                            e.on
                        ),
                    );
                }
            }
        }
    }
    findings
}

/// Checks every door. `today` is a trusted `YYYY-MM-DD` string. Every class
/// of finding but [`FindingClass::Warning`] is a problem here.
pub fn check_back_doors(doors: &[BackDoor], rfds: &[Rfd], today: &str) -> DoorReport {
    let mut report = DoorReport::default();
    let path = PathBuf::from(REGISTRY_PATH);
    for f in assess_back_doors(doors, rfds, today) {
        let p = Problem {
            path: path.clone(),
            message: f.message,
        };
        if f.class == FindingClass::Warning {
            report.warnings.push(p);
        } else {
            report.problems.push(p);
        }
    }
    report
}
