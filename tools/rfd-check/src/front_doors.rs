//! Front-door registry: RFD 0022, S3. A front door is not a shortcut, so,
//! unlike a back door, its entry carries no `word` and no removal condition:
//! the accepted `gate` RFD it names admits it, and nothing else does.
//!
//! The shape, which the comment at the top of `registry/front-doors.toml`
//! repeats. Every key is required and no other is allowed:
//!
//! - `[[door]]`: `id`, `what`, `transport` (one of [`TRANSPORTS`]),
//!   `authentication` (`"pass"`, Q3), `setting` and `project_accounts` (the
//!   settings the build prints, compared for equality), `added`
//!   (`YYYY-MM-DD`, the date of the commit that adds it), `rfd` (the number
//!   of the `gate` RFD that admits it), and `[[door.tool]]` tables, possibly
//!   none.
//! - `[[door.tool]]`: `name`, and `arguments`, a list (possibly empty) of
//!   `{ name, type }` in Z4's types, with `values` for `one-of` and
//!   `justification` for `text` as in `back-doors.toml`, and `required`
//!   (default `true`). No terms (Z14 is a back door's).
//!
//! Checked on every `rfd-check` run, as `back-doors.toml` is, so a malformed
//! entry fails `rfd`'s own CI. Malformed: an unknown or missing key; a
//! repeated `id`, or one that is also in `back-doors.toml` (Q3); an empty
//! `what`, `setting` or `project_accounts`; `authentication` not `"pass"`; a
//! transport off the closed list; `added` not a date; an `rfd` that does
//! not exist, is not a `gate` RFD, or whose text does not name the `id` in
//! backticks (Q2, "admits by its `id`"); a tool or argument Z4 would refuse.
//!
//! Also malformed, since rfd #105 (a narrowing, so that `front-doors.toml`
//! can leave his review under RFD 0034 T5 without a tool entering on an
//! unowned edit): an entry whose `rfd` is not `accepted` or `committed`; and
//! a `[[door.tool]]` whose name no `accepted` or `committed` `gate` RFD
//! admits. An RFD admits a tool when its text names, in backticks, both the
//! door's `id` and the tool's name (`say`, `chat`: RFDs 0022 and 0032 do).
//! An RFD accepted in the same pull request counts, since the check reads
//! the head. So an entry may land on its RFD's own pull request only with,
//! or after, the acceptance commit; S1 still checks the state at the build.

use crate::{argument_problems, is_date, ArgumentShape, BackDoor, Problem, Rfd, State, TRANSPORTS};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Where the registry lives, relative to the repository root.
pub const FRONT_REGISTRY_PATH: &str = "registry/front-doors.toml";

/// RFD 0022, Q3: a front door authenticates by pass.
pub const FRONT_AUTHENTICATION: &str = "pass";

fn yes() -> bool {
    true
}

/// One argument of a front door's tool.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrontArgument {
    pub name: String,
    pub r#type: String,
    /// The stated set, for `one-of` only.
    #[serde(default)]
    pub values: Vec<String>,
    /// Why free text is needed, for `text` only.
    #[serde(default)]
    pub justification: Option<String>,
    /// Whether a call must give it. A build may require what the entry
    /// leaves optional, never the reverse (RFD 0022, S1: "a build may be
    /// narrower than its entry").
    #[serde(default = "yes")]
    pub required: bool,
}

/// One tool of a front door.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrontTool {
    pub name: String,
    /// Required, so that "takes no arguments" is stated, as `[]`.
    pub arguments: Vec<FrontArgument>,
}

/// One admitted front door.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrontDoor {
    pub id: String,
    pub what: String,
    pub transport: String,
    pub authentication: String,
    pub setting: String,
    pub project_accounts: String,
    /// `YYYY-MM-DD`.
    pub added: String,
    /// The `gate` RFD that admits it.
    pub rfd: u32,
    #[serde(default)]
    pub tool: Vec<FrontTool>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Registry {
    #[serde(default)]
    door: Vec<FrontDoor>,
}

/// Parses registry text. Fails on unparseable input, unknown keys (`word`,
/// `removal` and the rest of a back door's among them) and missing ones.
pub fn parse_front_doors(text: &str) -> Result<Vec<FrontDoor>, String> {
    toml::from_str::<Registry>(text)
        .map(|r| r.door)
        .map_err(|e| format!("invalid front-door registry: {e}"))
}

