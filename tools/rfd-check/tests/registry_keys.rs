//! The registry keys of RFD 0011, Z4 and Z7: `word`, `transport`, `routes`,
//! tools with typed arguments and their terms, and `expires`; review-by
//! failing thirty days on.

use rfd_check::*;
use std::path::Path;

/// A well-formed tool entry, added after RFD 0011 was accepted. Tests edit
/// it by replacing one line.
const TOOL: &str = r#"
[[door]]
id = "t"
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
where = "Owner record, \"X\"."
when = "2026-12-07"
asked = "May it?"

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
"#;

const TODAY: &str = "2026-12-07";

fn edit(from: &str, to: &str) -> String {
    assert!(TOOL.contains(from), "fixture lacks {from:?}");
    TOOL.replacen(from, to, 1)
}

fn problems_of(text: &str, today: &str) -> Vec<String> {
    let doors = parse_back_doors(text).unwrap_or_else(|e| panic!("{e}"));
    check_back_doors(&doors, &[], today)
        .problems
        .into_iter()
        .map(|p| p.message)
        .collect()
}

fn assert_one(text: &str, needle: &str) {
    let problems = problems_of(text, TODAY);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains(needle), "{problems:?}");
}

fn parse_error(text: &str, needle: &str) {
    let e = parse_back_doors(text).expect_err("should not parse");
    assert!(e.contains(needle), "{e}");
}

#[test]
fn a_full_tool_entry_passes() {
    let doors = parse_back_doors(TOOL).unwrap();
    let report = check_back_doors(&doors, &[], TODAY);
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let d = &doors[0];
    assert_eq!(d.word[0].quote, "Yes.");
    assert_eq!(d.word[0].asked.as_deref(), Some("May it?"));
    assert_eq!(d.tool[1].arguments[1].values, ["words", "reviews"]);
}

#[test]
fn a_tool_entry_needs_word() {
    let text = TOOL.replace(
        "[[door.word]]\nquote = \"Yes.\"\nwhere = \"Owner record, \\\"X\\\".\"\nwhen = \"2026-12-07\"\nasked = \"May it?\"\n",
        "",
    );
    assert_ne!(text, TOOL);
    assert_one(&text, "word is required of every tool entry");
    // Even one added before RFD 0011 was accepted.
    assert_one(
        &text.replace("added = \"2026-12-07\"", "added = \"2026-12-05\""),
        "word is required of every tool entry",
    );
}

#[test]
fn each_quotation_has_quote_where_and_when() {
    assert_one(
        &edit("quote = \"Yes.\"", "quote = \" \""),
        "quote must not be empty",
    );
    assert_one(
        &edit("where = \"Owner record, \\\"X\\\".\"", "where = \"\""),
        "where must not be empty",
    );
    assert_one(
        &edit("when = \"2026-12-07\"", "when = \"Tuesday\""),
        "Tuesday",
    );
    assert_one(&edit("asked = \"May it?\"", "asked = \"\""), "asked");
    parse_error(&edit("when = \"2026-12-07\"\n", ""), "when");
    parse_error(&edit("quote = \"Yes.\"\n", ""), "quote");
    parse_error(&edit("asked = \"May it?\"", "said = \"x\""), "said");
}

#[test]
fn a_process_entry_added_after_acceptance_needs_word() {
    let process = |added: &str, word: &str| {
        format!(
            "[[door]]\nid = \"p\"\nkind = \"process\"\nwhat = \"w\"\nwhy = \"y\"\nadded_by = \"a\"\n\
             added = \"{added}\"\nreview_by = \"2027-03-01\"\nremoval = {{ type = \"manual\", done = false }}\n{word}"
        )
    };
    // Before the day of acceptance: not required.
    assert!(problems_of(&process("2026-12-05", ""), TODAY).is_empty());
    // On the day, and after: required.
    for added in ["2026-12-06", "2026-12-07"] {
        assert_one(
            &process(added, ""),
            "word is required of every entry added on or after 2026-12-06",
        );
    }
    let word = "[[door.word]]\nquote = \"Fine.\"\nwhere = \"There.\"\nwhen = \"2026-12-06\"\n";
    assert!(problems_of(&process("2026-12-06", word), TODAY).is_empty());
}

#[test]
fn a_process_entry_carries_no_tool_keys() {
    let base = "[[door]]\nid = \"p\"\nkind = \"process\"\nwhat = \"w\"\nwhy = \"y\"\nadded_by = \"a\"\n\
                added = \"2026-12-05\"\nreview_by = \"2027-03-01\"\nremoval = { type = \"manual\", done = false }\n";
    assert_one(
        &format!("{base}transport = \"unix-socket\"\n"),
        "transport belongs only to a tool entry",
    );
    assert_one(
        &format!("{base}routes = \"r\"\n"),
        "routes belongs only to a tool entry",
    );
    let tool = "[[door.tool]]\nname = \"x\"\narguments = []\nwho = \"w\"\ninstruction = \"i\"\n\
                records = \"r\"\npair = \"p\"\nreview = \"v\"\n";
    assert_one(
        &format!("{base}{tool}"),
        "tool belongs only to a tool entry",
    );
}

