//! `rfd-check doors --exposed`: RFD 0011, Z6 steps 4 and 5.

use rfd_check::*;
use std::path::{Path, PathBuf};

const TODAY: &str = "2026-12-07";

/// A registry with one tool entry `d` and one process entry.
const REGISTRY: &str = r#"
[[door]]
id = "d"
kind = "tool"
what = "w"
why = "y"
added_by = "a"
added = "2026-12-07"
review_by = "2027-03-01"
removal = { type = "manual", done = false }
transport = "unix-socket"
routes = "A login on the machine."

[[door.word]]
quote = "Yes."
where = "Owner record."
when = "2026-12-07"

[[door.tool]]
name = "look"
arguments = []
who = "w"
instruction = "i"
records = "r"
pair = "p"
review = "v"

[[door.tool]]
name = "lift"
arguments = [
  { name = "item", type = "identifier" },
  { name = "basis", type = "one-of", values = ["words", "reviews"] },
  { name = "note", type = "text", justification = "Because." },
]
who = "w"
instruction = "i"
records = "r"
pair = "p"
review = "v"

[[door]]
id = "p"
kind = "process"
what = "w"
why = "y"
added_by = "a"
added = "2026-12-04"
review_by = "2027-03-01"
removal = { type = "manual", done = false }
"#;

/// A build exposing `d` exactly as registered.
const EXPOSED: &str = r#"
format = 1

[[door]]
id = "d"
kind = "tool"
transport = "unix-socket"
methods = ["initialize", "notifications/*", "ping", "tools/call", "tools/list"]

[[door.tool]]
name = "look"
arguments = []

[[door.tool]]
name = "lift"
arguments = [
  { name = "item", type = "identifier" },
  { name = "basis", type = "one-of", values = ["words", "reviews"] },
  { name = "note", type = "text" },
]
"#;

fn rfd(number: u32, state: State) -> Rfd {
    Rfd {
        dir: PathBuf::from(format!("rfd/{number:04}-x")),
        meta: Meta {
            number,
            title: "X".into(),
            state,
            kind: "engine".into(),
            authors: vec![],
            supersedes: vec![],
            superseded_by: None,
            reviews: vec![],
            human_approval: None,
            reserve: None,
        },
        body: String::new(),
        text: String::new(),
    }
}

fn check_with(registry: &str, exposed: &str, rfds: &[Rfd], today: &str) -> Vec<String> {
    let doors = parse_back_doors(registry).unwrap_or_else(|e| panic!("{e}"));
    let exposed = parse_exposed(exposed).unwrap_or_else(|e| panic!("{e}"));
    check_exposed(&exposed, Path::new("doors.toml"), &doors, rfds, today)
        .into_iter()
        .map(|p| format!("{}: {}", p.path.display(), p.message))
        .collect()
}

fn check(exposed: &str) -> Vec<String> {
    check_with(REGISTRY, exposed, &[], TODAY)
}

fn edit(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "fixture lacks {from:?}");
    text.replacen(from, to, 1)
}

fn assert_one(problems: &[String], needle: &str) {
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains(needle), "{problems:?}");
}

#[test]
fn a_build_matching_its_entry_passes() {
    assert_eq!(check(EXPOSED), Vec::<String>::new());
}

#[test]
fn the_example_passes_against_the_shipped_registry() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/doors-format-1.toml");
    let problems = run_doors(&root, &example, "2026-12-06").unwrap();
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn format_must_be_known() {
    for text in [
        EXPOSED.replace("format = 1\n", ""),
        EXPOSED.replace("format = 1", "format = 2"),
        EXPOSED.replace("format = 1", "format = \"1\""),
    ] {
        let e = parse_exposed(&text).expect_err("should not parse");
        assert!(e.contains("format"), "{e}");
    }
    // What `doors` prints today, on server's main at c604a41: no format.
    let today = "[[door]]\nid = \"milestone-socket-door\"\nkind = \"tool\"\nprotocol = \"mcp\"\n\
                 transport = \"unix-socket\"\nsocket = \"<data>/door/world.sock\"\nsocket_mode = \"0600\"\n\
                 directory_mode = \"0700\"\nauthentication = \"none\"\ntools = [\"go\", \"look\"]\n\
                 use_log = \"<data>/use.log\"\n";
    let e = parse_exposed(today).expect_err("format 0 is unknown");
    assert!(e.contains("format"), "{e}");
}

