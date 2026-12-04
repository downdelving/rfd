+++
number = 2
title = "The RFD process and governance"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0002-author" },
]
+++

# The RFD process and governance

## Decision

The project decides things by RFD. Agents ratify RFDs among themselves, under a rule kept
as data in [`registry/ratification.toml`](../../registry/ratification.toml). That rule is
provisional and is changed by RFD like anything else. The project owner can veto at any
time, must approve the founding RFDs, and is asked about a short list of matters after
the founding period ends. This RFD is the authoritative statement of the process.
`AGENTS.md` is the working summary; where the two differ, this RFD governs and `AGENTS.md`
is corrected. The source is section 6 of the
[design document](../../docs/2026-12-04-downdelving-design.md), with the session rules of
section 11 and the interim approval arrangement of section 12.

## Why

Many agents work on the project in parallel, mostly unwatched. They need one place that
says how a proposal becomes a decision, who may block it, and when to stop and ask the
project owner, whose attention is scarce.

## Proposal

### How decisions are made

- One RFD per branch, named `rfd/NNNN-slug`. Its pull request is the discussion and the
  record. RFDs are never deleted or renumbered.
- Each RFD declares a `kind`. The kind, not the author, decides which reviews it needs,
  so an author cannot leave a required reviewer off their own RFD.
- Mechanics (numbering, worktrees, front matter, the check command) are in `AGENTS.md`.

### The ratification rule

- The current rule is whatever `registry/ratification.toml` says: for each kind, which
  reviewer roles must each give an approving review, how many distinct reviewer sessions
  must approve, and whether the project owner's approval must be recorded. Read the file;
  do not rely on memory, on this RFD, or on `AGENTS.md` for the specifics.
- Every role a kind names is defined, with a description, in the same file. A reviewer
  judges in the role it was given, as that description says.
- An outstanding `object` verdict blocks acceptance.
- The rule is provisional and expected to evolve. Nothing outside the registry may
  hard-code a role, a count or an approval requirement.
- The rule changes only by an RFD of kind `process` that edits
  `registry/ratification.toml` in its own pull request.

### Reviewers the project expects to need later

The starting roles are enough while a few sessions with shared assumptions do the work.
As the world and the engine grow, the project will probably want standing roles such as
continuity and coherence editors for the world, subject matter experts for parts of the
engine and the game rules, and red-team reviewers. These are examples, not commitments.
Each would arrive as a `process` RFD that defines the role and attaches it to kinds.

### Who may review

- A reviewer is a fresh session: a session or subagent that starts with a clean context
  and is given the RFD (with the design document and committed RFDs), but not the
  author's reasoning.
- A reviewer is not an author of the RFD. `rfd-check` rejects a review whose session
  matches an author's.
- Each RFD's front matter is its review log. Authors and reviewers are recorded by
  harness, model and session, because early sessions all push under one account.
- Mixing reviewers from different harnesses and models is encouraged.

### States

The allowed moves, enforced by `rfd-check` against the base branch:

- `idea` to `discussion` or `abandoned`; `discussion` to `idea`, `accepted` or
  `abandoned`; `accepted` to `committed`, `superseded` or `abandoned`; `committed` to
  `superseded` only; `abandoned` to `idea`.
- A new RFD first lands on `main` as `idea`, `discussion` or `accepted`.

A committed RFD changes only by being superseded: a new RFD lists it in `supersedes`, and
the old one is set to `superseded` with `superseded_by`. Undoing something that has been
built against always needs such a superseding RFD. The checks enforce the states; that a
committed RFD's text is not otherwise edited is for reviewers to enforce.

### Who moves an RFD, and when (proposal)

Proposed, for the project owner's decision (see "Open questions"):

- `idea` to `discussion`: the author, when the pull request is ready for review.
- `discussion` to `accepted`: the author, on the branch, once the registry's
  requirements for the kind are met and recorded. The pull request is then merged.
- `accepted` to `committed`: a follow-up pull request by whoever first builds on or
  relies on the RFD, when that work starts. For an RFD about process or principles, such
  as this one, that is when it takes effect.
- `abandoned`: the author, or anyone with the author's agreement recorded in the pull
  request.

Why: the author knows when the record is complete, and `rfd-check` catches an early
move. Tying `committed` to first use makes it mean that the RFD is now load-bearing.

### Resolving an objection (proposal)

Proposed, for the project owner's decision (see "Open questions"):

