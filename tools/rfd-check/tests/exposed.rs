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
            controller_acceptance: None,
            reserve: None,
        },
        body: String::new(),
        text: String::new(),
    }
}

fn check_full(
    registry: &str,
    front: &str,
    exposed: &str,
    rfds: &[Rfd],
    today: &str,
) -> Vec<String> {
    let doors = parse_back_doors(registry).unwrap_or_else(|e| panic!("{e}"));
    let front = parse_front_doors(front).unwrap_or_else(|e| panic!("{e}"));
    let exposed = parse_exposed(exposed).unwrap_or_else(|e| panic!("{e}"));
    check_exposed(
        &exposed,
        Path::new("doors.toml"),
        &doors,
        &front,
        rfds,
        today,
    )
    .into_iter()
    .map(|p| format!("{}: {}", p.path.display(), p.message))
    .collect()
}

/// Back-door checks, with an empty front-door registry.
fn check_with(registry: &str, exposed: &str, rfds: &[Rfd], today: &str) -> Vec<String> {
    check_full(registry, "", exposed, rfds, today)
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
        EXPOSED.replace("format = 1", "format = 3"),
        EXPOSED.replace("format = 1", "format = 0"),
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

// ---------------------------------------------------------------------------
// Format 2 and the front-door registry: RFD 0022, S1 to S3, and S8.1's tests.
// ---------------------------------------------------------------------------

fn gate(number: u32, state: State) -> Rfd {
    let mut r = rfd(number, state);
    r.meta.kind = "gate".into();
    r.body = "It admits `f`, `f2` and `d`, with `look`, `attach`, `go`, `ask` and `say`.".into();
    r
}

/// A front-door registry with one entry `f`, admitted by RFD 22. Its `ask`
/// tool has a `one-of` argument, which the shipped entry lacks.
const FRONT: &str = r#"
[[door]]
id = "f"
what = "A front door."
transport = "unix-socket"
authentication = "pass"
setting = "[mcp] door = true"
project_accounts = "[project_accounts] on = true"
added = "2026-12-09"
rfd = 22

[[door.tool]]
name = "look"
arguments = []

[[door.tool]]
name = "attach"
arguments = [{ name = "character", type = "identifier", required = false }]

[[door.tool]]
name = "go"
arguments = [{ name = "exit", type = "identifier" }]

[[door.tool]]
name = "ask"
arguments = [{ name = "mood", type = "one-of", values = ["calm", "cross"] }]
"#;

/// A build at format 2 exposing back door `d` and front door `f`, each
/// exactly as registered.
const EXPOSED_2: &str = r#"
format = 2

[[door]]
id = "d"
kind = "tool"
transport = "unix-socket"
use_log = "<data>/use.log"
methods = ["initialize", "notifications/*", "ping", "tools/call", "tools/list"]

[[door.tool]]
name = "look"
arguments = []

[[door]]
id = "f"
kind = "front"
protocol = "mcp"
transport = "unix-socket"
socket = "<data>/mcp/mcp.sock"
socket_mode = "0600"
directory_mode = "0700"
authentication = "pass"
setting = "[mcp] door = true"
project_accounts = "[project_accounts] on = true"
log = "<data>/door.log"
methods = ["initialize", "notifications/*", "ping", "tools/call", "tools/list"]

[[door.tool]]
name = "look"
arguments = []

[[door.tool]]
name = "attach"
arguments = [{ name = "character", type = "identifier", required = false }]

[[door.tool]]
name = "go"
arguments = [{ name = "exit", type = "identifier" }]

[[door.tool]]
name = "ask"
arguments = [{ name = "mood", type = "one-of", values = ["calm", "cross"] }]

[[interface]]
name = "porter"
rfd = 19
setting = "[porter] interface = true"
"#;

fn rfds_with_22(state: State) -> Vec<Rfd> {
    vec![gate(19, State::Accepted), gate(22, state)]
}

fn check_2(front: &str, exposed: &str, state_of_22: State) -> Vec<String> {
    check_full(REGISTRY, front, exposed, &rfds_with_22(state_of_22), TODAY)
}

/// The front door `f`'s section of [`EXPOSED_2`], from its `[[door]]` on.
fn front_row(text: &str) -> &str {
    let start = text.find("[[door]]\nid = \"f\"").expect("front row");
    &text[start..]
}

#[test]
fn format_2_admitted_front_row_passes() {
    assert_eq!(
        check_2(FRONT, EXPOSED_2, State::Accepted),
        Vec::<String>::new()
    );
    assert_eq!(
        check_2(FRONT, EXPOSED_2, State::Committed),
        Vec::<String>::new()
    );
}

/// S8.1: the fixture, `server`'s F1 output byte for byte, passes against the
/// shipped registries with RFD 22 accepted, and parses at format 2: run
/// 48196253898's "TOML parse error at line 44, column 57", on `attach`'s
/// `required = false`, is gone.
#[test]
fn the_format_2_fixture_passes_with_rfd_22_accepted() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../..");
    let fixture = std::fs::read_to_string(manifest.join("tests/data/doors-format-2.toml")).unwrap();
    let exposed = parse_exposed(&fixture).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(exposed.format, 2);
    let back = load_back_doors(&root.join(REGISTRY_PATH)).unwrap();
    let front = load_front_doors(&root.join(FRONT_REGISTRY_PATH)).unwrap();
    let (mut rfds, _) = load_all(&root);
    for state in [State::Accepted, State::Committed] {
        for r in rfds.iter_mut().filter(|r| r.meta.number == 22) {
            r.meta.state = state;
        }
        let problems = check_exposed(
            &exposed,
            Path::new("doors.toml"),
            &back,
            &front,
            &rfds,
            "2026-12-09",
        );
        assert!(problems.is_empty(), "{problems:?}");
    }
}

