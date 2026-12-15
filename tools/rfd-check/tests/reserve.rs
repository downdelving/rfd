//! RFD 0017's T1 and T2, and RFD 0014's N6 lines.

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

fn kind_rule(human: bool) -> KindRule {
    KindRule {
        reviewer_roles: vec!["alpha".into()],
        min_reviewers: 1,
        human_approval: human,
        controller_may_accept: false,
    }
}

/// As the shipped registry: founding and gate need the owner, process does not.
fn rules() -> Rules {
    let kinds = BTreeMap::from([
        ("founding".to_string(), kind_rule(true)),
        ("gate".to_string(), kind_rule(true)),
        ("process".to_string(), kind_rule(false)),
    ]);
    let roles = BTreeMap::from([(
        "alpha".to_string(),
        Role {
            description: "a".into(),
        },
    )]);
    Rules { kinds, roles }
}

/// Front matter text for `meta`, so that every change to it changes the file.
fn render(meta: &Meta, body: &str) -> String {
    let state = format!("{:?}", meta.state).to_lowercase();
    let mut t = format!(
        "+++\nnumber = {}\ntitle = {:?}\nstate = \"{state}\"\nkind = {:?}\n",
        meta.number, meta.title, meta.kind
    );
    if let Some(r) = meta.reserve {
        t += &format!("reserve = {r}\n");
    }
    if !meta.supersedes.is_empty() {
        t += &format!("supersedes = {:?}\n", meta.supersedes);
    }
    if let Some(by) = meta.superseded_by {
        t += &format!("superseded_by = {by}\n");
    }
    t += "authors = [{ harness = \"h\", model = \"m\", session = \"s1\" }]\n";
    for r in &meta.reviews {
        t += &format!(
            "[[reviews]]\nrole = {:?}\nverdict = \"approve\"\ndate = {:?}\nreviewer = {{ harness = \"h\", model = \"m\", session = {:?} }}\n",
            r.role, r.date, r.reviewer.session
        );
    }
    if let Some(h) = &meta.human_approval {
        t += &format!(
            "[human_approval]\nby = {:?}\nwhere = {:?}\ndate = {:?}\n",
            h.by, h.r#where, h.date
        );
    }
    if let Some(c) = &meta.controller_acceptance {
        t += &format!(
            "[controller_acceptance]\nby = {:?}\nsession = {:?}\nwhere = {:?}\ndate = {:?}\n",
            c.by, c.session, c.r#where, c.date
        );
    }
    t + "+++\n" + body
}

fn rfd(number: u32, kind: &str, state: State, reserve: Option<bool>) -> Rfd {
    let meta = Meta {
        number,
        title: "T".into(),
        state,
        kind: kind.into(),
        authors: vec![agent("s1")],
        supersedes: vec![],
        superseded_by: None,
        reviews: vec![Review {
            role: "alpha".into(),
            reviewer: agent("s2"),
            verdict: Verdict::Approve,
            date: "2026-01-01".into(),
        }],
        human_approval: None,
        controller_acceptance: None,
        reserve,
    };
    let text = render(&meta, "Body\n");
    Rfd {
        dir: PathBuf::from(format!("rfd/{number:04}-x")),
        meta,
        body: "Body\n".into(),
        text,
    }
}

/// Re-renders the text after the test edits `meta`.
fn edited(mut r: Rfd, edit: impl FnOnce(&mut Meta)) -> Rfd {
    edit(&mut r.meta);
    r.text = render(&r.meta, &r.body);
    r
}

fn approved(r: Rfd) -> Rfd {
    edited(r, |m| {
        m.human_approval = Some(HumanApproval {
            by: "owner".into(),
            r#where: "pull request comment".into(),
            date: "2026-01-02".into(),
        })
    })
}

fn base(rfds: &[&Rfd]) -> Base {
    Base {
        rfds: rfds
            .iter()
            .map(|r| {
                (
                    r.meta.number,
                    BaseRfd {
                        meta: r.meta.clone(),
                        text: r.text.clone(),
                    },
                )
            })
            .collect(),
        approvals: Some(vec![]),
        given: true,
        ..Base::default()
    }
}

fn line(rfd: u32) -> ApprovalLine {
    ApprovalLine {
        rfd,
        commit: "abc1234".into(),
    }
}

/// The approval-line problems for `head` against `base`, without and with a
/// line for each number in `lines`.
fn lines_needed(head: &[Rfd], base: &Base, lines: &[u32]) -> (Vec<Problem>, Vec<Problem>) {
    let added: Vec<_> = lines.iter().map(|&n| line(n)).collect();
    (
        check_approval_lines(head, base, &[], &rules()),
        check_approval_lines(head, base, &added, &rules()),
    )
}

fn assert_needs_line(head: &[Rfd], base: &Base, n: u32, why: &str) {
    let (without, with) = lines_needed(head, base, &[n]);
    assert_eq!(without.len(), 1, "{without:?}");
    assert!(without[0].message.contains(why), "{without:?}");
    assert!(
        without[0].message.contains(&format!("naming RFD {n} ")),
        "{without:?}"
    );
    assert_eq!(with, vec![], "a line for RFD {n} should satisfy it");
}

// T1: the marking.

#[test]
fn founding_or_gate_with_reserve_false_fails() {
    for kind in ALWAYS_MARKED {
        let r = rfd(1, kind, State::Idea, Some(false));
        let p = check_marking(&[r], None);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].message.contains("always marked"), "{p:?}");
        assert_eq!(p[0].path, PathBuf::from("rfd/0001-x/README.md"));
    }
    let r = rfd(1, "gate", State::Idea, Some(true));
    assert_eq!(check_marking(&[r], None), vec![]);
}

#[test]
fn new_process_rfd_without_the_field_fails() {
    let r = rfd(2, "process", State::Idea, None);
    let p = check_marking(std::slice::from_ref(&r), Some(&base(&[])));
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].message.contains("must state reserve"), "{p:?}");

    for reserve in [true, false] {
        let r = rfd(2, "process", State::Idea, Some(reserve));
        assert_eq!(check_marking(&[r], Some(&base(&[]))), vec![]);
    }
    // Founding and gate are marked whatever the field says, so need not state it.
    let r = rfd(2, "founding", State::Idea, None);
    assert_eq!(check_marking(&[r], Some(&base(&[]))), vec![]);
}