/// Reads the registry; problems are reported against `path`. An empty file
/// has no doors; a missing one is a problem, as for `back-doors.toml`.
pub fn load_front_doors(path: &Path) -> Result<Vec<FrontDoor>, Problem> {
    let problem = |message: String| Problem {
        path: path.to_path_buf(),
        message,
    };
    let text =
        fs::read_to_string(path).map_err(|e| problem(format!("cannot read front doors: {e}")))?;
    parse_front_doors(&text).map_err(problem)
}

/// RFD 0022, Q2: an RFD admits a door "by its `id`", so its text names the
/// id in backticks. Without this, an entry could name any accepted gate
/// RFD, one about something else entirely.
pub fn names_door(rfd: &Rfd, id: &str) -> bool {
    rfd.body.contains(&format!("`{id}`"))
}

/// Whether `rfd` can admit a door or tool now: a `gate` RFD that is
/// `accepted` or `committed`.
fn in_force(rfd: &Rfd) -> bool {
    rfd.meta.kind == "gate" && matches!(rfd.meta.state, State::Accepted | State::Committed)
}

/// rfd #105: whether an RFD in force names both the door's `id` and the
/// tool's name in backticks.
pub fn admits_tool(rfds: &[Rfd], id: &str, tool: &str) -> bool {
    rfds.iter()
        .any(|r| in_force(r) && names_door(r, id) && r.body.contains(&format!("`{tool}`")))
}

/// Every way the registry is malformed, against [`FRONT_REGISTRY_PATH`].
/// `back` is the back-door registry, for Q3's "not in both".
pub fn check_front_doors(doors: &[FrontDoor], back: &[BackDoor], rfds: &[Rfd]) -> Vec<Problem> {
    let path = PathBuf::from(FRONT_REGISTRY_PATH);
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    let blank = |s: &str| s.trim().is_empty();
    for door in doors {
        let id = &door.id;
        let mut add = |message: String| {
            problems.push(Problem {
                path: path.clone(),
                message: format!("front door {id:?}: {message}"),
            })
        };
        if blank(id) {
            add("id must not be empty".into());
        }
        if !seen.insert(id.as_str()) {
            add("duplicate id".into());
        }
        if back.iter().any(|b| &b.id == id) {
            add("its id is also in registry/back-doors.toml (RFD 0022, Q3)".into());
        }
        for (field, value) in [
            ("what", &door.what),
            ("setting", &door.setting),
            ("project_accounts", &door.project_accounts),
        ] {
            if blank(value) {
                add(format!("{field} must not be empty"));
            }
        }
        if door.authentication != FRONT_AUTHENTICATION {
            add(format!(
                "authentication must be {FRONT_AUTHENTICATION:?} (RFD 0022, Q3), not {:?}",
                door.authentication
            ));
        }
        if !TRANSPORTS.contains(&door.transport.as_str()) {
            add(format!(
                "transport {:?} is not on the closed list {TRANSPORTS:?} (RFD 0011, Z4)",
                door.transport
            ));
        }
        if !is_date(&door.added) {
            add(format!(
                "added {:?} is not a date shaped YYYY-MM-DD",
                door.added
            ));
        }
        let n = door.rfd;
        match rfds.iter().find(|r| r.meta.number == n) {
            None => add(format!("rfd {n} does not exist")),
            Some(r) if r.meta.kind != "gate" => add(format!(
                "rfd {n} is a {} RFD, not a gate RFD (RFD 0022, S3)",
                r.meta.kind
            )),
            Some(r) if !in_force(r) => add(format!(
                "rfd {n} is {:?}, not accepted or committed, so it admits nothing yet (rfd #105)",
                format!("{:?}", r.meta.state).to_lowercase()
            )),
            Some(_) => {}
        }
        if let Some(r) = rfds.iter().find(|r| r.meta.number == n) {
            if !names_door(r, id) {
                add(format!(
                    "RFD {n}'s text does not name `{id}` (RFD 0022, Q2)"
                ));
            }
        }
        let mut names = BTreeSet::new();
        for tool in &door.tool {
            let t = &tool.name;
            if blank(t) {
                add("a tool's name must not be empty".into());
            } else if !names.insert(t.as_str()) {
                add(format!("tool {t:?}: duplicate name"));
            } else if !admits_tool(rfds, id, t) {
                add(format!(
                    "tool {t:?}: no accepted or committed gate RFD names `{id}` and `{t}` in its text (rfd #105)"
                ));
            }
            for message in argument_problems(
                t,
                tool.arguments.iter().map(|a| ArgumentShape {
                    name: &a.name,
                    r#type: &a.r#type,
                    values: &a.values,
                    justification: a.justification.as_deref(),
                }),
            ) {
                add(message);
            }
        }
    }
    problems
}