#[test]
fn transport_is_required_and_from_the_closed_list() {
    assert_one(
        &edit("transport = \"unix-socket\"\n", ""),
        "transport is required",
    );
    assert_one(
        &edit("\"unix-socket\"", "\"tcp\""),
        "\"tcp\" is not on the closed list",
    );
}

#[test]
fn routes_are_required() {
    assert_one(
        &edit("routes = \"A login on the machine.\"\n", ""),
        "routes is required",
    );
    assert_one(
        &edit("\"A login on the machine.\"", "\"  \""),
        "routes must not be empty",
    );
}

#[test]
fn a_tool_entry_states_its_tools() {
    let start = TOOL.find("[[door.tool]]").unwrap();
    assert_one(&TOOL[..start], "states its tools");
}

#[test]
fn each_tool_states_its_arguments_and_terms() {
    parse_error(&edit("arguments = []\n", ""), "arguments");
    for (term, value) in [
        ("who", "w"),
        ("instruction", "i"),
        ("records", "r"),
        ("pair", "p"),
        ("review", "v"),
    ] {
        let line = format!("{term} = \"{value}\"\n");
        parse_error(&edit(&line, ""), term);
        let blank = format!("{term} = \"\"\n");
        assert_one(&edit(&line, &blank), &format!("{term} must not be empty"));
    }
}

#[test]
fn tool_and_argument_names_are_unique_and_not_empty() {
    assert_one(
        &edit("name = \"lift\"", "name = \"look\""),
        "tool \"look\": duplicate name",
    );
    assert_one(
        &edit("name = \"look\"", "name = \"\""),
        "a tool's name must not be empty",
    );
    assert_one(
        &edit("{ name = \"note\"", "{ name = \"item\""),
        "argument \"item\": duplicate name",
    );
    assert_one(
        &edit("{ name = \"note\"", "{ name = \"\""),
        "an argument's name must not be empty",
    );
}

#[test]
fn argument_types_come_from_the_closed_list() {
    assert_one(
        &edit("type = \"identifier\"", "type = \"path\""),
        "type \"path\" is not on the closed list",
    );
    for ty in ["identifier", "identifiers", "integer", "issue"] {
        let text = edit("type = \"identifier\"", &format!("type = \"{ty}\""));
        assert!(problems_of(&text, TODAY).is_empty(), "{ty}");
    }
    parse_error(
        &edit(
            "{ name = \"item\", type = \"identifier\" }",
            "{ name = \"item\" }",
        ),
        "type",
    );
}

#[test]
fn one_of_states_its_values_and_only_it_does() {
    assert_one(
        &edit("values = [\"words\", \"reviews\"]", "values = []"),
        "states its values",
    );
    assert_one(
        &edit("values = [\"words\", \"reviews\"]", "values = [\"\"]"),
        "states its values",
    );
    assert_one(
        &edit(
            "type = \"identifier\" }",
            "type = \"identifier\", values = [\"a\"] }",
        ),
        "values belong only to a one-of argument",
    );
}

#[test]
fn text_needs_a_justification_and_only_it_has_one() {
    assert_one(
        &edit(", justification = \"Because.\"", ""),
        "a text argument needs a justification",
    );
    assert_one(
        &edit("justification = \"Because.\"", "justification = \" \""),
        "a text argument needs a justification",
    );
    assert_one(
        &edit(
            "type = \"identifier\" }",
            "type = \"identifier\", justification = \"x\" }",
        ),
        "justification belongs only to a text argument",
    );
}

#[test]
fn expires_is_checked_and_warns_then_fails() {
    // review_by is moved past the dates used here, so that only expiry speaks.
    let with = |on: &str, what: &str| {
        edit(
            "review_by = \"2027-03-01\"\nremoval = { type = \"manual\", done = false }\n",
            &format!("review_by = \"2027-12-01\"\nremoval = {{ type = \"manual\", done = false }}\nexpires = {{ on = \"{on}\", what = \"{what}\" }}\n"),
        )
    };
    let doors = |text: &str| parse_back_doors(text).unwrap();

    assert_one(&with("soon", "the limit"), "expires.on \"soon\"");
    assert_one(&with("2027-06-04", " "), "expires.what must not be empty");
    parse_error(
        &edit("transport", "expires = { on = \"2027-06-04\" }\ntransport"),
        "what",
    );

    let d = doors(&with("2027-06-04", "the limit"));
    // 31 days off: nothing.
    let r = check_back_doors(&d, &[], "2027-05-04");
    assert!(r.problems.is_empty() && r.warnings.is_empty(), "{r:?}");
    // 30 days off: a warning.
    let r = check_back_doors(&d, &[], "2027-05-05");
    assert!(r.problems.is_empty(), "{r:?}");
    assert_eq!(r.warnings.len(), 1, "{r:?}");
    assert!(r.warnings[0].message.contains("the limit"));
    // 8 days off: still a warning.
    let r = check_back_doors(&d, &[], "2027-05-27");
    assert!(r.problems.is_empty() && r.warnings.len() == 1, "{r:?}");
    // 7 days off, and after: a problem.
    for today in ["2027-05-28", "2027-06-04", "2027-07-01"] {
        let r = check_back_doors(&d, &[], today);
        assert_eq!(r.problems.len(), 1, "{today}: {r:?}");
        assert!(r.problems[0].message.contains("expires.on 2027-06-04"));
        assert!(r.warnings.is_empty(), "{today}: {r:?}");
    }
}