/// Before acceptance, a live run against this tree fails, and
/// only on RFD 22's state. Once 22 is accepted or committed it passes.
#[test]
fn the_fixture_against_this_tree_fails_only_while_rfd_22_is_not_accepted() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../..");
    let fixture = manifest.join("tests/data/doors-format-2.toml");
    let problems = run_doors(&root, &fixture, "2026-12-09").unwrap();
    let (rfds, _) = load_all(&root);
    let state = rfds
        .iter()
        .find(|r| r.meta.number == 22)
        .unwrap()
        .meta
        .state;
    if matches!(state, State::Accepted | State::Committed) {
        assert!(problems.is_empty(), "{problems:?}");
    } else {
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0]
                .message
                .contains("door \"mcp-front-door\": its entry's RFD 22 is "),
            "{problems:?}"
        );
    }
}

#[test]
fn an_unadmitted_front_row_fails_by_name() {
    let text = edit(EXPOSED_2, "id = \"f\"", "id = \"g\"");
    let problems = check_2(FRONT, &text, State::Accepted);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("door \"g\": no entry in registry/front-doors.toml has this id"),
        "{problems:?}"
    );
    // A back door's id does not admit a front row (Q3).
    let text = edit(EXPOSED_2, "id = \"f\"", "id = \"d\"");
    let text = text.replacen(
        "[[door]]\nid = \"d\"\nkind = \"tool\"",
        "[[door]]\nid = \"x\"\nkind = \"tool\"",
        1,
    );
    let problems = check_2(FRONT, &text, State::Accepted);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("door \"d\": no entry in registry/front-doors.toml")),
        "{problems:?}"
    );
    // Nor a front entry a tool row (Q3: no back door passes as a front one,
    // and no front entry admits a back door).
    let text = edit(EXPOSED_2, "id = \"d\"", "id = \"f2\"");
    let front = FRONT.replace("id = \"f\"", "id = \"f2\"");
    let problems = check_2(&front, &text, State::Accepted);
    assert!(
        problems
            .iter()
            .any(|p| p.contains("door \"f2\": no tool entry")),
        "{problems:?}"
    );
}