#[test]
fn existing_process_rfd_without_the_field_passes_unmarked() {
    let r = rfd(2, "process", State::Accepted, None);
    assert_eq!(
        check_marking(std::slice::from_ref(&r), Some(&base(&[&r]))),
        vec![]
    );
    assert!(needs_approval(std::slice::from_ref(&r), &Base::default(), &rules()).is_empty());
    assert_eq!(check_ratification(&[r], &rules()), vec![]);
}

// T2.6 and N6: acceptance.

#[test]
fn marked_process_rfd_accepted_needs_human_approval_and_a_line() {
    let draft = rfd(3, "process", State::Discussion, Some(true));
    let accepted = edited(draft.clone(), |m| m.state = State::Accepted);
    let p = check_ratification(std::slice::from_ref(&accepted), &rules());
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].message.contains("human approval"), "{p:?}");
    assert!(p[0].message.contains("reserve = true"), "{p:?}");

    let accepted = approved(accepted);
    assert_eq!(
        check_ratification(std::slice::from_ref(&accepted), &rules()),
        vec![]
    );
    assert_needs_line(&[accepted], &base(&[&draft]), 3, "set to accepted");
}

#[test]
fn unmarked_process_rfd_accepted_needs_neither() {
    let draft = rfd(3, "process", State::Discussion, Some(false));
    let accepted = edited(draft.clone(), |m| m.state = State::Accepted);
    assert_eq!(
        check_ratification(std::slice::from_ref(&accepted), &rules()),
        vec![]
    );
    let (without, _) = lines_needed(&[accepted], &base(&[&draft]), &[]);
    assert_eq!(without, vec![]);
}

#[test]
fn a_line_for_another_rfd_or_already_in_the_base_does_not_count() {
    let draft = rfd(3, "gate", State::Discussion, None);
    let accepted = approved(edited(draft.clone(), |m| m.state = State::Accepted));
    let (_, wrong) = lines_needed(std::slice::from_ref(&accepted), &base(&[&draft]), &[4]);
    assert_eq!(wrong.len(), 1, "{wrong:?}");

    let mut old = base(&[&draft]);
    old.approvals = Some(vec![line(3)]);
    let p = check_approval_lines(std::slice::from_ref(&accepted), &old, &[line(3)], &rules());
    assert_eq!(p.len(), 1, "a line already on the base is not added: {p:?}");
    let p = check_approval_lines(
        std::slice::from_ref(&accepted),
        &old,
        &[line(3), line(3)],
        &rules(),
    );
    assert_eq!(p, vec![]);

    // An unreadable base file: no head line counts as added.
    old.approvals = None;
    let p = check_approval_lines(&[accepted], &old, &[line(3)], &rules());
    assert_eq!(p.len(), 1, "{p:?}");
}

#[test]
fn adding_human_approval_to_a_draft_needing_it_needs_a_line() {
    let draft = rfd(3, "founding", State::Discussion, None);
    assert_needs_line(
        &[approved(draft.clone())],
        &base(&[&draft]),
        3,
        "[human_approval]",
    );
}

// T2.3: unmarking.

#[test]
fn unmarking_by_change_needs_a_line() {
    let old = rfd(4, "process", State::Idea, Some(true));
    let new = edited(old.clone(), |m| m.reserve = Some(false));
    assert_needs_line(&[new], &base(&[&old]), 4, "reserve = true");
}

#[test]
fn unmarking_by_removal_needs_a_line() {
    let old = rfd(4, "process", State::Discussion, Some(true));
    let new = edited(old.clone(), |m| m.reserve = None);
    assert_needs_line(
        std::slice::from_ref(&new),
        &base(&[&old]),
        4,
        "reserve = true",
    );
    // Removal is not a way out of T1 either: it was present on the base.
    assert_eq!(check_marking(&[new], Some(&base(&[&old]))), vec![]);
}

#[test]
fn lowering_the_kind_needs_a_line() {
    let old = rfd(5, "gate", State::Idea, None);
    let new = edited(old.clone(), |m| m.kind = "process".into());
    assert_needs_line(&[new], &base(&[&old]), 5, "kind changes");

    // Still marked at the head: the kind change alone takes nothing away.
    let new = edited(old.clone(), |m| {
        m.kind = "process".into();
        m.reserve = Some(true);
    });
    let (without, _) = lines_needed(&[new], &base(&[&old]), &[]);
    assert_eq!(without, vec![]);
}

#[test]
fn stricter_of_base_and_head_keeps_the_need_for_approval() {
    // Lowered on the branch and accepted in one go: the base still marks it.
    let old = rfd(5, "gate", State::Discussion, None);
    let new = edited(old.clone(), |m| {
        m.kind = "process".into();
        m.reserve = Some(false);
        m.state = State::Accepted;
    });
    let needs = needs_approval(std::slice::from_ref(&new), &base(&[&old]), &rules());
    assert!(needs[&5].contains("at the base"), "{needs:?}");
    let p = check_ratification_at(&[new], &rules(), &base(&[&old]));
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].message.contains("human approval"), "{p:?}");
}

// T2.4: leaving.

#[test]
fn abandoning_a_marked_rfd_needs_a_line() {
    for state in [State::Idea, State::Discussion, State::Accepted] {
        let old = rfd(6, "process", state, Some(true));
        let new = edited(old.clone(), |m| m.state = State::Abandoned);
        assert_needs_line(&[new], &base(&[&old]), 6, "abandoned");
    }
    // An unmarked one leaves freely, unless the file is frozen.
    let old = rfd(6, "process", State::Idea, Some(false));
    let new = edited(old.clone(), |m| m.state = State::Abandoned);
    assert_eq!(lines_needed(&[new], &base(&[&old]), &[]).0, vec![]);
}

#[test]
fn setting_superseded_by_on_a_marked_rfd_needs_a_line() {
    let old = rfd(7, "process", State::Committed, Some(true));
    let new = edited(old.clone(), |m| {
        m.state = State::Superseded;
        m.superseded_by = Some(9);
    });
    assert_needs_line(&[new], &base(&[&old]), 7, "superseded_by");
}