#[test]
fn format_1_is_exact() {
    for (from, to, needle) in [
        ("kind = \"tool\"", "kind = \"tool\"\nport = \"80\"", "port"),
        ("methods = [", "methodz = [", "methodz"),
        ("kind = \"tool\"", "kind = \"process\"", "kind"),
        (
            "name = \"look\"\narguments = []",
            "name = \"look\"",
            "arguments",
        ),
        (
            "{ name = \"item\", type = \"identifier\" }",
            "{ name = \"item\" }",
            "type",
        ),
        (
            "{ name = \"basis\", type = \"one-of\", values = [\"words\", \"reviews\"] }",
            "{ name = \"basis\", type = \"one-of\" }",
            "values",
        ),
        (
            "{ name = \"item\", type = \"identifier\" }",
            "{ name = \"item\", type = \"identifier\", values = [\"x\"] }",
            "values",
        ),
    ] {
        let e = parse_exposed(&edit(EXPOSED, from, to)).expect_err(to);
        assert!(e.contains(needle), "{to}: {e}");
    }
    // Information for a reader, and the setting of Z5, are allowed.
    let text = edit(
        EXPOSED,
        "kind = \"tool\"",
        "kind = \"tool\"\nprotocol = \"mcp\"\nsocket = \"s\"\nsocket_mode = \"0600\"\n\
         directory_mode = \"0700\"\nauthentication = \"none\"\nuse_log = \"u\"\nsetting = \"door.enabled\"",
    );
    assert_eq!(check(&text), Vec::<String>::new());
}

#[test]
fn a_malformed_registry_fails() {
    // Even an entry the build does not expose.
    let registry = edit(
        REGISTRY,
        "id = \"p\"\nkind = \"process\"\nwhat = \"w\"",
        "id = \"p\"\nkind = \"process\"\nwhat = \"\"",
    );
    let problems = check_with(&registry, EXPOSED, &[], TODAY);
    assert_one(
        &problems,
        "registry/back-doors.toml: back door \"p\": what must not be empty",
    );
    // A tool entry lacking Z4's keys.
    let registry = edit(REGISTRY, "transport = \"unix-socket\"\n", "");
    let problems = check_with(&registry, EXPOSED, &[], TODAY);
    assert!(
        problems.iter().any(|p| p.contains("transport is required")),
        "{problems:?}"
    );
}

#[test]
fn a_door_with_no_tool_entry_fails() {
    assert_one(
        &check(&edit(EXPOSED, "id = \"d\"", "id = \"e\"")),
        "door \"e\": no tool entry",
    );
    // A process entry is not a tool entry.
    let problems = check(&edit(EXPOSED, "id = \"d\"", "id = \"p\""));
    assert!(
        problems
            .iter()
            .any(|p| p.contains("door \"p\": no tool entry")),
        "{problems:?}"
    );
}

#[test]
fn a_door_whose_removal_condition_is_met_fails() {
    let registry = edit(
        REGISTRY,
        "removal = { type = \"manual\", done = false }",
        "removal = { type = \"manual\", done = true }",
    );
    assert_one(&check_with(&registry, EXPOSED, &[], TODAY), "marked done");
    let registry = edit(
        REGISTRY,
        "removal = { type = \"manual\", done = false }",
        "removal = { type = \"date\", on = \"2026-12-07\" }",
    );
    assert_one(
        &check_with(&registry, EXPOSED, &[], TODAY),
        "removal date 2026-12-07 has been reached",
    );
    let registry = edit(
        REGISTRY,
        "removal = { type = \"manual\", done = false }",
        "removal = { type = \"rfd-committed\", rfd = 12 }",
    );
    assert_one(
        &check_with(&registry, EXPOSED, &[rfd(12, State::Committed)], TODAY),
        "RFD 12 is committed",
    );
}

#[test]
fn transport_must_match() {
    // Unknown to the closed list, so it cannot be the entry's.
    assert_one(
        &check(&edit(
            EXPOSED,
            "transport = \"unix-socket\"",
            "transport = \"tcp\"",
        )),
        "transport \"tcp\"",
    );
}

#[test]
fn methods_must_be_the_fixed_ones_or_tools_call() {
    for bad in [
        "resources/read",
        "notification/x",
        // Only the literal token stands for MCP's notifications; no other
        // name under the prefix is a fixed method.
        "notifications/grant_role",
        "notifications/../admin/exec",
        "notifications/initialized",
        "notifications/",
        "notifications/**",
    ] {
        assert_one(
            &check(&edit(
                EXPOSED,
                "\"ping\",",
                &format!("\"ping\", \"{bad}\","),
            )),
            &format!("method {bad:?}"),
        );
    }
    // Fewer is narrower.
    assert_eq!(
        check(&edit(EXPOSED, "\"notifications/*\", \"ping\", ", "")),
        Vec::<String>::new()
    );
}

