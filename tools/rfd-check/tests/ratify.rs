use rfd_check::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn agent(session: &str) -> Agent {
    Agent {
        harness: "h".into(),
        model: "m".into(),
        session: session.into(),
    }
}

fn review(role: &str, session: &str, verdict: Verdict) -> Review {
    Review {
        role: role.into(),
        reviewer: agent(session),
        verdict,
        date: "2026-01-01".into(),
    }
}

fn approval(by: &str, where_: &str, date: &str) -> HumanApproval {
    HumanApproval {
        by: by.into(),
        r#where: where_.into(),
        date: date.into(),
    }
}

fn rfd(state: State, kind: &str, reviews: Vec<Review>, human: Option<HumanApproval>) -> Rfd {
    Rfd {
        dir: PathBuf::from("rfd/0003-a"),
        meta: Meta {
            number: 3,
            title: "A".into(),
            state,
            kind: kind.into(),
            authors: vec![agent("s1")],
            supersedes: vec![],
            superseded_by: None,
            reviews,
            human_approval: human,
            controller_acceptance: None,
            reserve: None,
        },
        body: String::new(),
        text: String::new(),
    }
}

fn kind_rule(roles: &[&str], min: u32, human: bool) -> KindRule {
    KindRule {
        reviewer_roles: roles.iter().map(|r| r.to_string()).collect(),
        min_reviewers: min,
        human_approval: human,
        controller_may_accept: false,
    }
}

fn role(description: &str) -> Role {
    Role {
        description: description.into(),
    }
}

/// Two roles, one kind that needs both and two sessions, one that also needs a human.
fn rules() -> Rules {
    let mut kinds = BTreeMap::new();
    kinds.insert("canon".to_string(), kind_rule(&["alpha", "beta"], 2, false));
    kinds.insert("big".to_string(), kind_rule(&["alpha", "beta"], 2, true));
    let mut roles = BTreeMap::new();
    roles.insert("alpha".to_string(), role("a"));
    roles.insert("beta".to_string(), role("b"));
    Rules { kinds, roles }
}

fn good_reviews() -> Vec<Review> {
    vec![
        review("alpha", "s2", Verdict::Approve),
        review("beta", "s3", Verdict::Approve),
    ]
}

fn readme() -> PathBuf {
    PathBuf::from("rfd/0003-a/README.md")
}

#[test]
fn idea_needs_no_reviews() {
    let r = rfd(State::Idea, "canon", vec![], None);
    assert_eq!(check_ratification(&[r], &rules()), vec![]);
}

#[test]
fn accepted_without_dissenter_is_rejected() {
    // "dissenter" is just a role name here; the rules define it in-test.
    let mut rules = rules();
    rules.roles.insert("dissenter".into(), role("d"));
    rules
        .kinds
        .insert("canon".into(), kind_rule(&["alpha", "dissenter"], 2, false));
    let reviews = vec![
        review("alpha", "s2", Verdict::Approve),
        review("alpha", "s3", Verdict::Approve),
    ];
    let r = rfd(State::Accepted, "canon", reviews, None);
    let problems = check_ratification(&[r], &rules);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, readme());
    assert!(problems[0].message.contains("dissenter"), "{problems:?}");
}

#[test]
fn one_session_in_two_roles_counts_once_toward_the_minimum() {
    let reviews = vec![
        review("alpha", "s2", Verdict::Approve),
        review("beta", "s2", Verdict::Approve),
    ];
    let r = rfd(State::Accepted, "canon", reviews, None);
    let problems = check_ratification(&[r], &rules());
    assert!(
        problems.iter().any(|p| p.message.contains("distinct")),
        "{problems:?}"
    );
    assert!(problems.iter().all(|p| p.path == readme()), "{problems:?}");
}

#[test]
fn one_session_in_two_roles_is_rejected_even_when_the_minimum_is_met() {
    // s2 fills both roles; s3 brings the count of distinct sessions to the
    // minimum, so only the one-session-one-role ruling can catch this.
    let reviews = vec![
        review("alpha", "s2", Verdict::Approve),
        review("beta", "s2", Verdict::Approve),
        review("alpha", "s3", Verdict::Approve),
    ];
    let r = rfd(State::Accepted, "canon", reviews, None);
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, readme());
    assert!(problems[0].message.contains("s2"), "{problems:?}");
    assert!(
        problems[0].message.contains("more than one role"),
        "{problems:?}"
    );
}