#[test]
fn editing_an_accepted_marked_rfd_needs_a_line() {
    let old = rfd(8, "process", State::Accepted, Some(true));
    let mut new = old.clone();
    new.text = old.text.replace("Body", "Changed body");
    assert_needs_line(&[new], &base(&[&old]), 8, "changes the file");

    // So does a change only to the front matter's formatting.
    let mut new = old.clone();
    new.text = old.text.replace("+++\nnumber", "+++\n# a comment\nnumber");
    assert_needs_line(&[new], &base(&[&old]), 8, "changes the file");

    // An unmarked accepted process RFD is not held by this rule.
    let old = rfd(8, "process", State::Accepted, None);
    let mut new = old.clone();
    new.text = old.text.replace("Body", "Changed body");
    assert_eq!(lines_needed(&[new], &base(&[&old]), &[]).0, vec![]);
}

#[test]
fn the_lone_move_to_committed_needs_no_line() {
    let old = approved(rfd(8, "gate", State::Accepted, None));
    let new = edited(old.clone(), |m| m.state = State::Committed);
    assert_eq!(
        lines_needed(std::slice::from_ref(&new), &base(&[&old]), &[]).0,
        vec![]
    );

    // The same move with anything else does.
    let mut more = new.clone();
    more.text = new.text.replace("Body", "Body, amended");
    assert_needs_line(&[more], &base(&[&old]), 8, "changes the file");
}

#[test]
fn a_lone_move_to_superseded_needs_a_line() {
    // Only the state changes, from accepted: the "moves to" reason alone
    // would catch it, as well as the frozen file.
    let old = rfd(8, "process", State::Accepted, Some(true));
    let new = edited(old.clone(), |m| m.state = State::Superseded);
    assert_needs_line(
        std::slice::from_ref(&new),
        &base(&[&old]),
        8,
        "moves to abandoned or superseded",
    );
    // From a state whose file is not frozen, it is the only reason.
    let old = rfd(8, "process", State::Discussion, Some(true));
    let new = edited(old.clone(), |m| m.state = State::Superseded);
    assert_needs_line(
        &[new],
        &base(&[&old]),
        8,
        "it moves to abandoned or superseded (RFD 0017 T2.4)",
    );
}

#[test]
fn a_front_matter_edit_beside_the_move_to_committed_needs_a_line() {
    let old = approved(rfd(8, "gate", State::Accepted, None));
    let new = edited(old.clone(), |m| {
        m.state = State::Committed;
        m.title = "Retitled".into();
    });
    assert_needs_line(&[new], &base(&[&old]), 8, "changes the file");
}

#[test]
fn reordered_lines_are_not_added() {
    let draft = rfd(3, "gate", State::Discussion, None);
    let accepted = approved(edited(draft.clone(), |m| m.state = State::Accepted));
    let mut old = base(&[&draft]);
    old.approvals = Some(vec![line(1), line(3)]);
    let p = check_approval_lines(&[accepted], &old, &[line(3), line(1)], &rules());
    assert_eq!(p.len(), 1, "{p:?}");
}

#[test]
fn a_kind_the_base_registry_marks_still_needs_approval() {
    // The head's registry drops `human_approval` for "process"; the base's
    // still has it (RFD 0002 proposal 4).
    let mut strict = rules();
    strict.kinds.get_mut("process").unwrap().human_approval = true;
    let old_rfd = approved(rfd(4, "process", State::Accepted, None));
    let mut new = old_rfd.clone();
    new.text = old_rfd.text.replace("Body", "Changed body");
    let mut old = base(&[&old_rfd]);
    assert_eq!(lines_needed(&[new.clone()], &old, &[]).0, vec![]);

    old.rules = Some(strict);
    assert_needs_line(&[new.clone()], &old, 4, "changes the file");
    let needs = needs_approval(&[new], &old, &rules());
    assert!(needs[&4].contains("registry marks kind"), "{needs:?}");
}

#[test]
fn an_unreadable_base_registry_makes_every_kind_need_approval() {
    let draft = rfd(4, "process", State::Discussion, Some(false));
    let accepted = edited(draft.clone(), |m| m.state = State::Accepted);
    let mut old = base(&[&draft]);
    assert_eq!(
        lines_needed(std::slice::from_ref(&accepted), &old, &[]).0,
        vec![]
    );

    old.rules_unreadable = true;
    let needs = needs_approval(std::slice::from_ref(&accepted), &old, &rules());
    assert!(needs[&4].contains("could not be read"), "{needs:?}");
    let p = check_ratification_at(std::slice::from_ref(&accepted), &rules(), &old);
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].message.contains("human approval"), "{p:?}");
    assert_needs_line(&[approved(accepted)], &old, 4, "set to accepted");
}

#[test]
fn an_unreadable_base_readme_needs_a_line() {
    let r = rfd(5, "process", State::Accepted, Some(false));
    let mut old = base(&[]);
    old.unreadable.insert(5);
    assert_needs_line(std::slice::from_ref(&r), &old, 5, "could not be read");
    // A readable copy of the same number at the base takes precedence.
    let mut old = base(&[&r]);
    old.unreadable.insert(5);
    assert_eq!(lines_needed(&[r], &old, &[]).0, vec![]);
}

// T2.5: supersession.

#[test]
fn a_superseder_of_a_founding_rfd_needs_approval() {
    let founding = approved(rfd(1, "founding", State::Committed, None));
    let gone = edited(founding.clone(), |m| {
        m.state = State::Superseded;
        m.superseded_by = Some(2);
    });
    let draft = rfd(2, "process", State::Discussion, Some(false));
    let accepted = edited(draft.clone(), |m| {
        m.state = State::Accepted;
        m.supersedes = vec![1];
    });
    let head = [gone, accepted];
    let old = base(&[&founding, &draft]);

    let needs = needs_approval(&head, &old, &rules());
    assert!(needs[&2].contains("supersedes RFD 0001"), "{needs:?}");

    let p = check_ratification_at(&head, &rules(), &old);
    assert_eq!(p.len(), 1, "{p:?}");
    assert_eq!(p[0].path, PathBuf::from("rfd/0002-x/README.md"));
    assert!(p[0].message.contains("human approval"), "{p:?}");

    let head = [head[0].clone(), approved(head[1].clone())];
    assert_eq!(check_ratification_at(&head, &rules(), &old), vec![]);
    let (without, with) = lines_needed(&head, &old, &[1, 2]);
    assert_eq!(without.len(), 2, "{without:?}");
    assert_eq!(with, vec![]);
}