#[test]
fn a_front_row_fails_while_its_rfd_is_not_accepted_or_committed() {
    for (state, word) in [
        (State::Discussion, "discussion"),
        (State::Idea, "idea"),
        (State::Abandoned, "abandoned"),
        (State::Superseded, "superseded"),
    ] {
        // Since rfd #105 the registry is malformed too: its rfd admits
        // nothing yet.
        let problems = check_2(FRONT, EXPOSED_2, state);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(
            problems[0].contains(&format!(
                "registry/front-doors.toml: front door \"f\": rfd 22 is \"{word}\", not accepted or committed"
            )),
            "{problems:?}"
        );
        assert!(
            problems[1].contains(&format!(
                "doors.toml: door \"f\": its entry's RFD 22 is {word}, not accepted or committed (RFD 0022, S1)"
            )),
            "{problems:?}"
        );
    }
    // Not a gate RFD: the registry is malformed, and the door not admitted.
    let rfds = vec![gate(19, State::Accepted), rfd(22, State::Accepted)];
    let problems = check_full(REGISTRY, FRONT, EXPOSED_2, &rfds, TODAY);
    assert!(
        problems.iter().any(|p| p.contains(
            "registry/front-doors.toml: front door \"f\": rfd 22 is a engine RFD, not a gate RFD"
        )),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains("door \"f\": its entry's RFD 22 is not a gate RFD")),
        "{problems:?}"
    );
}

#[test]
fn a_wider_argument_fails_by_name() {
    // A new argument.
    let problems = check_2(
        FRONT,
        &edit(
            EXPOSED_2,
            "name = \"look\"\narguments = []\n\n[[door.tool]]\nname = \"attach\"",
            "name = \"look\"\narguments = [{ name = \"far\", type = \"integer\" }]\n\n[[door.tool]]\nname = \"attach\"",
        ),
        State::Accepted,
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("door \"f\": tool \"look\": argument \"far\" is not in the entry"),
        "{problems:?}"
    );
    // Optional where the entry requires it.
    let problems = check_2(
        FRONT,
        &edit(
            EXPOSED_2,
            "{ name = \"exit\", type = \"identifier\" }",
            "{ name = \"exit\", type = \"identifier\", required = false }",
        ),
        State::Accepted,
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains(
            "door \"f\": tool \"go\": argument \"exit\" is optional; the entry requires it"
        ),
        "{problems:?}"
    );
    // A one-of value added.
    let problems = check_2(
        FRONT,
        &edit(
            EXPOSED_2,
            "values = [\"calm\", \"cross\"]",
            "values = [\"calm\", \"cross\", \"crowned\"]",
        ),
        State::Accepted,
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("door \"f\": tool \"ask\": argument \"mood\": value \"crowned\" is not listed in the entry"),
        "{problems:?}"
    );
    // Another type.
    let problems = check_2(
        FRONT,
        &edit(
            EXPOSED_2,
            "{ name = \"exit\", type = \"identifier\" }",
            "{ name = \"exit\", type = \"text\" }",
        ),
        State::Accepted,
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("argument \"exit\" is of type \"text\""),
        "{problems:?}"
    );
    // A new tool.
    let text = EXPOSED_2.replacen(
        "\n[[interface]]",
        "\n[[door.tool]]\nname = \"grant\"\narguments = []\n\n[[interface]]",
        1,
    );
    let problems = check_2(FRONT, &text, State::Accepted);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("door \"f\": tool \"grant\" is not in the entry"),
        "{problems:?}"
    );
    // A method beyond Z5's fixed ones and tools/call.
    let text = front_row(EXPOSED_2).replacen("\"ping\",", "\"ping\", \"resources/read\",", 1);
    let text = EXPOSED_2.replace(front_row(EXPOSED_2), &text);
    let problems = check_2(FRONT, &text, State::Accepted);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains("door \"f\": method \"resources/read\""),
        "{problems:?}"
    );
}