#[test]
fn one_session_in_two_roles_is_rejected_on_a_draft() {
    let reviews = vec![
        review("alpha", "s2", Verdict::Approve),
        review("beta", "s2", Verdict::Object),
    ];
    let r = rfd(State::Discussion, "canon", reviews, None);
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].message.contains("more than one role"),
        "{problems:?}"
    );
}

#[test]
fn author_reviewing_own_rfd_is_rejected() {
    // Applies even to a draft.
    let r = rfd(
        State::Discussion,
        "canon",
        vec![review("alpha", "s1", Verdict::Approve)],
        None,
    );
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, readme());
    assert!(problems[0].message.contains("author"), "{problems:?}");
    assert!(problems[0].message.contains("s1"), "{problems:?}");
}

#[test]
fn outstanding_objection_blocks_acceptance() {
    let mut reviews = good_reviews();
    reviews.push(review("beta", "s4", Verdict::Object));
    let r = rfd(State::Committed, "canon", reviews, None);
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].message.contains("objection"), "{problems:?}");

    // An objection on a draft is normal.
    let mut reviews = good_reviews();
    reviews.push(review("beta", "s4", Verdict::Object));
    let r = rfd(State::Discussion, "canon", reviews, None);
    assert_eq!(check_ratification(&[r], &rules()), vec![]);
}

#[test]
fn founding_needs_human_approval() {
    let r = rfd(State::Accepted, "big", good_reviews(), None);
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, readme());
    assert!(
        problems[0].message.contains("human approval"),
        "{problems:?}"
    );

    let ok = rfd(
        State::Accepted,
        "big",
        good_reviews(),
        Some(approval("n", "chat", "2026-01-02")),
    );
    assert_eq!(check_ratification(&[ok], &rules()), vec![]);
}

#[test]
fn human_approval_with_empty_where_is_rejected() {
    let r = rfd(
        State::Accepted,
        "big",
        good_reviews(),
        Some(approval("n", "", "2026-01-02")),
    );
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].message.contains("where"), "{problems:?}");
}

#[test]
fn unknown_kind_is_rejected() {
    let r = rfd(State::Idea, "mystery", vec![], None);
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, readme());
    assert!(problems[0].message.contains("mystery"), "{problems:?}");
}

#[test]
fn unknown_reviewer_role_is_rejected() {
    let r = rfd(
        State::Discussion,
        "canon",
        vec![review("astrologer", "s2", Verdict::Approve)],
        None,
    );
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, readme());
    assert!(problems[0].message.contains("astrologer"), "{problems:?}");
}

#[test]
fn a_new_role_in_data_is_enforced_without_code_change() {
    let mut rules = rules();
    rules
        .roles
        .insert("continuity-editor".into(), role("keeps canon consistent"));
    rules.kinds.insert(
        "canon".into(),
        kind_rule(&["alpha", "beta", "continuity-editor"], 2, false),
    );

    let r = rfd(State::Accepted, "canon", good_reviews(), None);
    let problems = check_ratification(&[r], &rules);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].message.contains("continuity-editor"),
        "{problems:?}"
    );

    let mut reviews = good_reviews();
    reviews.push(review("continuity-editor", "s4", Verdict::Approve));
    let ok = rfd(State::Accepted, "canon", reviews, None);
    assert_eq!(check_ratification(&[ok], &rules), vec![]);
}

#[test]
fn shipped_registry_loads() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registry/ratification.toml");
    let rules = load_rules(&path).expect("shipped registry should load");
    assert!(rules.kinds["founding"].human_approval);
    assert!(rules.kinds["gate"].human_approval);
    // RFD 0034 F1: the key is on for gate, and for nothing else.
    assert!(rules.kinds["gate"].controller_may_accept);
    for (kind, rule) in &rules.kinds {
        assert_eq!(rule.controller_may_accept, kind == "gate", "{kind}");
    }
}

