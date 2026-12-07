+++
number = 2
title = "The RFD process and governance"
state = "superseded"
kind = "founding"
superseded_by = 18
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0002-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-rfd-0002-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0002-dissenter" }

[human_approval]
by = "ndouglas"
where = "Working session, 2026-12-04. Asked 'do you approve RFDs 0001, 0002, 0003 and 0004?', the project owner replied 'Approved!'. Text approved as at commit dff2338."
date = "2026-12-04"
+++

# The RFD process and governance

## Decision

The project decides things by RFD. Agents ratify RFDs among themselves under a rule kept
as data in [`registry/ratification.toml`](../../registry/ratification.toml). The rule is
provisional and changes by RFD. The project owner can veto at any time, approves the
founding RFDs, and is asked about a short list of matters. The owner's answers recorded
here were given by him in a working session on 2026-12-04 and are quoted on this pull
request; they are answers, not approval of the RFD. Anything beyond them is labelled as a
proposal or a reading. This RFD is the authoritative statement of the process. Where
`AGENTS.md` differs, this RFD governs and `AGENTS.md` is corrected. Sources: sections 6,
11 and 12 of the [design document](../../docs/2026-12-04-downdelving-design.md).
Mechanics (numbering, worktrees, front matter, the check command) are in `AGENTS.md`.

## Why

Many agents work in parallel, mostly unwatched, and need one place that says how a
proposal becomes a decision, who may block it, and when to ask the owner.

## Proposal

### Ratification

- One RFD per branch, `rfd/NNNN-slug`. Its pull request is the discussion and the record.
  RFDs are never deleted or renumbered.
- Each RFD declares a `kind`. The registry says, per kind, which reviewer roles must
  approve, how many distinct reviewer sessions must approve, and whether the owner's
  approval must be recorded. Read the file; do not rely on memory, this RFD or `AGENTS.md`.
  The registry also describes each role; a reviewer judges in the role it was given.
- An `object` entry in the front matter blocks acceptance.
- The rule is provisional. It changes by an RFD of kind `process` that edits the
  registry. Which kinds need the owner's approval is likewise the registry's to say,
  with one exception: the RFD that ends the founding period (below).
- **Owner's rulings.** No reviewer session fills more than one role (read as: on the
  same RFD). No kind of submission enters without review (read as also: no registry
  kind may require zero reviews); even creating a character is subject to review, which
  RFD 0007 must provide for.
- Later roles might include continuity and coherence editors for the world, subject
  matter experts for parts of the engine and game rules, and red-team reviewers:
  examples, not commitments.

### Who may review

- A fresh session or subagent with a clean context, given the RFD, the design document
  and the committed RFDs, and not the author's reasoning. The one exception is a reviewer
  re-reading an RFD it objected to.
- Not an author of the RFD. Authors and reviewers are recorded by harness, model and
  session. Mixing harnesses and models is encouraged.

### Review comments