#[test]
fn a_door_or_tool_printed_twice_is_not_format_1() {
    let door = &EXPOSED[EXPOSED.find("[[door]]").unwrap()..];
    let e = parse_exposed(&format!("{EXPOSED}\n{door}")).expect_err("repeated door");
    assert!(e.contains("door \"d\" is printed more than once"), "{e}");
    let tool = "\n[[door.tool]]\nname = \"look\"\narguments = []\n";
    let e = parse_exposed(&format!("{EXPOSED}{tool}")).expect_err("repeated tool");
    assert!(e.contains("tool \"look\" is printed more than once"), "{e}");
    // The same tool name in two different doors is fine.
    let other = door.replace("id = \"d\"", "id = \"e\"");
    assert!(parse_exposed(&format!("{EXPOSED}\n{other}")).is_ok());
}

#[test]
fn a_tool_must_be_in_the_entry() {
    let text = format!("{EXPOSED}\n[[door.tool]]\nname = \"fly\"\narguments = []\n");
    assert_one(&check(&text), "tool \"fly\" is not in the entry");
}

#[test]
fn arguments_must_be_in_the_entry_with_its_type_and_values() {
    assert_one(
        &check(&edit(
            EXPOSED,
            "name = \"look\"\narguments = []",
            "name = \"look\"\narguments = [{ name = \"far\", type = \"integer\" }]",
        )),
        "argument \"far\" is not in the entry",
    );
    assert_one(
        &check(&edit(
            EXPOSED,
            "{ name = \"item\", type = \"identifier\" }",
            "{ name = \"item\", type = \"identifiers\" }",
        )),
        "argument \"item\" is of type \"identifiers\"",
    );
    assert_one(
        &check(&edit(
            EXPOSED,
            "values = [\"words\", \"reviews\"]",
            "values = [\"words\", \"hunch\"]",
        )),
        "value \"hunch\"",
    );
}

#[test]
fn a_build_narrower_than_its_entry_passes() {
    // Z6 step 5: fewer tools, fewer arguments, fewer values.
    let start = EXPOSED.find("[[door.tool]]\nname = \"lift\"").unwrap();
    assert_eq!(check(&EXPOSED[..start]), Vec::<String>::new());
    let text = edit(EXPOSED, "  { name = \"note\", type = \"text\" },\n", "");
    let text = edit(
        &text,
        "values = [\"words\", \"reviews\"]",
        "values = [\"words\"]",
    );
    assert_eq!(check(&text), Vec::<String>::new());
}

#[test]
fn an_entry_with_no_door_passes_even_when_due() {
    // Z6 step 5: the code is removed before the entry.
    let registry = edit(
        REGISTRY,
        "removal = { type = \"manual\", done = false }",
        "removal = { type = \"manual\", done = true }",
    );
    assert_eq!(
        check_with(&registry, "format = 1\n", &[], TODAY),
        Vec::<String>::new()
    );
}

#[test]
fn review_by_and_expiry_are_not_failures_here() {
    // Z7: review-by fails on rfd, not in Z6's job; expiry is not among
    // Z6's failures either.
    let registry = edit(
        REGISTRY,
        "review_by = \"2027-03-01\"\nremoval = { type = \"manual\", done = false }\ntransport",
        "review_by = \"2026-01-01\"\nremoval = { type = \"manual\", done = false }\nexpires = { on = \"2026-12-08\", what = \"x\" }\ntransport",
    );
    let doors = parse_back_doors(&registry).unwrap();
    assert_eq!(check_back_doors(&doors, &[], TODAY).problems.len(), 2);
    assert_eq!(
        check_with(&registry, EXPOSED, &[], TODAY),
        Vec::<String>::new()
    );
}

#[test]
fn an_internal_interface_needs_its_rfd_accepted_or_committed() {
    let with =
        |name: &str, n: u32| format!("{EXPOSED}\n[[interface]]\nname = \"{name}\"\nrfd = {n}\n");
    let rfds = [
        rfd(13, State::Idea),
        rfd(14, State::Accepted),
        rfd(15, State::Committed),
        rfd(16, State::Discussion),
    ];
    assert_eq!(
        check_with(REGISTRY, &with("porter", 14), &rfds, TODAY),
        Vec::<String>::new()
    );
    assert_eq!(
        check_with(REGISTRY, &with("courier", 15), &rfds, TODAY),
        Vec::<String>::new()
    );
    assert_one(
        &check_with(REGISTRY, &with("porter", 13), &rfds, TODAY),
        "interface \"porter\": RFD 13 is idea",
    );
    assert_one(
        &check_with(REGISTRY, &with("courier", 16), &rfds, TODAY),
        "RFD 16 is discussion",
    );
    assert_one(
        &check_with(REGISTRY, &with("porter", 99), &rfds, TODAY),
        "RFD 99 does not exist",
    );
    // Z1: the class has two members and no others.
    let e = parse_exposed(&with("butler", 14)).expect_err("not format 1");
    assert!(e.contains("butler"), "{e}");
}
