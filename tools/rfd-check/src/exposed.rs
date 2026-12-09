//! `rfd-check doors --exposed <file> --today <date>`: RFD 0011, Z6 steps 4
//! and 5, and RFD 0022, S1 and S2. `<file>` is what `downdelving doors`
//! prints, at format 1 or format 2.
//!
//! # Format 1
//!
//! TOML, as `doors` printed before format 1: it is already TOML, one table a
//! door with keys in a fixed order, so outputs diff line by line; TOML gives
//! typed lists for methods and arguments without a grammar of our own; and
//! this crate already reads TOML. Comments are allowed. Every key not listed
//! here is an error, so a build cannot print something this check skips.
//!
//! ```toml
//! format = 1                     # required, the integer 1
//!
//! [[door]]                       # one table for each door the build can expose
//! id = "milestone-socket-door"   # required: the id of its registry entry
//! kind = "tool"                  # required: "tool"
//! transport = "unix-socket"      # required: compared with the entry's
//! methods = ["initialize", "notifications/*", "ping", "tools/call", "tools/list"]
//!                                # required: every JSON-RPC method it answers.
//!                                # Each is one of "initialize", "ping",
//!                                # "tools/list", "tools/call", or the literal
//!                                # token "notifications/*": the door accepts
//!                                # MCP's notifications and acts on none. No
//!                                # other name under notifications/ is allowed
//! setting = "..."                # only for a door a setting enables: that
//!                                # setting (RFD 0011, Z5)
//! protocol = "mcp"               # optional, for a reader, not compared:
//! socket = "<data>/door/world.sock"   # protocol, socket, socket_mode,
//! socket_mode = "0600"                # directory_mode, authentication and
//! directory_mode = "0700"             # use_log, each a string
//! authentication = "none"
//! use_log = "<data>/use.log"
//!
//! [[door.tool]]                  # one table for each tool of that door
//! name = "go"
//! arguments = [{ name = "exit", type = "identifier" }]
//!                                # required, [] for none. type is one of
//!                                # "identifier", "identifiers", "integer",
//!                                # "issue", "text", or "one-of" with
//!                                # values = ["...", ...], the values the build
//!                                # accepts (and values only for one-of)
//!
//! [[interface]]                  # one table for each internal interface (Z1)
//! name = "porter"                # "porter" or "courier", the only two (Z1)
//! rfd = 13                       # the number of the RFD that builds it
//! ```
//!
//! Each door's `id` appears once in a file, and each tool's `name` once in
//! its door: a repeated one is not format 1, since a second table under one
//! id or name would state a reach or a tool the entry does not.
//!
//! `tests/data/doors-format-1.toml` is the milestone's door in this format.
//!
//! # Format 2 (RFD 0022, S2)
//!
//! `format = 2`, and format 1 with three additions, which format 1 refuses:
//!
//! - A row may say `kind = "front"`. A front row requires `setting`,
//!   `authentication` and `project_accounts` (K7's setting, 0025), may print
//!   `log` (W21), and does not print `use_log`. A `tool` row prints neither
//!   `log` nor `project_accounts`.
//! - An argument may print `required = false` (absent means `true`).
//! - An `[[interface]]` may print its `setting` (0019 M11). It is not
//!   compared.
//!
//! `tests/data/doors-format-2.toml` is `server`'s F1 output, byte for byte.
//!
//! # What fails
//!
//! Z6 step 4: either registry is malformed (any entry, printed or not, and
//! an `id` in both); the file is neither format; for each printed `tool`
//! row, no `tool` entry in `back-doors.toml` has its `id`, that entry's
//! removal condition is met, its `transport` differs, a method is none of
//! the protocol's fixed methods (`initialize`, `ping`, `tools/list`, the
//! token `notifications/*`) or `tools/call` (Z5), a tool is not in the
//! entry, or an argument is not in the entry, is of another type, has a
//! value the entry does not list, or is optional (a back-door entry
//! requires every argument it lists); an internal interface whose RFD is
//! not accepted or committed.
//!
//! RFD 0022, S1, for each printed `front` row: no entry in
//! `front-doors.toml` has its `id` (a back door's entry does not do, Q3);
//! the entry's `rfd` is not a `gate` RFD in `accepted` or `committed` whose
//! text names the door's `id` in backticks (Q2); its
//! `transport`, `authentication`, `setting` or `project_accounts` differs
//! from the entry's (S1 names the first three; `project_accounts`, which S2
//! prints and S3 holds, is compared like `setting`, a reading of S1 that
//! RFD 0022's pull request states); a method, tool, argument, type or value
//! as for a `tool` row; or an argument is optional where the entry requires
//! it. S1's "the same ... `required`" is read with its "a build may be
//! narrower": only a wider build fails, so a build may require an argument
//! the entry leaves optional.
//!
//! Not failures (step 5, and Z7): a build narrower than its entry, a build
//! that requires an argument the entry leaves optional among them; an entry
//! with no door in the build, even a due one; a review-by date thirty days
//! past, or an `expires` date near (those fail `rfd-check` on `rfd`). `log`
//! and `use_log` are not compared.