#[test]
fn a_narrower_front_row_passes() {
    // S1, step 5: fewer tools, fewer values; and a build that requires an
    // argument the entry leaves optional.
    let text = edit(
        EXPOSED_2,
        "{ name = \"character\", type = \"identifier\", required = false }",
        "{ name = \"character\", type = \"identifier\" }",
    );
    let text = edit(
        &text,
        "values = [\"calm\", \"cross\"]",
        "values = [\"calm\"]",
    );
    let text = edit(&text, "[[door.tool]]\nname = \"go\"\narguments = [{ name = \"exit\", type = \"identifier\" }]\n\n", "");
    let text = edit(
        &text,
        "{ name = \"character\", type = \"identifier\" }",
        "{ name = \"character\", type = \"identifier\", required = true }",
    );
    assert_eq!(check_2(FRONT, &text, State::Accepted), Vec::<String>::new());
}

#[test]
fn a_front_row_must_equal_its_entry_in_setting_transport_authentication_and_project_accounts() {
    for (from, to, needle) in [
        (
            "authentication = \"pass\"",
            "authentication = \"none\"",
            "door \"f\": authentication \"none\" differs from the entry's \"pass\"",
        ),
        (
            "setting = \"[mcp] door = true\"",
            "setting = \"[mcp] door = maybe\"",
            "door \"f\": setting \"[mcp] door = maybe\" differs from the entry's \"[mcp] door = true\"",
        ),
        (
            "project_accounts = \"[project_accounts] on = true\"",
            "project_accounts = \"[project_accounts] on = sometimes\"",
            "door \"f\": project_accounts \"[project_accounts] on = sometimes\" differs from the entry's",
        ),
    ] {
        let problems = check_2(FRONT, &edit(EXPOSED_2, from, to), State::Accepted);
        assert_eq!(problems.len(), 1, "{to}: {problems:?}");
        assert!(problems[0].contains(needle), "{to}: {problems:?}");
    }
    // Transport: the tool row's comes first in the text, so edit the front row.
    let row = front_row(EXPOSED_2);
    let text = EXPOSED_2.replace(
        row,
        &row.replacen("transport = \"unix-socket\"", "transport = \"tcp\"", 1),
    );
    let problems = check_2(FRONT, &text, State::Accepted);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0]
            .contains("door \"f\": transport \"tcp\" differs from the entry's \"unix-socket\""),
        "{problems:?}"
    );
}

#[test]
fn an_id_in_both_registries_fails() {
    let front = FRONT.replace("id = \"f\"", "id = \"d\"");
    let text = edit(EXPOSED_2, "id = \"f\"", "id = \"d2\"");
    let problems = check_2(&front, &text, State::Accepted);
    assert!(
        problems.iter().any(|p| p.contains(
            "registry/front-doors.toml: front door \"d\": its id is also in registry/back-doors.toml"
        )),
        "{problems:?}"
    );
}

#[test]
fn a_malformed_front_registry_fails_even_for_an_unprinted_entry() {
    let front = edit(
        FRONT,
        "authentication = \"pass\"",
        "authentication = \"none\"",
    );
    let problems = check_2(&front, "format = 2\n", State::Accepted);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].contains(
            "registry/front-doors.toml: front door \"f\": authentication must be \"pass\""
        ),
        "{problems:?}"
    );
}