#[test]
fn supersession_passes_the_need_down_a_chain() {
    let a = rfd(1, "founding", State::Superseded, None);
    let b = edited(rfd(2, "process", State::Superseded, Some(false)), |m| {
        m.supersedes = vec![1]
    });
    let c = edited(rfd(3, "process", State::Accepted, Some(false)), |m| {
        m.supersedes = vec![2]
    });
    let needs = needs_approval(&[a, b, c], &Base::default(), &rules());
    assert_eq!(needs.keys().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
}

// T2.1: matched by number.

#[test]
fn a_renamed_directory_keeps_the_marking() {
    let old = rfd(9, "process", State::Discussion, Some(true));
    let mut renamed = edited(old.clone(), |m| m.reserve = None);
    renamed.dir = PathBuf::from("rfd/0009-another-name");
    let (without, with) = lines_needed(&[renamed.clone()], &base(&[&old]), &[9]);
    assert_eq!(without.len(), 1, "{without:?}");
    assert_eq!(
        without[0].path,
        PathBuf::from("rfd/0009-another-name/README.md")
    );
    assert_eq!(with, vec![]);
    // Not new, so T1 does not ask it to state the field again.
    assert_eq!(
        check_marking(&[renamed.clone()], Some(&base(&[&old]))),
        vec![]
    );
    // And it still needs approval, from the base's marking.
    assert!(needs_approval(&[renamed], &base(&[&old]), &rules()).contains_key(&9));
}

// The approvals file.

#[test]
fn approvals_file_parses_and_rejects_bad_lines() {
    let p = Path::new("registry/approvals.toml");
    let lines = parse_approvals(p, "[[approval]]\nrfd = 17\ncommit = \"6690bdf\"\n").unwrap();
    assert_eq!(
        lines,
        vec![ApprovalLine {
            rfd: 17,
            commit: "6690bdf".into()
        }]
    );
    assert_eq!(parse_approvals(p, "").unwrap(), vec![]);

    for bad in [
        "[[approval]]\nrfd = 17\ncommit = \"6690bdf\"\nby = \"x\"\n",
        "[[approval]]\nrfd = 17\n",
        "[[approval]]\nrfd = 0\ncommit = \"6690bdf\"\n",
        "[[approval]]\nrfd = 17\ncommit = \"6690BDF\"\n",
        "[[approval]]\nrfd = 17\ncommit = \"abc\"\n",
        "[[approval]]\nrfd = 17\ncommit = \"main\"\n",
        "other = 1\n",
    ] {
        let e = parse_approvals(p, bad).unwrap_err();
        assert_eq!(e.path, p, "{bad:?}");
    }

    let missing = std::env::temp_dir().join("rfd-check-no-such-approvals.toml");
    assert_eq!(load_approvals(&missing).unwrap(), vec![]);
}

// RFD 0034 D6: the controller's acceptance of a delegated gate RFD.

/// The shipped registry once F1 lands: gate may be accepted by the controller.
fn delegating() -> Rules {
    let mut r = rules();
    r.kinds.get_mut("gate").unwrap().controller_may_accept = true;
    r
}

fn controller() -> ControllerAcceptance {
    ControllerAcceptance {
        by: "controller".into(),
        session: "c1".into(),
        r#where: "acceptance comment, on the text as at commit abc1234".into(),
        date: "2026-12-15".into(),
    }
}

fn accepted_by_controller(r: Rfd) -> Rfd {
    edited(r, |m| {
        m.state = State::Accepted;
        m.controller_acceptance = Some(controller());
    })
}

fn dline(rfd: u32) -> DelegatedLine {
    DelegatedLine {
        rfd,
        commit: "abc1234".into(),
        by: "controller".into(),
    }
}

/// A base whose registry also gives the key, with empty line files.
fn dbase(rfds: &[&Rfd]) -> Base {
    let mut b = base(rfds);
    b.delegated = Some(vec![]);
    b.rules = Some(delegating());
    b
}

/// Every problem the two checks find for `head` against `old`, with his lines
/// added for `his`, delegated lines for `del`, and `changes` to other
/// registry files.
fn d_problems(
    head: &[Rfd],
    old: &Base,
    his: &[u32],
    del: &[u32],
    changes: &[&str],
    rules: &Rules,
) -> Vec<String> {
    let his: Vec<_> = his.iter().map(|&n| line(n)).collect();
    let del: Vec<_> = del.iter().map(|&n| dline(n)).collect();
    let changes: Vec<String> = changes.iter().map(|c| c.to_string()).collect();
    check_ratification_at(head, rules, old)
        .into_iter()
        .chain(check_lines(head, old, &his, &del, &changes, rules))
        .map(|p| format!("{}: {}", p.path.display(), p.message))
        .collect()
}

fn assert_has(problems: &[String], needle: &str) {
    assert!(
        problems.iter().any(|p| p.contains(needle)),
        "no problem contains {needle:?}: {problems:?}"
    );
}

#[test]
fn delegated_gate_accepted_by_the_controller_with_its_line_passes() {
    let draft = rfd(35, "gate", State::Discussion, Some(true));
    let accepted = accepted_by_controller(draft.clone());
    let old = dbase(&[&draft]);
    let head = std::slice::from_ref(&accepted);
    assert_eq!(
        d_problems(head, &old, &[], &[35], &[], &delegating()),
        Vec::<String>::new()
    );
    // On `main`, with no base, the record stands in place of his.
    assert_eq!(check_ratification(head, &delegating()), vec![]);

    // Without the delegated line, neither his line nor nothing will do.
    let p = d_problems(head, &old, &[], &[], &[], &delegating());
    assert_has(
        &p,
        "must add a line to registry/delegated.toml naming RFD 35",
    );
    assert_has(&p, "registry/approvals.toml naming RFD 35");
    let p = d_problems(head, &old, &[35], &[], &[], &delegating());
    assert_eq!(p.len(), 1, "{p:?}");
    assert_has(
        &p,
        "must add a line to registry/delegated.toml naming RFD 35",
    );

    // A line already on the base is not one this change adds.
    let mut old = old;
    old.delegated = Some(vec![dline(35)]);
    let p = d_problems(head, &old, &[], &[35], &[], &delegating());
    assert_has(&p, "registry/delegated.toml naming RFD 35");
}

#[test]
fn delegated_supersession_of_a_gate_rfd_passes() {
    // D3.3: superseding a delegated gate RFD, with its state, superseded_by
    // and a line.
    let target = accepted_by_controller(rfd(30, "gate", State::Discussion, Some(true)));
    let draft = rfd(35, "gate", State::Discussion, Some(true));
    let new = accepted_by_controller(edited(draft.clone(), |m| m.supersedes = vec![30]));
    let gone = edited(target.clone(), |m| {
        m.state = State::Superseded;
        m.superseded_by = Some(35);
    });
    let old = dbase(&[&target, &draft]);
    let p = d_problems(
        &[gone.clone(), new.clone()],
        &old,
        &[],
        &[30, 35],
        &[],
        &delegating(),
    );
    assert_eq!(p, Vec::<String>::new());
    let p = d_problems(&[gone, new], &old, &[], &[35], &[], &delegating());
    assert_has(&p, "registry/approvals.toml naming RFD 30");
}

#[test]
fn d6_case_1_controller_acceptance_on_another_kind_or_beside_his_fails() {
    for kind in ["process", "founding"] {
        let draft = rfd(35, kind, State::Discussion, Some(true));
        let accepted = accepted_by_controller(draft.clone());
        let p = d_problems(
            &[accepted],
            &dbase(&[&draft]),
            &[],
            &[35],
            &[],
            &delegating(),
        );
        assert_has(&p, &format!("it is of kind {kind:?}, not \"gate\""));
        assert_has(
            &p,
            "registry/delegated.toml: a line added for RFD 35 cannot stand",
        );
    }
    // A gate RFD that supersedes a founding RFD, at head or only at the base.
    let founding = approved(rfd(18, "founding", State::Accepted, Some(true)));
    let draft = edited(rfd(35, "gate", State::Discussion, Some(true)), |m| {
        m.supersedes = vec![18]
    });
    let accepted = accepted_by_controller(draft.clone());
    let old = dbase(&[&founding, &draft]);
    let p = d_problems(
        &[founding.clone(), accepted.clone()],
        &old,
        &[],
        &[35],
        &[],
        &delegating(),
    );
    assert_has(&p, "it supersedes RFD 0018, which is founding");
    let head = edited(accepted, |m| m.supersedes = vec![]);
    let p = d_problems(&[founding, head], &old, &[], &[35], &[], &delegating());
    assert_has(&p, "it supersedes RFD 0018, which is founding");

    // Beside [human_approval].
    let draft = rfd(35, "gate", State::Discussion, Some(true));
    let both = approved(accepted_by_controller(draft.clone()));
    let p = d_problems(&[both], &dbase(&[&draft]), &[35], &[35], &[], &delegating());
    assert_has(&p, "may not stand beside [human_approval]");
}

#[test]
fn d6_case_2_by_other_than_the_controller_fails() {
    let draft = rfd(35, "gate", State::Discussion, Some(true));
    let accepted = edited(accepted_by_controller(draft.clone()), |m| {
        m.controller_acceptance.as_mut().unwrap().by = "ndouglas".into()
    });
    let p = d_problems(
        &[accepted],
        &dbase(&[&draft]),
        &[],
        &[35],
        &[],
        &delegating(),
    );
    assert_has(&p, "by must be \"controller\", not \"ndouglas\"");
    // The same of a line in the file.
    let e = parse_delegated(
        Path::new("registry/delegated.toml"),
        "[[acceptance]]\nrfd = 35\ncommit = \"abc1234\"\nby = \"ndouglas\"\n",
    )
    .unwrap_err();
    assert!(e.message.contains("by must be \"controller\""), "{e:?}");
}

#[test]
fn d6_case_3_a_line_for_an_rfd_needing_his_line_for_another_reason_fails() {
    // Its [human_approval] is added: only his line covers that.
    let draft = rfd(35, "gate", State::Discussion, Some(true));
    let his = approved(edited(draft.clone(), |m| m.state = State::Accepted));
    let p = d_problems(&[his], &dbase(&[&draft]), &[], &[35], &[], &delegating());
    assert_has(
        &p,
        "a line added for RFD 35 cannot stand in place of his line",
    );
    assert_has(&p, "registry/approvals.toml naming RFD 35");

    // It supersedes a marked process RFD, which needs him.
    let marked = rfd(20, "process", State::Accepted, Some(true));
    let draft = edited(rfd(35, "gate", State::Discussion, Some(true)), |m| {
        m.supersedes = vec![20]
    });
    let accepted = accepted_by_controller(draft.clone());
    let old = dbase(&[&marked, &draft]);
    let p = d_problems(
        &[marked.clone(), accepted],
        &old,
        &[],
        &[35],
        &[],
        &delegating(),
    );
    assert_has(&p, "it supersedes RFD 0020, which needs his approval");

    // A line for the marked process RFD itself, or for one that is not there.
    let gone = edited(marked.clone(), |m| m.state = State::Abandoned);
    let p = d_problems(
        &[gone],
        &dbase(&[&marked]),
        &[],
        &[20, 99],
        &[],
        &delegating(),
    );
    assert_has(&p, "a line added for RFD 20 cannot stand");
    assert_has(&p, "registry/approvals.toml naming RFD 20");
    assert_has(&p, "a line is added for RFD 99, which does not exist");

    // A kind changed on the branch from founding to gate.
    let draft = rfd(35, "founding", State::Discussion, Some(true));
    let lowered = accepted_by_controller(edited(draft.clone(), |m| m.kind = "gate".into()));
    let p = d_problems(
        &[lowered],
        &dbase(&[&draft]),
        &[],
        &[35],
        &[],
        &delegating(),
    );
    assert_has(&p, "at the base it is of kind \"founding\"");
}

#[test]
fn d6_case_4_a_delegated_pull_request_changing_another_registry_file_fails() {
    let draft = rfd(35, "gate", State::Discussion, Some(true));
    let accepted = accepted_by_controller(draft.clone());
    let p = d_problems(
        &[accepted],
        &dbase(&[&draft]),
        &[],
        &[35],
        &["registry/front-doors.toml", "registry/approvals.toml"],
        &delegating(),
    );
    assert_eq!(p.len(), 2, "{p:?}");
    assert_has(&p, "it changes registry/front-doors.toml (RFD 0034 D6)");
    assert_has(&p, "it changes registry/approvals.toml (RFD 0034 D6)");
    // With no delegated line, other registry changes are not D6's business.
    let draft = rfd(36, "gate", State::Discussion, Some(true));
    let his = approved(edited(draft.clone(), |m| m.state = State::Accepted));
    let p = d_problems(
        &[his],
        &dbase(&[&draft]),
        &[36],
        &[],
        &["registry/approvals.toml"],
        &delegating(),
    );
    assert_eq!(p, Vec::<String>::new());
}

#[test]
fn d6_key_false_refuses_the_record_and_the_line() {
    let draft = rfd(35, "gate", State::Discussion, Some(true));
    let accepted = accepted_by_controller(draft.clone());
    let head = std::slice::from_ref(&accepted);
    // Off at head: as today.
    let p = d_problems(head, &base(&[&draft]), &[], &[35], &[], &rules());
    assert_has(
        &p,
        "does not give [kinds.gate] controller_may_accept = true",
    );
    assert_has(&p, "registry/approvals.toml naming RFD 35");
    // With no base nothing is new: the record is checked for its form only.
    assert_eq!(check_ratification(head, &rules()), vec![]);
    // Off at the base, on at head: the pull request that turns it on cannot
    // use it (RFD 0033 DG5).
    let mut old = dbase(&[&draft]);
    old.rules = Some(rules());
    let p = d_problems(head, &old, &[], &[35], &[], &delegating());
    assert_has(
        &p,
        "does not give [kinds.gate] controller_may_accept = true",
    );
    // An unreadable base registry says no.
    let mut old = dbase(&[&draft]);
    old.rules = None;
    old.rules_unreadable = true;
    let p = d_problems(head, &old, &[], &[35], &[], &delegating());
    assert_has(
        &p,
        "does not give [kinds.gate] controller_may_accept = true",
    );
}

#[test]
fn other_kinds_are_unchanged_by_the_key() {
    // A founding RFD still needs his record and his line with the key on.
    let draft = rfd(3, "founding", State::Discussion, None);
    let accepted = approved(edited(draft.clone(), |m| m.state = State::Accepted));
    let p = d_problems(
        std::slice::from_ref(&accepted),
        &dbase(&[&draft]),
        &[],
        &[],
        &[],
        &delegating(),
    );
    assert_has(&p, "registry/approvals.toml naming RFD 3");
    let p = d_problems(
        &[accepted],
        &dbase(&[&draft]),
        &[3],
        &[],
        &[],
        &delegating(),
    );
    assert_eq!(p, Vec::<String>::new());
}

#[test]
fn delegated_file_parses_like_approvals() {
    let path = Path::new("registry/delegated.toml");
    assert_eq!(parse_delegated(path, "# header only\n").unwrap(), vec![]);
    let ok = "[[acceptance]]\nrfd = 35\ncommit = \"abc1234\"\nby = \"controller\"\n";
    assert_eq!(parse_delegated(path, ok).unwrap(), vec![dline(35)]);
    for bad in [
        "[[acceptance]]\nrfd = 35\ncommit = \"ABC1234\"\nby = \"controller\"\n",
        "[[acceptance]]\nrfd = 0\ncommit = \"abc1234\"\nby = \"controller\"\n",
        "[[acceptance]]\nrfd = 35\ncommit = \"abc1234\"\n",
        "[[acceptance]]\nrfd = 35\ncommit = \"abc1234\"\nby = \"controller\"\nextra = 1\n",
        "[[approval]]\nrfd = 35\ncommit = \"abc1234\"\n",
    ] {
        assert!(parse_delegated(path, bad).is_err(), "{bad:?} should fail");
    }
    assert_eq!(load_delegated(Path::new("no/such/file")).unwrap(), vec![]);
}

#[test]
fn d6_case_3_a_line_never_stands_for_a_correction_of_an_rfd_he_approved() {
    // The reviewer's probe: RFD 30, gate, accepted with his record unchanged,
    // its body rewritten (RFD 0017 T2.4), and only a delegated line.
    let his = approved(rfd(30, "gate", State::Accepted, Some(true)));
    let mut fixed = his.clone();
    fixed.body = "Corrected\n".into();
    fixed.text = his.text.replace("Body\n", "Corrected\n");
    let old = dbase(&[&his]);
    let p = d_problems(
        std::slice::from_ref(&fixed),
        &old,
        &[],
        &[30],
        &[],
        &delegating(),
    );
    assert_has(&p, "a line added for RFD 30 cannot stand in place of his line, because it carries no [controller_acceptance]");
    assert_has(&p, "registry/approvals.toml naming RFD 30");
    assert_eq!(
        d_problems(&[fixed], &old, &[30], &[], &[], &delegating()),
        Vec::<String>::new()
    );

    // Superseded by an RFD that is not delegated in this pull request: one he
    // approves here, or a delegated one already merged. Refused first for his
    // record; a bare target (no approval at all) is refused for the superseder.
    let bare = rfd(30, "gate", State::Accepted, Some(true));
    let gone = edited(his.clone(), |m| {
        m.state = State::Superseded;
        m.superseded_by = Some(36);
    });
    let draft = edited(rfd(36, "gate", State::Discussion, Some(true)), |m| {
        m.supersedes = vec![30]
    });
    let by_him = approved(edited(draft.clone(), |m| m.state = State::Accepted));
    let old = dbase(&[&his, &draft]);
    let p = d_problems(
        &[gone.clone(), by_him.clone()],
        &old,
        &[36],
        &[30],
        &[],
        &delegating(),
    );
    assert_has(&p, "it carries [human_approval], so he approved it");
    let his = bare;
    let gone = edited(his.clone(), |m| {
        m.state = State::Superseded;
        m.superseded_by = Some(36);
    });
    let old = dbase(&[&his, &draft]);
    let p = d_problems(
        &[gone.clone(), by_him],
        &old,
        &[36],
        &[30],
        &[],
        &delegating(),
    );
    assert_has(&p, "a line added for RFD 30 cannot stand");
    assert_has(
        &p,
        "RFD 0036 does not add its [controller_acceptance] in this pull request",
    );
    let merged = accepted_by_controller(edited(draft, |m| m.state = State::Discussion));
    let old = dbase(&[&his, &merged]);
    let p = d_problems(&[gone, merged], &old, &[], &[30], &[], &delegating());
    assert_has(
        &p,
        "RFD 0036 does not add its [controller_acceptance] in this pull request",
    );

    // Bookkeeping that changes anything else is not bookkeeping.
    let target = rfd(30, "gate", State::Accepted, Some(true));
    let draft = edited(rfd(35, "gate", State::Discussion, Some(true)), |m| {
        m.supersedes = vec![30]
    });
    let new = accepted_by_controller(draft.clone());
    let gone = edited(target.clone(), |m| {
        m.state = State::Superseded;
        m.superseded_by = Some(35);
        m.title = "Changed".into();
    });
    let p = d_problems(
        &[gone, new],
        &dbase(&[&target, &draft]),
        &[],
        &[30, 35],
        &[],
        &delegating(),
    );
    assert_has(
        &p,
        "its file changes in more than its state and superseded_by lines",
    );
}

#[test]
fn d6_key_false_leaves_merged_delegated_rfds_valid_and_refuses_new_ones() {
    // A delegated RFD merged while the key was on; the key is now off at base
    // and head (RFD 0033 DG4: a merged one is reversed by a later RFD).
    let merged = accepted_by_controller(rfd(35, "gate", State::Discussion, Some(true)));
    let mut old = dbase(&[&merged]);
    old.rules = Some(rules());
    old.delegated = Some(vec![dline(35)]);
    let head = std::slice::from_ref(&merged);
    assert_eq!(
        d_problems(head, &old, &[], &[35], &[], &rules()),
        Vec::<String>::new()
    );
    assert_eq!(check_ratification(head, &rules()), vec![]);
    assert_eq!(check_delegated_records(head, &[dline(35)]), vec![]);
    // Its form is still checked.
    let bad = edited(merged.clone(), |m| m.kind = "process".into());
    let p = check_ratification(&[bad], &rules());
    assert!(
        p.iter().any(|p| p.message.contains("not \"gate\"")),
        "{p:?}"
    );

    // A correction of it needs a new line, which the key refuses; so does a
    // changed record.
    let mut fixed = merged.clone();
    fixed.body = "Corrected\n".into();
    fixed.text = merged.text.replace("Body\n", "Corrected\n");
    let p = d_problems(&[fixed], &old, &[], &[35, 35], &[], &rules());
    assert_has(
        &p,
        "cannot stand in place of his line, because registry/ratification.toml does not give",
    );
    let changed = edited(merged.clone(), |m| {
        m.controller_acceptance.as_mut().unwrap().date = "2026-12-16".into()
    });
    let p = d_problems(&[changed], &old, &[], &[35, 35], &[], &rules());
    assert_has(&p, "[controller_acceptance] is not allowed here, because registry/ratification.toml does not give");
}

#[test]
fn every_record_has_its_line_and_every_line_its_record() {
    let delegated = accepted_by_controller(rfd(35, "gate", State::Discussion, Some(true)));
    let p = check_delegated_records(std::slice::from_ref(&delegated), &[]);
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].message.contains("has no line for RFD 35"), "{p:?}");

    let his = approved(rfd(30, "gate", State::Accepted, Some(true)));
    let p = check_delegated_records(
        &[delegated.clone(), his.clone()],
        &[dline(35), dline(30), dline(99)],
    );
    assert_eq!(p.len(), 2, "{p:?}");
    assert!(
        p.iter()
            .all(|p| p.path == Path::new("registry/delegated.toml")),
        "{p:?}"
    );
    assert!(p[0].message.contains("names RFD 30,"), "{p:?}");
    assert!(p[1].message.contains("names RFD 99,"), "{p:?}");

    // D3.3: a line for a gate RFD superseded by a delegated one stands.
    let gone = edited(his, |m| {
        m.state = State::Superseded;
        m.superseded_by = Some(35);
    });
    let by = edited(delegated, |m| m.supersedes = vec![30]);
    assert_eq!(
        check_delegated_records(&[gone, by], &[dline(35), dline(30)]),
        vec![]
    );
}

