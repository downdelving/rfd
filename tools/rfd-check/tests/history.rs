use rfd_check::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

const ALL: [State; 6] = [
    State::Idea,
    State::Discussion,
    State::Accepted,
    State::Committed,
    State::Abandoned,
    State::Superseded,
];

fn rfd(number: u32, state: State, supersedes: Vec<u32>, superseded_by: Option<u32>) -> Rfd {
    Rfd {
        dir: PathBuf::from(format!("rfd/{number:04}-x")),
        meta: Meta {
            number,
            title: "T".into(),
            state,
            kind: "process".into(),
            authors: vec![Agent {
                harness: "h".into(),
                model: "m".into(),
                session: "s".into(),
            }],
            supersedes,
            superseded_by,
            reviews: vec![],
            human_approval: None,
            controller_acceptance: None,
            reserve: None,
        },
        body: String::new(),
        text: String::new(),
    }
}

fn old_with(number: u32, state: State) -> BTreeMap<u32, State> {
    BTreeMap::from([(number, state)])
}

fn mentions(problems: &[Problem], needle: &str) -> bool {
    problems.iter().any(|p| p.message.contains(needle))
}

#[test]
fn supersedes_must_point_at_existing_rfd() {
    let problems = check_supersession(&[rfd(2, State::Accepted, vec![9], None)]);
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].path, PathBuf::from("rfd/0002-x/README.md"));
    assert!(problems[0].message.contains("0009"));
    assert!(problems[0].message.contains("does not exist"));
}

#[test]
fn superseded_rfd_must_point_back() {
    // Target is not in state superseded.
    let p = check_supersession(&[
        rfd(1, State::Committed, vec![], None),
        rfd(2, State::Accepted, vec![1], None),
    ]);
    assert!(mentions(&p, "must have state superseded"));
    assert!(p
        .iter()
        .all(|x| x.path == std::path::Path::new("rfd/0001-x/README.md")));

    // Target is superseded but names someone else.
    let p = check_supersession(&[
        rfd(1, State::Superseded, vec![], Some(3)),
        rfd(2, State::Accepted, vec![1], None),
        rfd(3, State::Accepted, vec![], None),
    ]);
    assert!(mentions(&p, "superseded_by 0002"));

    // Superseded without superseded_by.
    let p = check_supersession(&[rfd(1, State::Superseded, vec![], None)]);
    assert_eq!(p.len(), 1);
    assert!(p[0].message.contains("superseded_by"));

    // superseded_by names a missing RFD.
    let p = check_supersession(&[rfd(1, State::Superseded, vec![], Some(7))]);
    assert!(mentions(&p, "0007"));
    assert!(mentions(&p, "does not exist"));

    // superseded_by names an RFD that does not list it.
    let p = check_supersession(&[
        rfd(1, State::Superseded, vec![], Some(2)),
        rfd(2, State::Accepted, vec![], None),
    ]);
    assert!(mentions(&p, "does not list"));

    // Consistent pair is clean.
    let p = check_supersession(&[
        rfd(1, State::Superseded, vec![], Some(2)),
        rfd(2, State::Committed, vec![1], None),
    ]);
    assert!(p.is_empty(), "{p:?}");
}

#[test]
fn draft_cannot_supersede() {
    for state in [State::Idea, State::Discussion, State::Abandoned] {
        let p = check_supersession(&[
            rfd(1, State::Superseded, vec![], Some(2)),
            rfd(2, state, vec![1], None),
        ]);
        assert_eq!(p.len(), 1, "{state:?}: {p:?}");
        assert_eq!(p[0].path, PathBuf::from("rfd/0002-x/README.md"));
        assert!(p[0].message.contains("accepted or committed"));
    }
}

#[test]
fn superseder_can_itself_be_superseded() {
    // 1 is superseded by 2, which is later superseded by 3. RFD 2 keeps its
    // record that it superseded 1; nothing earlier is rewritten.
    let p = check_supersession(&[
        rfd(1, State::Superseded, vec![], Some(2)),
        rfd(2, State::Superseded, vec![1], Some(3)),
        rfd(3, State::Accepted, vec![2], None),
    ]);
    assert!(p.is_empty(), "{p:?}");
}

#[test]
fn rfd_cannot_supersede_itself() {
    let p = check_supersession(&[rfd(2, State::Accepted, vec![2], None)]);
    assert!(mentions(&p, "itself"));
    assert_eq!(p[0].path, PathBuf::from("rfd/0002-x/README.md"));
}

#[test]
fn committed_cannot_return_to_discussion() {
    let p = check_transitions(
        &old_with(1, State::Committed),
        &[rfd(1, State::Discussion, vec![], None)],
    );
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].path, PathBuf::from("rfd/0001-x/README.md"));
    assert!(p[0].message.contains("committed"));
    assert!(p[0].message.contains("discussion"));
}

#[test]
fn committed_can_become_superseded() {
    let p = check_transitions(
        &old_with(1, State::Committed),
        &[rfd(1, State::Superseded, vec![], Some(2))],
    );
    assert!(p.is_empty(), "{p:?}");
}

#[test]
fn deleting_an_rfd_is_rejected() {
    let p = check_transitions(&old_with(4, State::Committed), &[]);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].path, PathBuf::from("rfd"));
    assert!(p[0].message.contains("0004"));
    assert!(p[0].message.contains("deleted"));
}

#[test]
fn new_rfd_may_start_as_idea_discussion_or_accepted() {
    for state in [State::Idea, State::Discussion, State::Accepted] {
        let p = check_transitions(&BTreeMap::new(), &[rfd(1, state, vec![], None)]);
        assert!(p.is_empty(), "{state:?}: {p:?}");
    }
}

#[test]
fn new_rfd_cannot_appear_already_committed() {
    let p = check_transitions(&BTreeMap::new(), &[rfd(1, State::Committed, vec![], None)]);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].path, PathBuf::from("rfd/0001-x/README.md"));
    assert!(p[0].message.contains("committed"));
    assert!(p[0].message.contains("new RFD"));
}

#[test]
fn new_rfd_cannot_appear_already_superseded_or_abandoned() {
    for state in [State::Superseded, State::Abandoned] {
        let p = check_transitions(&BTreeMap::new(), &[rfd(1, state, vec![], None)]);
        assert_eq!(p.len(), 1, "{state:?}: {p:?}");
        assert_eq!(p[0].path, PathBuf::from("rfd/0001-x/README.md"));
        assert!(p[0].message.contains("new RFD"));
    }
}

#[test]
fn transition_table_is_enforced() {
    use State::*;
    // Mirrors the table in the task brief; the same state is always allowed.
    let allowed = |from: State, to: State| -> bool {
        from == to
            || matches!(
                (from, to),
                (Idea, Discussion)
                    | (Idea, Abandoned)
                    | (Discussion, Idea)
                    | (Discussion, Accepted)
                    | (Discussion, Abandoned)
                    | (Accepted, Committed)
                    | (Accepted, Superseded)
                    | (Accepted, Abandoned)
                    | (Committed, Superseded)
                    | (Abandoned, Idea)
            )
    };
    for from in ALL {
        for to in ALL {
            let p = check_transitions(&old_with(1, from), &[rfd(1, to, vec![], None)]);
            if allowed(from, to) {
                assert!(p.is_empty(), "{from:?} -> {to:?} should be allowed: {p:?}");
            } else {
                assert_eq!(p.len(), 1, "{from:?} -> {to:?} should be rejected");
                assert_eq!(p[0].path, PathBuf::from("rfd/0001-x/README.md"));
            }
        }
    }
}