#[test]
fn format_2_is_exact() {
    // A front row needs setting, authentication and project_accounts (S2).
    for key in ["setting = ", "authentication = ", "project_accounts = "] {
        let row = front_row(EXPOSED_2);
        let line = row.lines().find(|l| l.starts_with(key)).unwrap();
        let text = EXPOSED_2.replace(row, &row.replacen(&format!("{line}\n"), "", 1));
        let e = parse_exposed(&text).expect_err(key);
        assert!(
            e.contains("not format 2") && e.contains(key.trim_end_matches(" = ")),
            "{key}: {e}"
        );
    }
    // log on front rows only, use_log and project_accounts as S2 places them.
    let row = front_row(EXPOSED_2);
    let text = EXPOSED_2.replace(row, &row.replacen("log = ", "use_log = ", 1));
    let e = parse_exposed(&text).expect_err("use_log on a front row");
    assert!(e.contains("use_log"), "{e}");
    let text = edit(
        EXPOSED_2,
        "use_log = \"<data>/use.log\"",
        "log = \"<data>/use.log\"",
    );
    let e = parse_exposed(&text).expect_err("log on a tool row");
    assert!(e.contains("log"), "{e}");
    let text = edit(
        EXPOSED_2,
        "use_log = \"<data>/use.log\"",
        "project_accounts = \"x\"",
    );
    let e = parse_exposed(&text).expect_err("project_accounts on a tool row");
    assert!(e.contains("project_accounts"), "{e}");
    // No other kind, and no unknown key.
    let e =
        parse_exposed(&edit(EXPOSED_2, "kind = \"front\"", "kind = \"side\"")).expect_err("kind");
    assert!(e.contains("kind \"side\""), "{e}");
    let e = parse_exposed(&edit(
        EXPOSED_2,
        "kind = \"front\"",
        "kind = \"front\"\nword = \"yes\"",
    ))
    .expect_err("word");
    assert!(e.contains("word"), "{e}");
    let e = parse_exposed(&edit(EXPOSED_2, "required = false", "required = \"no\""))
        .expect_err("required");
    assert!(e.contains("not format 2"), "{e}");
}

#[test]
fn format_1_carries_no_format_2_key() {
    let one = EXPOSED_2.replacen("format = 2", "format = 1", 1);
    let e = parse_exposed(&one).expect_err("front row at format 1");
    assert!(e.contains("not format 1"), "{e}");
    // `required`, an interface's setting and `log` are format 2's.
    for (from, to, needle) in [
        (
            "{ name = \"item\", type = \"identifier\" }",
            "{ name = \"item\", type = \"identifier\", required = false }",
            "required",
        ),
        ("kind = \"tool\"", "kind = \"tool\"\nlog = \"l\"", "log"),
    ] {
        let e = parse_exposed(&edit(EXPOSED, from, to)).expect_err(to);
        assert!(
            e.contains("not format 1") && e.contains(needle),
            "{to}: {e}"
        );
    }
    let text = format!("{EXPOSED}\n[[interface]]\nname = \"porter\"\nrfd = 19\nsetting = \"s\"\n");
    let e = parse_exposed(&text).expect_err("interface setting at format 1");
    assert!(e.contains("not format 1") && e.contains("setting"), "{e}");
}

#[test]
fn a_tool_row_argument_may_not_be_optional() {
    // A back-door entry states no `required`; every argument it lists is
    // required, so an optional one in the build is wider.
    let text = EXPOSED.replacen("format = 1", "format = 2", 1);
    let text = edit(
        &text,
        "{ name = \"item\", type = \"identifier\" }",
        "{ name = \"item\", type = \"identifier\", required = false }",
    );
    assert_one(
        &check(&text),
        "door \"d\": tool \"lift\": argument \"item\" is optional; the entry requires it",
    );
}

#[test]
fn an_interface_may_print_its_setting_at_format_2() {
    let problems = check_2(FRONT, EXPOSED_2, State::Accepted);
    assert_eq!(problems, Vec::<String>::new());
    let text = edit(EXPOSED_2, "rfd = 19", "rfd = 22");
    assert_eq!(
        check_2(FRONT, &text, State::Discussion).len(),
        3,
        "the interface and the front row both name RFD 22, and the registry entry's rfd is not in force (rfd #105)"
    );
}

/// Q2, "admits by its `id`": an entry naming an accepted gate RFD whose text
/// does not name the door does not admit it (review of #87, issue 1).
#[test]
fn an_entry_whose_rfd_does_not_name_its_id_fails() {
    let front = FRONT.replace("rfd = 22", "rfd = 19");
    let mut rfds = rfds_with_22(State::Accepted);
    rfds[0].body = "The porter.".into();
    let problems = check_full(REGISTRY, &front, EXPOSED_2, &rfds, TODAY);
    assert!(
        problems.iter().any(|p| p.contains(
            "registry/front-doors.toml: front door \"f\": RFD 19's text does not name `f`"
        )),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.contains("door \"f\": its entry's RFD 19 does not name it")),
        "{problems:?}"
    );
}
