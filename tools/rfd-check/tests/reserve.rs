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