#[test]
fn controller_may_accept_is_for_gate_alone() {
    let text = |kind: &str| {
        format!(
            "[roles.a]\ndescription = \"x\"\n[kinds.{kind}]\nreviewer_roles = [\"a\"]\n\
             min_reviewers = 1\nhuman_approval = true\ncontroller_may_accept = true\n"
        )
    };
    let path = Path::new("registry/ratification.toml");
    assert!(parse_rules(path, &text("gate")).unwrap().kinds["gate"].controller_may_accept);
    let e = parse_rules(path, &text("founding")).unwrap_err();
    assert!(e.message.contains("only gate may"), "{e:?}");
    // Absent reads as false.
    let off = text("gate").replace("controller_may_accept = true\n", "");
    assert!(!parse_rules(path, &off).unwrap().kinds["gate"].controller_may_accept);
}

#[test]
fn load_rules_rejects_bad_files() {
    let dir = std::env::temp_dir().join(format!("rfd-check-ratify-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, text: &str| {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        p
    };

    let p = write("syntax.toml", "this is [not toml");
    let e = load_rules(&p).unwrap_err();
    assert_eq!(e.path, p);

    let p = write(
        "role.toml",
        "[roles.a]\ndescription = \"x\"\n[kinds.k]\nreviewer_roles = [\"ghost\"]\nmin_reviewers = 1\nhuman_approval = false\n",
    );
    let e = load_rules(&p).unwrap_err();
    assert_eq!(e.path, p);
    assert!(e.message.contains("ghost"), "{e:?}");

    let p = write("extra.toml", "[roles.a]\ndescription = \"x\"\nbogus = 1\n");
    let e = load_rules(&p).unwrap_err();
    assert!(e.message.contains("bogus"), "{e:?}");

    let p = write(
        "no-roles.toml",
        "[roles.a]\ndescription = \"x\"\n[kinds.k]\nreviewer_roles = []\nmin_reviewers = 1\nhuman_approval = false\n",
    );
    let e = load_rules(&p).unwrap_err();
    assert_eq!(e.path, p);
    assert!(e.message.contains("\"k\""), "{e:?}");
    assert!(e.message.contains("reviewer role"), "{e:?}");

    let p = write(
        "zero.toml",
        "[roles.a]\ndescription = \"x\"\n[kinds.k]\nreviewer_roles = [\"a\"]\nmin_reviewers = 0\nhuman_approval = false\n",
    );
    let e = load_rules(&p).unwrap_err();
    assert_eq!(e.path, p);
    assert!(e.message.contains("\"k\""), "{e:?}");
    assert!(e.message.contains("min_reviewers"), "{e:?}");

    let p = dir.join("missing.toml");
    assert_eq!(load_rules(&p).unwrap_err().path, p);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn blank_reviewer_session_is_rejected() {
    let r = rfd(
        State::Discussion,
        "canon",
        vec![review("alpha", "", Verdict::Approve)],
        None,
    );
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, readme());
    assert!(problems[0].message.contains("session"), "{problems:?}");
}

#[test]
fn padded_reviewer_session_is_rejected() {
    let r = rfd(
        State::Discussion,
        "canon",
        vec![review("alpha", "s2 ", Verdict::Approve)],
        None,
    );
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, readme());
    assert!(problems[0].message.contains("session"), "{problems:?}");
}

#[test]
fn blank_author_session_is_rejected() {
    let mut r = rfd(State::Idea, "canon", vec![], None);
    r.meta.authors = vec![agent("")];
    let problems = check_ratification(&[r], &rules());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].path, readme());
    assert!(problems[0].message.contains("session"), "{problems:?}");
    assert!(problems[0].message.contains("author"), "{problems:?}");
}

#[test]
fn padded_sessions_do_not_count_as_distinct() {
    let reviews = vec![
        review("alpha", "s2", Verdict::Approve),
        review("beta", "s2 ", Verdict::Approve),
    ];
    let r = rfd(State::Accepted, "canon", reviews, None);
    let problems = check_ratification(&[r], &rules());
    assert!(
        problems.iter().any(|p| p.message.contains("distinct")),
        "{problems:?}"
    );
    assert!(
        problems
            .iter()
            .any(|p| p.message.contains("session") && !p.message.contains("distinct")),
        "{problems:?}"
    );
}

#[test]
fn padded_session_cannot_hide_self_review() {
    let r = rfd(
        State::Discussion,
        "canon",
        vec![review("alpha", "s1 ", Verdict::Approve)],
        None,
    );
    let problems = check_ratification(&[r], &rules());
    assert!(
        problems
            .iter()
            .any(|p| p.message.contains("also an author")),
        "{problems:?}"
    );
}