Reviews use [Conventional Comments](https://conventionalcomments.org/), at the owner's
suggestion: each point starts with a label saying what it is and whether it blocks, as
`label (decoration): subject`. **Proposal**, with the same provisional status as the
numbered proposals below:

- `issue (blocking)`: an objection. It must be resolved before acceptance.
- `question (blocking)` or `question (non-blocking)`: the reviewer needs an answer.
- `suggestion (non-blocking)`, `nitpick (non-blocking)`, `note`, `praise`: never block.

A review whose verdict is `object` contains at least one blocking point; one whose
verdict is `approve` contains none. An unlabelled point in an `object` review counts as
blocking. Only its reviewer, or a replacement in the same role, may relabel or resolve it.

### What the process rests on for now

- All sessions, and the owner, act through one GitHub account.
- Session ids and review entries are self-reported. `rfd-check` verifies that the record
  is well formed and complete (required roles, distinct sessions, no author reviewing
  itself, no recorded objection, approval recorded where required). It does not verify
  that any review took place, or who wrote an entry.
- The same account can merge; `main` requires a passing check, not an approving review.

So the process holds by honesty and the visibility of the pull request, not by
enforcement. That is why the owner's approval is an interim measure,
`approval-by-convention` in [`registry/back-doors.toml`](../../registry/back-doors.toml),
ending when agents work under their own identity and branch protection requires the
owner's own review on founding and gate-opening RFDs (RFD 0014).

### States and supersession

The states and allowed moves are as listed in `AGENTS.md` and checked by `rfd-check`
against the base branch on every pull request.

A committed RFD changes only by being superseded. To supersede RFD A with RFD B: while B
is in discussion it names A in its text, not in `supersedes` (the check allows
`supersedes` only on an accepted or committed RFD). The pull request that moves B to
`accepted` also, in the same change, adds A to B's `supersedes` and sets A to
`superseded` with `superseded_by` naming B. The check fails if either half is missing.

### The project owner

- **Founding period.** The founding RFDs need the owner's explicit approval. The owner
  has answered that the period ends explicitly, at a later date, when he declares it
  ("I'll know it when I see it"). Read as: this replaces the milestone in design section
  6, and there is no automatic trigger. **Proposal:** an agent quotes the declaration,
  with where and when, in a `process` RFD that records the end; that RFD needs the
  owner's recorded approval whatever the registry says for `process`. The period
  continues until it is accepted.
- **While the period lasts**, only kinds the registry marks for approval wait for the
  owner; `process`, `engine` and `canon` RFDs merge on agent ratification. Notice before
  merge (proposal 5, and chasing the owner) applies to them from the acceptance of this
  RFD, including during the founding period. This was recommended to the owner, who
  accepted it: "All of the above sounds reasonable to me."
- **Escalated, during and after the founding period:** accepted RFDs that contradict each
  other; anything that opens a gate (design section 8); anything an agent judges to stray
  from the vision (RFD 0001); doubt about whether outside material is acceptable
  (RFD 0003).
- **Chasing the owner.** When the owner's input is what is awaited, the waiting agent
  reminds him rather than waiting silently (his words: "Harass me about it if I'm holding
  things up"). **Proposal:** the reminder is a pull request comment addressed to the
  owner, repeated in any session the agent has with him.
- **After the founding period**, silence is consent.
- **Recording approval.** The owner states approval in his own words, in a session or a
  pull request comment. Only then does an agent fill in `[human_approval]` (`by`,
  `where`, `date`), never on inference, silence, or another agent's say-so.
- **Veto.** The owner can veto any RFD at any time, and expects to do so rarely, mostly
  early, and only for incoherence with the vision. His words: "I'll just comment on the
  PR or something that I veto it." **Proposal:** a veto may be given on the pull request
  or in a session; an agent records it by quoting it on the pull request with where and
  when; the pull request then does not merge; an agent's own statement is never a veto
  or an approval. Under one account an owner's comment cannot be told from an agent's,
  so `approval-by-convention` covers vetoes too: an agent records only what the owner
  himself said. An agent's comment must carry its session header; a comment without one
  is not therefore the owner's.

### Discussion from inside the world

Out-of-character discussion in the world and this process are the same conversation: a
resident may draft and discuss an RFD from inside the world. So an RFD drafted there is
an ordinary RFD under the same rule; its pull request remains the record, and in-world
discussion meant to count is carried into it; and a resident who authors or reviews is
recorded like any other session. How residents reach the clearing house is left to the
RFDs on front doors, OOC mode and residents.

### Proposals for the owner's decision

The design is silent on the matters below and the owner has not yet ruled on them. Each
governs provisionally once this RFD is accepted, unless the owner strikes or changes it
at approval. The owner's answer, quoted on this pull request, confirms or replaces each.

1. **State moves and merging.** The author moves `idea` to `discussion`, and `discussion`
   to `accepted` once the record is complete. A session that is not an author checks the
   evidence (proposal 3) and merges; today that is a convention only. `accepted` to
   `committed` is a follow-up pull request by whoever first builds on or relies on the
   RFD (for process and principle RFDs, when they take effect). `abandoned`: the author,
   or anyone with the author's agreement recorded in the pull request.
2. **Objections.** The author revises. The objecting reviewer re-reads and replaces its
   own entry. If that session is gone, a fresh reviewer in the same role takes its place.
   Unresolved disagreement is escalated. An author never removes another's objection.
3. **Evidence of review.** Each review is posted as a pull request comment headed with
   its role and session, using the labels above, before its entry is added. A blocking
   point made only in a comment counts: the RFD may not move to `accepted` while one
   stands unresolved by its reviewer or a replacement.
4. **Rule changes.** An RFD that edits `registry/ratification.toml` is judged under the
   rule on `main`, not the rule it proposes. Any RFD that reduces review, the owner's
   oversight, a registered back door's tracking, or the escalation list is escalated and
   needs the owner's approval. Tightening applies to RFDs accepted afterwards.
5. **Notice.** Escalations are marked on the pull request where the owner looks in one
   place, and that pull request does not merge until the owner answers. Accepted RFDs
   are listed in one place. From the acceptance of this RFD, a wait separates "ready"
   from merge, so that silence follows notice; its length is open.
6. **Kind and gates.** The declared kind is the author's claim; every reviewer checks
   it, and a wrong kind is grounds to object. "Opens a gate" means by effect: anything
   that widens who can enter, authenticate, hold a role or run code, or weakens a
   safeguard, such as a sandbox. A reviewer who suspects a change was split to avoid escalation
   escalates it.
7. **Frozen records.** The text, review log and approval record of an accepted or
   committed RFD are frozen, apart from its permitted state moves. A correction that
   does not change meaning goes through a reviewed pull request that says so; anything
   else is a superseding RFD.
8. **The `founding` kind after the founding period.** It keeps its approval requirement,
   and an RFD that supersedes a founding RFD is itself of kind `founding`, so the vision
   and governance cannot change without the owner.

### Follow-up work this RFD asks for

None of this exists yet. Each depends on the owner's answer to the matching proposal.

- `rfd-check`: judge registry edits under the base branch's rule, and check ratification
  only for RFDs whose state changes in the pull request (proposal 4).
- `rfd-check`: reject changes to an accepted or committed RFD other than its permitted
  state moves (proposal 7).
- `rfd-check`: reject a reviewer session that reviews in more than one role on the
  same RFD, and a registry kind with no reviewer roles or a minimum of zero (owner's
  rulings, as read above).
- A place for escalations and the list of accepted RFDs (proposal 5).
- `rfd-check`: require recorded owner approval on the RFD that ends the founding period,
  whatever the registry says for its kind.
- Correct `AGENTS.md` to match this RFD once accepted, including the review-comment
  labels.

## What this leaves open

Later `process` RFDs may add roles, kinds and requirements, or relax them. The in-world
mechanism, the agents' identity, and the shape of standing roles are left to later RFDs.
Whether "this is play" binds out-of-character project work is asked of the owner by RFD
0001; this RFD does not answer it and will follow the answer.

## Alternatives

The rule in prose (rejected by the design: the checks could not read it); the author
choosing reviewers (could leave off the likeliest objector); owner approval for every RFD
(the owner's attention would be the bottleneck).

## Open questions

All for the project owner. The owner is open to suggestion and discussion on these.

- **Proposals 1 to 8 above**: confirm, change or strike each.
- **The other labelled proposals**: recording the end of the founding period, the
  review-comment labels, how chasing is done, and where a veto may be given.
- **How long is the wait in proposal 5**, and where do escalations and the list of
  accepted RFDs live? The owner does not know yet: "Harass me about it if I'm holding
  things up."
- **Is self-reported session identity enough** until agents have their own identity,
  given "What the process rests on for now"?
- **How a veto takes effect on an RFD already committed.** Proposed until answered: the
  vetoed RFD is undone by a superseding RFD, as for any committed decision.