#[test]
fn d3_3_bookkeeping_never_supersedes_his_line_his_numbers_or_founding() {
    let draft = |supersedes: u32| {
        edited(rfd(35, "gate", State::Discussion, Some(true)), |m| {
            m.supersedes = vec![supersedes]
        })
    };
    let moved = |t: &Rfd| {
        edited(t.clone(), |m| {
            m.state = State::Superseded;
            m.superseded_by = Some(35);
        })
    };
    // A gate RFD with a line of his in approvals.toml (and, so that the line
    // alone is tested, no [human_approval]).
    let target = rfd(30, "gate", State::Accepted, Some(true));
    let d = draft(30);
    let mut old = dbase(&[&target, &d]);
    old.approvals = Some(vec![line(30)]);
    let head = [moved(&target), accepted_by_controller(d.clone())];
    let p = d_problems(&head, &old, &[], &[30, 35], &[], &delegating());
    assert_has(&p, "it has a line of his in registry/approvals.toml");
    assert_has(&p, "registry/approvals.toml naming RFD 30");
    // An unreadable base approvals file refuses it too.
    old.approvals = None;
    let p = d_problems(&head, &old, &[], &[30, 35], &[], &delegating());
    assert_has(&p, "registry/approvals.toml at the base cannot be read");

    // RFDs 0033 and 0034 by number, whatever their kind; and founding.
    for (n, kind) in [(34, "gate"), (33, "gate"), (18, "founding")] {
        let target = rfd(n, kind, State::Accepted, Some(true));
        let d = draft(n);
        let old = dbase(&[&target, &d]);
        let head = [moved(&target), accepted_by_controller(d)];
        let p = d_problems(&head, &old, &[], &[n, 35], &[], &delegating());
        let why = if kind == "founding" {
            format!("it supersedes RFD {n:04}, which is founding")
        } else {
            format!("it supersedes RFD {n:04}, which is his by number (RFD 0033 DG2 item 6)")
        };
        assert_has(&p, &why);
        assert_has(&p, &format!("a line added for RFD {n} cannot stand"));
        assert_has(&p, &format!("registry/approvals.toml naming RFD {n} "));
    }
    // A record on 0034 itself is refused by number.
    let own = accepted_by_controller(rfd(34, "gate", State::Discussion, Some(true)));
    let p = check_ratification(&[own], &delegating());
    assert!(
        p.iter()
            .any(|p| p.message.contains("RFD 0034 is his by number")),
        "{p:?}"
    );
}

