use rfd_check::*;
use std::path::{Path, PathBuf};

fn door(id: &str, removal: Removal) -> BackDoor {
    BackDoor {
        id: id.into(),
        kind: "process".into(),
        what: "a shortcut".into(),
        why: "the project is bootstrapping".into(),
        added_by: "bootstrap plan".into(),
        added: "2026-12-04".into(),
        review_by: "2027-03-04".into(),
        removal,
        word: vec![],
        transport: None,
        routes: None,
        tool: vec![],
        expires: None,
    }
}

fn manual(id: &str) -> BackDoor {
    door(id, Removal::Manual { done: false })
}

fn rfd(number: u32, state: State) -> Rfd {
    Rfd {
        dir: PathBuf::from(format!("rfd/{number:04}-x")),
        meta: Meta {
            number,
            title: "X".into(),
            state,
            kind: "canon".into(),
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

fn messages(problems: &[Problem]) -> Vec<&str> {
    problems.iter().map(|p| p.message.as_str()).collect()
}

fn assert_one_problem(report: &DoorReport, id: &str, needle: &str) {
    assert_eq!(report.problems.len(), 1, "{:?}", messages(&report.problems));
    let p = &report.problems[0];
    assert!(p.message.contains(id), "{}", p.message);
    assert!(p.message.contains(needle), "{}", p.message);
    assert_eq!(p.path, Path::new("registry/back-doors.toml"));
}

#[test]
fn empty_registry_is_fine() {
    let dir = std::env::temp_dir().join(format!("rfd-check-doors-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("back-doors.toml");
    std::fs::write(&path, "").unwrap();
    assert_eq!(load_back_doors(&path).unwrap(), vec![]);
    std::fs::remove_dir_all(&dir).ok();

    let report = check_back_doors(&[], &[], "2026-12-04");
    assert!(report.problems.is_empty() && report.warnings.is_empty());
}

#[test]
fn duplicate_ids_are_rejected() {
    let report = check_back_doors(&[manual("same"), manual("same")], &[], "2026-12-04");
    assert_one_problem(&report, "same", "duplicate");
}

#[test]
fn removal_naming_missing_rfd_is_rejected() {
    let d = door("needs-rfd", Removal::RfdCommitted { rfd: 9 });
    let report = check_back_doors(&[d], &[rfd(1, State::Committed)], "2026-12-04");
    assert_one_problem(&report, "needs-rfd", "RFD 9");
}

#[test]
fn committed_rfd_makes_the_door_due() {
    let d = door("until-nine", Removal::RfdCommitted { rfd: 9 });
    let report = check_back_doors(
        std::slice::from_ref(&d),
        &[rfd(9, State::Committed)],
        "2026-12-04",
    );
    assert_one_problem(
        &report,
        "until-nine",
        "remove this entry and the thing it permits",
    );
    let report = check_back_doors(&[d], &[rfd(9, State::Accepted)], "2026-12-04");
    assert!(report.problems.is_empty());
}

#[test]
fn date_reached_makes_the_door_due() {
    let d = door(
        "until-date",
        Removal::Date {
            on: "2027-01-01".into(),
        },
    );
    let report = check_back_doors(std::slice::from_ref(&d), &[], "2027-01-01");
    assert_one_problem(
        &report,
        "until-date",
        "remove this entry and the thing it permits",
    );
    let report = check_back_doors(&[d], &[], "2026-12-31");
    assert!(report.problems.is_empty());
}

#[test]
fn manual_done_makes_the_door_due() {
    let d = door("hand-done", Removal::Manual { done: true });
    let report = check_back_doors(&[d], &[], "2026-12-04");
    assert_one_problem(
        &report,
        "hand-done",
        "remove this entry and the thing it permits",
    );
}

#[test]
fn past_review_by_is_a_warning_not_a_problem() {
    let report = check_back_doors(&[manual("stale")], &[], "2027-03-05");
    assert!(
        report.problems.is_empty(),
        "{:?}",
        messages(&report.problems)
    );
    assert_eq!(report.warnings.len(), 1);
    assert!(report.warnings[0].message.contains("stale"));
    assert!(report.warnings[0].message.contains("review_by"));
    let report = check_back_doors(&[manual("fresh")], &[], "2027-03-04");
    assert!(report.warnings.is_empty());
}

#[test]
fn malformed_date_is_rejected() {
    let mut d = manual("bad-date");
    d.added = "next spring".into();
    let report = check_back_doors(&[d], &[], "2026-12-04");
    assert_one_problem(&report, "bad-date", "next spring");

    for bad in [
        "2026-13-01",
        "2026-00-10",
        "2026-01-32",
        "2026-1-01",
        "2026-01-0a",
        "2027-02-30",
        "2027-02-29",
        "2100-02-29",
        "2027-04-31",
        "2027-99-99",
    ] {
        let mut d = manual("bad-review");
        d.review_by = bad.into();
        let report = check_back_doors(&[d], &[], "2026-12-04");
        assert_one_problem(&report, "bad-review", bad);
    }

    let d = door("bad-on", Removal::Date { on: "soon".into() });
    let report = check_back_doors(&[d], &[], "2026-12-04");
    assert_one_problem(&report, "bad-on", "soon");
}

#[test]
fn empty_fields_and_unknown_kind_are_rejected() {
    let mut d = manual("blank");
    d.what = String::new();
    d.why = " ".into();
    d.added_by = String::new();
    d.kind = "magic".into();
    let report = check_back_doors(&[d], &[], "2026-12-04");
    assert_eq!(report.problems.len(), 4, "{:?}", messages(&report.problems));
    assert!(report.problems.iter().all(|p| p.message.contains("blank")));
}

#[test]
fn shipped_registry_loads_with_its_entries() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registry/back-doors.toml");
    let doors = load_back_doors(&path).unwrap();
    let ids: Vec<&str> = doors.iter().map(|d| d.id.as_str()).collect();
    // Every registered door is listed here, so adding or removing one is a
    // deliberate change in two places.
    assert_eq!(
        ids,
        [
            "approval-by-convention",
            "interaction-limit-renewal",
            "milestone-socket-door"
        ]
    );
    let report = check_back_doors(&doors, &[], "2026-12-05");
    assert!(
        report.problems.is_empty(),
        "{:?}",
        messages(&report.problems)
    );
    assert!(
        report.warnings.is_empty(),
        "{:?}",
        messages(&report.warnings)
    );
}

#[test]
fn dates_are_real_calendar_days() {
    for good in [
        "2028-02-29",
        "2000-02-29",
        "2027-02-28",
        "2027-04-30",
        "2027-12-31",
    ] {
        assert!(is_date(good), "{good}");
    }
    for bad in [
        "2027-02-30",
        "2027-02-29",
        "1900-02-29",
        "2027-06-31",
        "2027-99-99",
        "2027-00-01",
    ] {
        assert!(!is_date(bad), "{bad}");
    }
}