use crate::{
    assess_back_doors, check_front_doors, load_all, load_back_doors, load_front_doors, names_door,
    BackDoor, FindingClass, FrontDoor, Problem, Rfd, State, FRONT_REGISTRY_PATH, REGISTRY_PATH,
};
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

/// The protocol's fixed methods, which change nothing, and `tools/call`
/// (RFD 0011, Z5: "`initialize`, `ping`, `tools/list` and its
/// notifications").
///
/// "Its notifications" are MCP's, a defined set, not any name a build puts
/// under the prefix: a build answering a request named, say,
/// `notifications/grant_role` would otherwise pass. Format 1 states them as
/// one literal token, `notifications/*`, meaning "accepts MCP's
/// notifications and acts on none", which is what the milestone's door does
/// (it ignores every message without an id). A list of MCP's notification
/// names was not chosen: it would change with each protocol version this
/// check does not track, and a door that acts on any notification is a
/// further method, for its entry and his word (RFD 0011, Z3 step 5).
pub const ALLOWED_METHODS: &[&str] = &[
    "initialize",
    "ping",
    "tools/list",
    "tools/call",
    "notifications/*",
];

/// The members of Z1's closed class of internal interfaces.
pub const INTERFACES: &[&str] = &["porter", "courier"];

/// A build's `doors` output at format 1 or 2.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exposed {
    pub format: i64,
    #[serde(default)]
    pub door: Vec<ExposedDoor>,
    #[serde(default)]
    pub interface: Vec<ExposedInterface>,
}

/// One door a build can expose.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExposedDoor {
    pub id: String,
    pub kind: String,
    pub transport: String,
    pub methods: Vec<String>,
    #[serde(default)]
    pub tool: Vec<ExposedTool>,
    #[serde(default)]
    pub setting: Option<String>,
    #[serde(default)]
    pub protocol: Option<String>,
    #[serde(default)]
    pub socket: Option<String>,
    #[serde(default)]
    pub socket_mode: Option<String>,
    #[serde(default)]
    pub directory_mode: Option<String>,
    #[serde(default)]
    pub authentication: Option<String>,
    #[serde(default)]
    pub use_log: Option<String>,
    /// Format 2, front rows only: the door's log (W21). Not compared.
    #[serde(default)]
    pub log: Option<String>,
    /// Format 2, front rows only, and required there: K7's setting (RFD
    /// 0022, S2).
    #[serde(default)]
    pub project_accounts: Option<String>,
}

/// One tool of an exposed door.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExposedTool {
    pub name: String,
    pub arguments: Vec<ExposedArgument>,
}

/// One argument of an exposed tool.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExposedArgument {
    pub name: String,
    pub r#type: String,
    #[serde(default)]
    pub values: Vec<String>,
    /// Format 2: `false` for an argument a call may leave out. Absent is
    /// `true`.
    #[serde(default)]
    pub required: Option<bool>,
}

impl ExposedArgument {
    /// Whether a call must give it.
    pub fn is_required(&self) -> bool {
        self.required != Some(false)
    }
}