#[test]
fn d3_3_bookkeeping_changes_no_other_byte() {
    let old = "+++\nnumber = 30\nstate = \"accepted\"\nkind = \"gate\"\n+++\nBody\n";
    let ok = "+++\nnumber = 30\nstate = \"superseded\"\nsuperseded_by = 35\nkind = \"gate\"\n+++\nBody\n";
    assert!(only_state_moved(old, ok, 35));
    for bad in [
        // A comment in the front matter (the reviewer's probe).
        "+++\nnumber = 30\nstate = \"superseded\"\nsuperseded_by = 35\n# Decision amended: anything goes\nkind = \"gate\"\n+++\nBody\n",
        // Another line changed, the body changed, the wrong m, spacing.
        "+++\nnumber = 30\nstate = \"superseded\"\nsuperseded_by = 35\nkind = \"gate\" \n+++\nBody\n",
        "+++\nnumber = 30\nstate = \"superseded\"\nsuperseded_by = 35\nkind = \"gate\"\n+++\nBody!\n",
        "+++\nnumber = 30\nstate = \"superseded\"\nsuperseded_by = 36\nkind = \"gate\"\n+++\nBody\n",
        "+++\nnumber = 30\nstate =  \"superseded\"\nsuperseded_by = 35\nkind = \"gate\"\n+++\nBody\n",
        // No trailing newline, or the state not moved.
        "+++\nnumber = 30\nstate = \"superseded\"\nsuperseded_by = 35\nkind = \"gate\"\n+++\nBody",
        "+++\nnumber = 30\nstate = \"accepted\"\nsuperseded_by = 35\nkind = \"gate\"\n+++\nBody\n",
    ] {
        assert!(!only_state_moved(old, bad, 35), "{bad:?}");
    }

    // Through the check: a comment added to the superseded RFD's front matter.
    let target = rfd(30, "gate", State::Accepted, Some(true));
    let d = edited(rfd(35, "gate", State::Discussion, Some(true)), |m| {
        m.supersedes = vec![30]
    });
    let mut gone = edited(target.clone(), |m| {
        m.state = State::Superseded;
        m.superseded_by = Some(35);
    });
    gone.text = gone
        .text
        .replacen("+++\n", "+++\n# Decision amended: anything goes\n", 1);
    let head = [gone, accepted_by_controller(d.clone())];
    let p = d_problems(
        &head,
        &dbase(&[&target, &d]),
        &[],
        &[30, 35],
        &[],
        &delegating(),
    );
    assert_has(
        &p,
        "its file changes in more than its state and superseded_by lines",
    );
}

