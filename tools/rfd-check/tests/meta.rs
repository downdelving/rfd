use rfd_check::*;
use std::path::Path;

/// Wraps `extra` lines in a valid front matter block (minimal required fields).
fn doc(extra_state: &str, extra: &str) -> String {
    format!(
        "+++\nnumber = 7\ntitle = \"T\"\nstate = \"{extra_state}\"\nkind = \"process\"\n\
         authors = [{{harness=\"claude-code\", model=\"m\", session=\"s1\"}}]\n{extra}+++\nBody\n"
    )
}

#[test]
fn parses_minimal() {
    let t = "+++\nnumber = 7\ntitle = \"T\"\nstate = \"idea\"\nkind = \"process\"\n\
             authors = [{harness=\"claude-code\", model=\"m\", session=\"s1\"}]\n+++\nBody\n";
    let (m, body) = parse_rfd(Path::new("x"), t).unwrap();
    assert_eq!(m.number, 7);
    assert_eq!(m.state, State::Idea);
    assert!(m.reviews.is_empty());
    assert!(m.supersedes.is_empty());
    assert_eq!(m.superseded_by, None);
    assert_eq!(m.human_approval, None);
    assert_eq!(m.authors.len(), 1);
    assert_eq!(body, "Body\n");
}

#[test]
fn missing_closing_delimiter_is_a_problem_naming_the_file() {
    let e = parse_rfd(Path::new("rfd/0007-x/README.md"), "+++\nnumber = 7\n").unwrap_err();
    assert_eq!(e.path, Path::new("rfd/0007-x/README.md"));
    assert!(e.message.contains("closing +++"));
}

#[test]
fn bad_toml_is_a_problem_not_a_panic() {
    assert!(parse_rfd(Path::new("x"), "+++\nnumber = = 7\n+++\n").is_err());
}

#[test]
fn unknown_state_is_rejected() {
    assert!(parse_rfd(Path::new("x"), &doc("ratified", "")).is_err());
}

#[test]
fn unknown_field_is_rejected() {
    assert!(parse_rfd(Path::new("x"), &doc("idea", "approved = true\n")).is_err());
}

#[test]
fn empty_authors_is_rejected() {
    let t = "+++\nnumber = 7\ntitle = \"T\"\nstate = \"idea\"\nkind = \"process\"\nauthors = []\n+++\nBody\n";
    let e = parse_rfd(Path::new("x"), t).unwrap_err();
    assert!(e.message.contains("author"));
}

#[test]
fn text_before_first_delimiter_is_a_problem() {
    let e = parse_rfd(Path::new("x"), "hello\n+++\n+++\n").unwrap_err();
    assert!(e.message.contains("must start with +++"));
}

#[test]
fn empty_body_is_fine_and_reviews_parse() {
    let t = "+++\nnumber = 7\ntitle = \"T\"\nstate = \"discussion\"\nkind = \"process\"\n\
             authors = [{harness=\"h\", model=\"m\", session=\"s\"}]\n\
             reviews = [{role=\"r\", reviewer={harness=\"h\", model=\"m\", session=\"s2\"}, verdict=\"object\", date=\"2026-12-04\"}]\n\
             [human_approval]\nby = \"b\"\nwhere = \"w\"\ndate = \"2026-12-04\"\n+++\n";
    let (m, body) = parse_rfd(Path::new("x"), t).unwrap();
    assert_eq!(body, "");
    assert_eq!(m.reviews[0].verdict, Verdict::Object);
    assert_eq!(m.human_approval.unwrap().r#where, "w");
}

#[test]
fn controller_acceptance_parses_and_takes_no_other_key() {
    // RFD 0034 D3.3's table.
    let table = "[controller_acceptance]\nby = \"controller\"\nsession = \"c1\"\n\
                 where = \"link, on the text as at commit abc1234\"\ndate = \"2026-12-15\"\n";
    let (m, _) = parse_rfd(Path::new("x"), &doc("accepted", table)).unwrap();
    let c = m.controller_acceptance.unwrap();
    assert_eq!(c.by, "controller");
    assert_eq!(c.session, "c1");
    assert_eq!(m.human_approval, None);

    let extra = table.to_string() + "commit = \"abc1234\"\n";
    assert!(parse_rfd(Path::new("x"), &doc("accepted", &extra)).is_err());
    let missing = table.replace("session = \"c1\"\n", "");
    assert!(parse_rfd(Path::new("x"), &doc("accepted", &missing)).is_err());
}