/// One internal interface (RFD 0011, Z1).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExposedInterface {
    pub name: String,
    pub rfd: u32,
    /// Format 2: the setting that turns it on (0019 M11). Not compared.
    #[serde(default)]
    pub setting: Option<String>,
}

/// Parses `doors` output. Fails unless it is format 1 or format 2, exactly.
pub fn parse_exposed(text: &str) -> Result<Exposed, String> {
    let value: toml::Table = text
        .parse()
        .map_err(|e| format!("doors output is not TOML: {e}"))?;
    let format = match value.get("format") {
        Some(toml::Value::Integer(n @ (1 | 2))) => *n,
        Some(other) => {
            return Err(format!(
                "doors output has unknown format {other}; this check reads formats 1 and 2"
            ))
        }
        None => return Err("doors output has no format; this check reads formats 1 and 2".into()),
    };
    let not = |message: String| format!("doors output is not format {format}: {message}");
    let exposed: Exposed = toml::from_str(text).map_err(|e| not(e.to_string()))?;
    let mut ids = std::collections::BTreeSet::new();
    for door in &exposed.door {
        let d = &door.id;
        if !ids.insert(d.as_str()) {
            return Err(not(format!("door {d:?} is printed more than once")));
        }
        let mut names = std::collections::BTreeSet::new();
        for tool in &door.tool {
            if !names.insert(tool.name.as_str()) {
                return Err(not(format!(
                    "door {d:?}: tool {:?} is printed more than once",
                    tool.name
                )));
            }
        }
        match (format, door.kind.as_str()) {
            (_, "tool") => {
                for (key, present) in [
                    ("log", door.log.is_some()),
                    ("project_accounts", door.project_accounts.is_some()),
                ] {
                    if present {
                        return Err(not(format!(
                            "door {d:?}: {key} belongs only to a front row, at format 2"
                        )));
                    }
                }
            }
            (2, "front") => {
                for (key, present) in [
                    ("setting", door.setting.is_some()),
                    ("authentication", door.authentication.is_some()),
                    ("project_accounts", door.project_accounts.is_some()),
                ] {
                    if !present {
                        return Err(not(format!(
                            "door {d:?}: a front row needs {key} (RFD 0022, S2)"
                        )));
                    }
                }
                if door.use_log.is_some() {
                    return Err(not(format!(
                        "door {d:?}: use_log belongs only to a tool row; a front row prints log"
                    )));
                }
            }
            (1, kind) => return Err(not(format!("door {d:?} has kind {kind:?}, not \"tool\""))),
            (_, kind) => {
                return Err(not(format!(
                    "door {d:?} has kind {kind:?}, not \"tool\" or \"front\""
                )))
            }
        }
        for tool in &door.tool {
            for arg in &tool.arguments {
                if (arg.r#type == "one-of") == arg.values.is_empty() {
                    return Err(not(format!(
                        "door {d:?}, tool {:?}, argument {:?}: values are given for a one-of argument, and only for one",
                        tool.name, arg.name
                    )));
                }
                if format == 1 && arg.required.is_some() {
                    return Err(not(format!(
                        "door {d:?}, tool {:?}, argument {:?}: required is format 2's",
                        tool.name, arg.name
                    )));
                }
            }
        }
    }
    for i in &exposed.interface {
        if !INTERFACES.contains(&i.name.as_str()) {
            return Err(not(format!(
                "interface {:?} is not one of {INTERFACES:?} (RFD 0011, Z1)",
                i.name
            )));
        }
        if format == 1 && i.setting.is_some() {
            return Err(not(format!(
                "interface {:?}: setting is format 2's",
                i.name
            )));
        }
    }
    Ok(exposed)
}

fn method_allowed(m: &str) -> bool {
    ALLOWED_METHODS.contains(&m)
}

/// One argument of an entry, from either registry: a back-door entry
/// requires every argument it lists.
struct EntryArgument<'a> {
    name: &'a str,
    r#type: &'a str,
    values: &'a [String],
    required: bool,
}

/// One tool of an entry, from either registry.
struct EntryTool<'a> {
    name: &'a str,
    arguments: Vec<EntryArgument<'a>>,
}