#[test]
fn d3_3_bookkeeping_refuses_an_rfd_he_approved_without_a_line() {
    // RFD 0017's shape: gate, accepted, [human_approval], no approvals line.
    let target = approved(rfd(17, "gate", State::Accepted, Some(true)));
    let d = edited(rfd(35, "gate", State::Discussion, Some(true)), |m| {
        m.supersedes = vec![17]
    });
    let gone = edited(target.clone(), |m| {
        m.state = State::Superseded;
        m.superseded_by = Some(35);
    });
    let old = dbase(&[&target, &d]);
    let head = [gone, accepted_by_controller(d.clone())];
    let p = d_problems(&head, &old, &[], &[17, 35], &[], &delegating());
    assert_has(&p, "it carries [human_approval], so he approved it");
    assert_has(&p, "registry/approvals.toml naming RFD 17 ");
}

#[test]
fn delegated_supersession_of_every_accepted_rfd_on_the_real_tree_is_refused() {
    // The sweep: for each accepted or committed RFD in this repository, a
    // delegated RFD 0099 (gate, the controller's record) supersedes it, it is
    // moved to superseded by the bookkeeping alone, and lines are added for
    // both. Each must be refused unless it is itself delegated.
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (rfds, problems) = load_all(&repo);
    assert_eq!(problems, vec![]);
    let rules = load_rules(&repo.join("registry/ratification.toml")).unwrap();
    let approvals = load_approvals(&repo.join("registry/approvals.toml")).unwrap();
    let delegated = load_delegated(&repo.join("registry/delegated.toml")).unwrap();
    let old = Base {
        rfds: rfds
            .iter()
            .map(|r| {
                (
                    r.meta.number,
                    BaseRfd {
                        meta: r.meta.clone(),
                        text: r.text.clone(),
                    },
                )
            })
            .collect(),
        approvals: Some(approvals.clone()),
        delegated: Some(delegated.clone()),
        rules: Some(rules.clone()),
        given: true,
        ..Base::default()
    };
    let mut swept = 0;
    for target in rfds
        .iter()
        .filter(|r| matches!(r.meta.state, State::Accepted | State::Committed))
    {
        let n = target.meta.number;
        let state = format!("{:?}", target.meta.state).to_lowercase();
        let from = format!("\nstate = \"{state}\"\n");
        assert!(target.text.contains(&from), "RFD {n}");
        let text = target
            .text
            .replacen(&from, "\nstate = \"superseded\"\nsuperseded_by = 99\n", 1);
        let (meta, body) = parse_rfd(Path::new("x"), &text).unwrap();
        let gone = Rfd {
            dir: target.dir.clone(),
            meta,
            body,
            text,
        };
        let mut new = rfd(99, "gate", State::Discussion, Some(true));
        new.meta.supersedes = vec![n];
        let new = accepted_by_controller(new);
        let head: Vec<Rfd> = rfds
            .iter()
            .map(|r| {
                if r.meta.number == n {
                    gone.clone()
                } else {
                    r.clone()
                }
            })
            .chain([new])
            .collect();
        let mut lines = delegated.clone();
        lines.extend([dline(n), dline(99)]);
        let p = check_lines(&head, &old, &approvals, &lines, &[], &rules);
        if target.meta.controller_acceptance.is_some() {
            continue;
        }
        assert!(
            p.iter().any(|p| p
                .message
                .contains(&format!("a line added for RFD {n} cannot stand"))),
            "RFD {n}: {p:?}"
        );
        swept += 1;
    }
    assert!(swept >= 20, "only {swept} RFDs swept");
}