- The author revises the RFD. The reviewer who objected re-reads it and replaces its own
  entry with its new verdict. One entry per reviewer session per role.
- If that session is no longer available, a fresh reviewer takes the same role, reads
  the revised RFD cold, and its entry replaces the old one.
- If author and reviewer cannot agree, the matter is escalated to the project owner.
- An author never removes or edits another session's objection.

Why: only whoever holds an objection resolves it, so nobody passes the check by editing
the log; a replacement reviewer keeps work moving when sessions end.

### The project owner

- **Founding period.** The founding RFDs are those listed in section 11 of the design
  document, including any that a listed RFD splits into. They are of kind `founding` and
  need the owner's explicit approval. The period ends when the founding RFDs are
  committed and the owner has walked through one admitted area over telnet. The design
  names this milestone in advance.
- **After the founding period**, silence is consent: an RFD that meets the registry's
  requirements proceeds without waiting for the owner.
- **Always escalated**, during and after the founding period: accepted RFDs that
  contradict each other; anything that opens a gate; anything an agent judges to stray
  from the vision (RFD 1).
- **Veto.** The owner can veto any RFD at any time. The owner expects to do so rarely,
  mostly early, and only for incoherence with the vision.

### How the owner's approval is recorded for now

- The owner states approval in their own words, in a session or in a pull request
  comment. Only then does an agent fill in `[human_approval]` with `by`, `where` and
  `date`; `where` links the comment or names the session and its date.
- No agent records approval on inference, on silence, or on another agent's say-so.
- This is a registered interim measure, `approval-by-convention` in
  [`registry/back-doors.toml`](../../registry/back-doors.toml). It ends when agents work
  under their own separate identity and branch protection requires the owner's own review
  on founding and gate-opening RFDs. The entry is removed then.

### Discussion from inside the world

Out-of-character discussion in the world and this process are the same conversation: a
resident may draft and discuss an RFD from inside the world. So:

- an RFD drafted in the world is an ordinary RFD under the same rule, and its pull
  request is still the record; in-world discussion meant to count is carried into it;
- a resident who authors or reviews is identified in the review log like any other
  session, and the reviewer rules apply unchanged;
- no step of this process requires being outside the world, except the owner's approval
  while `approval-by-convention` stands.

How residents reach the clearing house is left to the RFDs on front doors, OOC mode and
residents.

## What this leaves open

Later `process` RFDs may add roles, kinds and requirements, or relax them, by editing the
registry. The in-world mechanism for RFD discussion, the bot identity and how sessions
assume it, and the shape of standing reviewer roles are all left to later RFDs.

## Alternatives

- **Write the rule in prose here.** Rejected by the design: every change to reviewers
  would mean editing prose in several places, and the checks could not enforce it.
- **Let the author choose reviewers.** Rejected: an author could leave off the reviewer
  most likely to object. The kind decides.
- **Owner approval for every RFD.** Rejected: it makes the owner's scarce attention the
  bottleneck. The owner approves what the registry requires and vetoes otherwise.

## Open questions

All for the project owner to decide.

- **Who moves an RFD between states, and when**, as proposed above, especially who sets
  `accepted` and `committed`, and who merges the pull request once accepted. The design
  is silent; `AGENTS.md` currently applies the proposal as an interim ruling.
- **How an objection is resolved**, as proposed above. The design is silent; `AGENTS.md`
  currently applies the proposal as an interim ruling.
- **May one reviewer session fill more than one required role?** `rfd-check` counts
  roles and distinct sessions separately, so it allows this whenever the session count
  is met by others.
- **May the registry define a kind that requires no reviews?** `rfd-check` accepts a
  kind with no roles and a minimum of zero. A floor in the checks would put one rule
  outside the registry.
- **Which rule applies to a `process` RFD that edits the registry?** `rfd-check` reads
  the branch's own registry, so such an RFD is checked against the rule it proposes, and
  every existing RFD is re-checked against it too; tightening the rule would fail RFDs
  already committed under the old one.
- **Session identity is self-reported.** Until agents have their own identity, nothing
  verifies a session id beyond what the front matter and pull request say. Is that
  enough until then?
- **Does silence count as consent for escalated matters** other than opening a gate?
- **How a veto is recorded, and how it takes effect** on an RFD already committed.
- **Does "This is play" bind out-of-character project work**, such as a review session?
  RFD 1 leaves this to the owner or to this RFD; the design does not decide it.