/// Z5's methods, and each tool and argument against the entry's: the same
/// for a `tool` row and a `front` row.
fn check_reach(door: &ExposedDoor, entry: &[EntryTool<'_>], here: &mut impl FnMut(String)) {
    let d = &door.id;
    for m in &door.methods {
        if !method_allowed(m) {
            here(format!(
                "door {d:?}: method {m:?} is none of the protocol's fixed methods or tools/call (RFD 0011, Z5)"
            ));
        }
    }
    for tool in &door.tool {
        let t = &tool.name;
        let Some(registered) = entry.iter().find(|r| r.name == t) else {
            here(format!("door {d:?}: tool {t:?} is not in the entry"));
            continue;
        };
        for arg in &tool.arguments {
            let a = &arg.name;
            let Some(reg) = registered.arguments.iter().find(|r| r.name == a) else {
                here(format!(
                    "door {d:?}: tool {t:?}: argument {a:?} is not in the entry"
                ));
                continue;
            };
            if reg.r#type != arg.r#type {
                here(format!(
                    "door {d:?}: tool {t:?}: argument {a:?} is of type {:?}; the entry has {:?}",
                    arg.r#type, reg.r#type
                ));
                continue;
            }
            for v in &arg.values {
                if !reg.values.contains(v) {
                    here(format!(
                        "door {d:?}: tool {t:?}: argument {a:?}: value {v:?} is not listed in the entry"
                    ));
                }
            }
            if reg.required && !arg.is_required() {
                here(format!(
                    "door {d:?}: tool {t:?}: argument {a:?} is optional; the entry requires it"
                ));
            }
        }
    }
}

fn state_name(state: State) -> String {
    format!("{state:?}").to_lowercase()
}

/// Compares a build's doors with both registries. Problems about a
/// registry carry its path; the rest carry `exposed_path`.
pub fn check_exposed(
    exposed: &Exposed,
    exposed_path: &Path,
    doors: &[BackDoor],
    front: &[FrontDoor],
    rfds: &[Rfd],
    today: &str,
) -> Vec<Problem> {
    let registry = PathBuf::from(REGISTRY_PATH);
    let mut problems = Vec::new();
    let mut here = |message: String| {
        problems.push(Problem {
            path: exposed_path.to_path_buf(),
            message,
        })
    };
    let findings = assess_back_doors(doors, rfds, today);
    let mut registry_problems: Vec<Problem> = findings
        .iter()
        .filter(|f| f.class == FindingClass::Malformed)
        .map(|f| Problem {
            path: registry.clone(),
            message: f.message.clone(),
        })
        .collect();
    registry_problems.extend(check_front_doors(front, doors, rfds));

    for door in &exposed.door {
        let d = &door.id;
        if door.kind == "front" {
            check_front_row(door, front, rfds, &mut here);
            continue;
        }
        let Some(entry) = doors.iter().find(|e| &e.id == d && e.kind == "tool") else {
            here(format!(
                "door {d:?}: no tool entry in {REGISTRY_PATH} has this id"
            ));
            continue;
        };
        for f in findings
            .iter()
            .filter(|f| &f.id == d && f.class == FindingClass::Due)
        {
            registry_problems.push(Problem {
                path: registry.clone(),
                message: format!("{}; the build still exposes it", f.message),
            });
        }
        if entry.transport.as_deref() != Some(door.transport.as_str()) {
            here(format!(
                "door {d:?}: transport {:?} differs from the entry's {:?}",
                door.transport,
                entry.transport.as_deref().unwrap_or("")
            ));
        }
        let tools: Vec<EntryTool> = entry
            .tool
            .iter()
            .map(|t| EntryTool {
                name: &t.name,
                arguments: t
                    .arguments
                    .iter()
                    .map(|a| EntryArgument {
                        name: &a.name,
                        r#type: &a.r#type,
                        values: &a.values,
                        required: true,
                    })
                    .collect(),
            })
            .collect();
        check_reach(door, &tools, &mut here);
    }

    for i in &exposed.interface {
        let (name, n) = (&i.name, i.rfd);
        match rfds.iter().find(|r| r.meta.number == n) {
            None => here(format!("interface {name:?}: RFD {n} does not exist")),
            Some(r) if matches!(r.meta.state, State::Accepted | State::Committed) => {}
            Some(r) => here(format!(
                "interface {name:?}: RFD {n} is {}, not accepted or committed (RFD 0011, Z6)",
                state_name(r.meta.state)
            )),
        }
    }

    registry_problems.extend(problems);
    registry_problems
}

