//! `rfd-check doors --exposed <file> --today <date>`: RFD 0011, Z6 steps 4
//! and 5. `<file>` is what `downdelving doors` prints, at format 1.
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
//! # What fails
//!
//! Z6 step 4, and nothing else: the registry is malformed (any entry, printed
//! or not); the file is not format 1; for each printed door, no `tool` entry
//! has its `id`, that entry's removal condition is met, its `transport`
//! differs, a method is none of the protocol's fixed methods (`initialize`,
//! `ping`, `tools/list`, the token `notifications/*`) or `tools/call` (Z5), a tool
//! is not in the entry, or an argument is not in the entry, is of another
//! type, or has a value the entry does not list; an internal interface whose
//! RFD is not accepted or committed.
//!
//! Not failures (step 5, and Z7): a build narrower than its entry; an entry
//! with no door in the build, even a due one; a review-by date thirty days
//! past, or an `expires` date near (those fail `rfd-check` on `rfd`).

use crate::{
    assess_back_doors, load_all, load_back_doors, BackDoor, FindingClass, Problem, Rfd, State,
    REGISTRY_PATH,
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

/// A build's `doors` output at format 1.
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
}

/// One internal interface (RFD 0011, Z1).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExposedInterface {
    pub name: String,
    pub rfd: u32,
}

/// Parses `doors` output. Fails unless it is format 1, exactly.
pub fn parse_exposed(text: &str) -> Result<Exposed, String> {
    let value: toml::Table = text
        .parse()
        .map_err(|e| format!("doors output is not TOML: {e}"))?;
    match value.get("format") {
        Some(toml::Value::Integer(1)) => {}
        Some(other) => {
            return Err(format!(
                "doors output has unknown format {other}; this check reads format 1"
            ))
        }
        None => return Err("doors output has no format; this check reads format 1".into()),
    }
    let exposed: Exposed =
        toml::from_str(text).map_err(|e| format!("doors output is not format 1: {e}"))?;
    let mut ids = std::collections::BTreeSet::new();
    for door in &exposed.door {
        if !ids.insert(door.id.as_str()) {
            return Err(format!(
                "doors output is not format 1: door {:?} is printed more than once",
                door.id
            ));
        }
        let mut names = std::collections::BTreeSet::new();
        for tool in &door.tool {
            if !names.insert(tool.name.as_str()) {
                return Err(format!(
                    "doors output is not format 1: door {:?}: tool {:?} is printed more than once",
                    door.id, tool.name
                ));
            }
        }
        if door.kind != "tool" {
            return Err(format!(
                "doors output is not format 1: door {:?} has kind {:?}, not \"tool\"",
                door.id, door.kind
            ));
        }
        for tool in &door.tool {
            for arg in &tool.arguments {
                if (arg.r#type == "one-of") == arg.values.is_empty() {
                    return Err(format!(
                        "doors output is not format 1: door {:?}, tool {:?}, argument {:?}: values are given for a one-of argument, and only for one",
                        door.id, tool.name, arg.name
                    ));
                }
            }
        }
    }
    for i in &exposed.interface {
        if !INTERFACES.contains(&i.name.as_str()) {
            return Err(format!(
                "doors output is not format 1: interface {:?} is not one of {INTERFACES:?} (RFD 0011, Z1)",
                i.name
            ));
        }
    }
    Ok(exposed)
}

fn method_allowed(m: &str) -> bool {
    ALLOWED_METHODS.contains(&m)
}

/// Compares a build's doors with the registry. Problems about the registry
/// carry [`REGISTRY_PATH`]; the rest carry `exposed_path`.
pub fn check_exposed(
    exposed: &Exposed,
    exposed_path: &Path,
    doors: &[BackDoor],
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

    for door in &exposed.door {
        let d = &door.id;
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
        for m in &door.methods {
            if !method_allowed(m) {
                here(format!(
                    "door {d:?}: method {m:?} is none of the protocol's fixed methods or tools/call (RFD 0011, Z5)"
                ));
            }
        }
        for tool in &door.tool {
            let t = &tool.name;
            let Some(registered) = entry.tool.iter().find(|r| &r.name == t) else {
                here(format!("door {d:?}: tool {t:?} is not in the entry"));
                continue;
            };
            for arg in &tool.arguments {
                let a = &arg.name;
                let Some(reg) = registered.arguments.iter().find(|r| &r.name == a) else {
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
            }
        }
    }

    for i in &exposed.interface {
        let (name, n) = (&i.name, i.rfd);
        match rfds.iter().find(|r| r.meta.number == n) {
            None => here(format!("interface {name:?}: RFD {n} does not exist")),
            Some(r) if matches!(r.meta.state, State::Accepted | State::Committed) => {}
            Some(r) => here(format!(
                "interface {name:?}: RFD {n} is {}, not accepted or committed (RFD 0011, Z6)",
                format!("{:?}", r.meta.state).to_lowercase()
            )),
        }
    }

    registry_problems.extend(problems);
    registry_problems
}

/// Reads the registry and the RFDs under `root` and the file at `exposed`,
/// and checks them. `Err` only when `exposed` cannot be read; everything
/// else, an unreadable registry and a file that is not format 1 included, is
/// a problem.
pub fn run_doors(root: &Path, exposed: &Path, today: &str) -> Result<Vec<Problem>, String> {
    let text = fs::read_to_string(exposed)
        .map_err(|e| format!("cannot read {}: {e}", exposed.display()))?;
    let doors = match load_back_doors(&root.join(REGISTRY_PATH)) {
        Ok(doors) => doors,
        Err(mut p) => {
            p.path = PathBuf::from(REGISTRY_PATH);
            return Ok(vec![p]);
        }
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
    // Only the RFDs' states are needed here; problems with the RFDs
    // themselves are the repository check's.
    let (rfds, _) = load_all(root);
    Ok(check_exposed(&parsed, exposed, &doors, &rfds, today))
}