#[test]
fn review_by_fails_thirty_days_after() {
    let d = parse_back_doors(TOOL).unwrap();
    // review_by 2027-03-01: warn from the 2nd, fail from the 31st (30 days on).
    let r = check_back_doors(&d, &[], "2027-03-02");
    assert!(r.problems.is_empty() && r.warnings.len() == 1, "{r:?}");
    let r = check_back_doors(&d, &[], "2027-03-30");
    assert!(r.problems.is_empty() && r.warnings.len() == 1, "{r:?}");
    let r = check_back_doors(&d, &[], "2027-03-31");
    assert_eq!(r.problems.len(), 1, "{r:?}");
    assert!(r.problems[0]
        .message
        .contains("review_by 2027-03-01 passed 30 days ago"));
    assert!(r.warnings.is_empty(), "{r:?}");
    // Across a year end.
    let text = edit("review_by = \"2027-03-01\"", "review_by = \"2026-12-15\"");
    let d = parse_back_doors(&text).unwrap();
    assert!(check_back_doors(&d, &[], "2027-01-13").problems.is_empty());
    assert_eq!(check_back_doors(&d, &[], "2027-01-14").problems.len(), 1);
}

/// The one tool entry, as RFD 0011 Z4 asks the pull request that teaches the
/// check its keys to leave it.
#[test]
fn the_milestone_door_quotes_him_and_states_its_tools() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let doors = load_back_doors(&root.join("registry/back-doors.toml")).unwrap();
    let d = doors
        .iter()
        .find(|d| d.id == "milestone-socket-door")
        .unwrap();
    assert_eq!(d.kind, "tool");
    assert_eq!(d.transport.as_deref(), Some("unix-socket"));

    // His reply, whole, and the question put to him, both verbatim from the
    // owner record (whose source wraps lines, so compare with spaces joined).
    assert_eq!(d.word.len(), 1);
    let w = &d.word[0];
    assert_eq!(w.quote, "Yes to both.");
    assert_eq!(w.when, "2026-12-05");
    assert!(w.r#where.contains("Two answers on RFD 0006"));
    let record = std::fs::read_to_string(root.join("docs/2026-12-04-owner-record.md")).unwrap();
    let record = record.split_whitespace().collect::<Vec<_>>().join(" ");
    let section = record
        .split("### Two answers on RFD 0006: the milestone's door and the repositories")
        .nth(1)
        .unwrap();
    let section = section.split("### ").next().unwrap();
    assert!(
        section.contains(&format!("--- {} ---", w.quote)),
        "{section}"
    );
    let asked = w.asked.as_deref().unwrap();
    assert!(section.contains(&format!("\"{asked}\"")), "{asked}");

    // Tools and arguments as the server's main has them (mcp.rs, c604a41).
    let tools: Vec<(&str, Vec<(&str, &str)>)> = d
        .tool
        .iter()
        .map(|t| {
            (
                t.name.as_str(),
                t.arguments
                    .iter()
                    .map(|a| (a.name.as_str(), a.r#type.as_str()))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        tools,
        [("look", vec![]), ("go", vec![("exit", "identifier")])]
    );
    let report = check_back_doors(&doors, &[], "2026-12-06");
    assert!(report.problems.is_empty(), "{:?}", report.problems);

    // No wider than the question: "only your user and root can reach". Not
    // "the user who owns the socket", which would cover whatever account
    // ran the server; and Z9 names who may use each route.
    let routes = d.routes.as_deref().unwrap();
    assert!(
        routes.contains("as the project owner's own user, used by him and by project sessions"),
        "{routes}"
    );
    assert!(
        routes.contains("as the superuser, used by him alone"),
        "{routes}"
    );
    for t in &d.tool {
        assert!(t.who.starts_with("A process of the project owner's own user, which owns the socket, or of the superuser"), "{}", t.who);
    }
    for text in std::iter::once(routes).chain(d.tool.iter().map(|t| t.who.as_str())) {
        assert!(!text.contains("the user who owns the socket"), "{text}");
    }
}