/// RFD 0022, S1, for one `front` row.
fn check_front_row(
    door: &ExposedDoor,
    front: &[FrontDoor],
    rfds: &[Rfd],
    here: &mut impl FnMut(String),
) {
    let d = &door.id;
    let Some(entry) = front.iter().find(|e| &e.id == d) else {
        here(format!(
            "door {d:?}: no entry in {FRONT_REGISTRY_PATH} has this id (RFD 0022, Q2)"
        ));
        return;
    };
    let n = entry.rfd;
    match rfds.iter().find(|r| r.meta.number == n) {
        None => here(format!("door {d:?}: its entry's RFD {n} does not exist")),
        Some(r) if r.meta.kind != "gate" => here(format!(
            "door {d:?}: its entry's RFD {n} is not a gate RFD (RFD 0022, S1)"
        )),
        Some(r) if !names_door(r, d) => here(format!(
            "door {d:?}: its entry's RFD {n} does not name it (RFD 0022, Q2)"
        )),
        Some(r) if matches!(r.meta.state, State::Accepted | State::Committed) => {}
        Some(r) => here(format!(
            "door {d:?}: its entry's RFD {n} is {}, not accepted or committed (RFD 0022, S1)",
            state_name(r.meta.state)
        )),
    }
    for (key, build, registered) in [
        ("transport", Some(door.transport.as_str()), &entry.transport),
        (
            "authentication",
            door.authentication.as_deref(),
            &entry.authentication,
        ),
        ("setting", door.setting.as_deref(), &entry.setting),
        (
            "project_accounts",
            door.project_accounts.as_deref(),
            &entry.project_accounts,
        ),
    ] {
        if build != Some(registered.as_str()) {
            here(format!(
                "door {d:?}: {key} {:?} differs from the entry's {registered:?}",
                build.unwrap_or("")
            ));
        }
    }
    let tools: Vec<EntryTool> = entry
        .tool
        .iter()
        .map(|t| EntryTool {
            name: &t.name,
            arguments: t
                .arguments
                .iter()
                .map(|a| EntryArgument {
                    name: &a.name,
                    r#type: &a.r#type,
                    values: &a.values,
                    required: a.required,
                })
                .collect(),
        })
        .collect();
    check_reach(door, &tools, here);
}

/// Reads both registries and the RFDs under `root` and the file at
/// `exposed`, and checks them. `Err` only when `exposed` cannot be read;
/// everything else, an unreadable registry and a file that is neither format
/// included, is a problem.
pub fn run_doors(root: &Path, exposed: &Path, today: &str) -> Result<Vec<Problem>, String> {
    let text = fs::read_to_string(exposed)
        .map_err(|e| format!("cannot read {}: {e}", exposed.display()))?;
    let doors = load_back_doors(&root.join(REGISTRY_PATH)).map_err(|mut p| {
        p.path = PathBuf::from(REGISTRY_PATH);
        p
    });
    let front = load_front_doors(&root.join(FRONT_REGISTRY_PATH)).map_err(|mut p| {
        p.path = PathBuf::from(FRONT_REGISTRY_PATH);
        p
    });
    let (doors, front) = match (doors, front) {
        (Ok(doors), Ok(front)) => (doors, front),
        (doors, front) => return Ok(doors.err().into_iter().chain(front.err()).collect()),
    };
    let parsed = match parse_exposed(&text) {
        Ok(parsed) => parsed,
        Err(message) => {
            return Ok(vec![Problem {
                path: exposed.to_path_buf(),
                message,
            }])
        }
    };
    // Only the RFDs' states and kinds are needed here; problems with the
    // RFDs themselves are the repository check's.
    let (rfds, _) = load_all(root);
    Ok(check_exposed(
        &parsed, exposed, &doors, &front, &rfds, today,
    ))
}
