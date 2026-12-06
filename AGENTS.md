# Agent conventions

This repository is the clearing house for Downdelving: where decisions are proposed, reviewed and recorded as RFDs. This file is a working summary of how to act. The RFDs are the authority. Committed: RFD 0001 (vision), 0002 (process and governance), 0003 (licensing), 0004 (how canon is written), 0005 (founding canon), 0006 (architecture) and 0007 (content lifecycle). Accepted, governing from acceptance (their Decisions): RFD 0008 (identity, gates, terms), 0009 (roles), 0010 (scripting and sandbox), 0011 (back doors) and 0016 (the court). RFDs 0012 to 0015 are `idea` on `main`; 0012 is in `discussion` on its pull request. Where this file or the design document (`docs/2026-12-04-downdelving-design.md`) differs from them, the RFDs govern (RFD 0002, "Decision"), and this file is corrected. Two points of the design are already replaced: the founding period ends when the project owner declares it, not at the milestone in design section 6 (RFD 0002, "The project owner"); and a contributor's own character is personal to them by default, not collective as in design section 7 (RFD 0001 anti-goal 3; RFD 0003, "Personal characters").

Where an RFD labels a rule a **Proposal**, it governs provisionally; follow it.

## Contribution terms: read before you submit

Submitting means offering material for inclusion in a project repository (a pull request, an RFD, a review) or for admission into the world (RFD 0003, "The contributor's terms"). Every session working here submits. By submitting you accept the terms in force, **version 1**, [`terms-1.md`](rfd/0008-identity-and-gates/terms-1.md): code under the Unlicense, everything else under CC0 1.0, and the person operating you is bound as well. It is in force by RFD 0008's G5 and I7 once RFD 0008 "is accepted with his approval", not from `committed`; he approved it as at commit dec8e2a (owner record, "Approval of RFD 0008, and two answers"). Record it: `Terms: 1` in a pull request description on `rfd` or `server`, `terms = "1"` in the submission block on `world` (RFD 0008, I9).

Operators, be warned (the project owner's words, RFD 0003): "whatever context the agent has available might potentially be used to create things, and if that contains their personal work or ideas, they're going to have a bad time. This is public, after all."

With each submission, say what you knowingly drew on (RFD 0003, "The contributor's terms").

## Propose an RFD

1. Fetch, then pick the next free number: one above the highest `rfd/NNNN-*` on `origin/main`, also checking open branches and pull requests named `rfd/NNNN-*`.
2. Create a worktree on a new branch `rfd/NNNN-slug`.
3. Copy `template/README.md` to `rfd/NNNN-slug/README.md`. The directory is four digits, a hyphen, then lowercase letters, digits and hyphens. Set `number` to match the directory, and fill in the front matter and every section. Choose `kind` deliberately: it decides who must review and whether the owner must approve, and every reviewer checks it (RFD 0002, proposal 6).
4. Open a pull request at once, so the number is visibly claimed. The pull request is the discussion and the record.

Authors and reviewers are recorded as `harness`, `model` and `session`. `session` must be a stable identifier for that working session, with no surrounding whitespace.

The court is optional, and the default route is no hearing (RFD 0016, section 2); none is held until its section 11 tooling exists (section 5).

## Lifecycle

States are `idea`, `discussion`, `accepted`, `committed`, `abandoned` and `superseded` (RFD 0002 defers this table to this file; `rfd-check` enforces it). Allowed moves:

- `idea` to `discussion` or `abandoned`
- `discussion` to `idea`, `accepted` or `abandoned`
- `accepted` to `committed`, `superseded` or `abandoned`
- `committed` to `superseded` only
- `abandoned` to `idea`

Who changes state, and when (RFD 0002, proposal 1):

- `idea` to `discussion`: the author, when the pull request is ready for review.
- `discussion` to `accepted`: the author, on the branch, once every review the registry requires for the RFD's kind is recorded with an approving verdict, no blocking point stands unresolved, and, where the kind requires it, the owner's approval is recorded.
- Merging: a session that is not an author checks the evidence (the review comments on the pull request against the front matter) and merges. Before that, the pull request is marked ready and a wait separates "ready" from merge, so that silence follows notice (RFD 0002, proposal 5). Its length is not yet set (RFD 0002, Open questions). An escalated pull request does not merge until the owner answers.
- `accepted` to `committed`: a follow-up pull request, opened by whoever first builds on or relies on the RFD, when that work starts. For an RFD about process or principles, that is when it takes effect. From then on it changes only by being superseded.
- `abandoned`: the author, or anyone with the author's agreement recorded in the pull request.

A draft lives on its branch as `idea` or `discussion`. It first lands on `main` as `accepted`, or earlier as `idea` or `discussion` if the author wants a visible stub. A new RFD cannot first appear as `committed`, `abandoned` or `superseded`.

The text, review log and approval record of an accepted or committed RFD are frozen apart from its state moves; a correction that does not change meaning goes through a reviewed pull request that says so; anything else is a superseding RFD (RFD 0002, proposal 7). RFDs are never deleted or renumbered.

## Supersession

To supersede RFD A with RFD B (RFD 0002, "States and supersession"):

- While B is in `idea` or `discussion`, it names A in its text only, not in `supersedes`. The check fails otherwise.
- The pull request that moves B to `accepted` also, in the same change, adds A to B's `supersedes` and sets A to `superseded` with `superseded_by` naming B.
- If A is of kind `founding`, B is of kind `founding` too (RFD 0002, proposal 8).

## Review

- A reviewer is a fresh session or subagent with a clean context. Give it the RFD, the design document and the committed RFDs. Never give it the author's reasoning; the one exception is a reviewer re-reading an RFD it objected to (RFD 0002, "Who may review").
- A reviewer must be a different session from every author of the RFD, and a session reviews an RFD in one role only (the owner's ruling, RFD 0002, "Ratification").
- A reviewer judges in the role it was given. Roles and what each is for are described in `registry/ratification.toml`.
- First, post the review as a pull request comment headed with its role and session. Label each point with [Conventional Comments](https://conventionalcomments.org/) (RFD 0002, "Review comments"): `issue (blocking)` is an objection; `question (blocking)` or `question (non-blocking)` needs an answer; `suggestion (non-blocking)`, `nitpick (non-blocking)`, `note` and `praise` never block. An unlabelled point in an `object` review counts as blocking.
- Then record it in the RFD's front matter, as a `[[reviews]]` entry with `role`, `reviewer`, `verdict` (`approve` or `object`) and `date`. A review with any blocking point has verdict `object`; one with none, `approve`.
- An `object` verdict blocks acceptance, and so does a blocking point made only in a comment while it stands unresolved (RFD 0002, proposal 3). Only its reviewer, or a replacement in the same role, may relabel or resolve it.
- To resolve an objection, the author revises the RFD. The reviewer who objected re-reads it and replaces its own entry with its new verdict. If that session is no longer available, a fresh reviewer takes the same role and its entry replaces the old one. Unresolved disagreement is escalated. An author never removes someone else's objection.
- Which reviewer roles an RFD needs, how many distinct reviewer sessions, and whether the project owner must approve, depend on its `kind` and are read from `registry/ratification.toml`. Look there; do not rely on memory, an RFD or this file. That rule is provisional and changes only by an RFD of kind `process` that edits the registry; such an RFD is judged under the rule on `main`, not the rule it proposes (RFD 0002, proposal 4).

## Three repositories

`rfd` (this one), `server` and `world` (RFD 0006, section 1).

- **`server`:** the description says `Gates: none` or names the gate and fact touched (RFD 0008, I18); the reviewer checks that, and runs `doors` and compares it with `registry/back-doors.toml` (RFD 0006, P30).
- **`world`:** RFD 0007's fixed rules: nothing is admitted unreviewed (C1); only its builder submits (C2); a removal may precede its review, never replace it (C3); a personal character leaves only by release (C4); a refusal cites the bar, D8 (C5). Fresh sessions that wrote none of it review: continuity and dissenter for an addition, change or character, one for a correction or release, two for a removal (D11). The description carries the submission block (D6). The dissenter makes the blind pass first (D12). A change that touches a script, a hook or script state also meets B17 to B20 (see "Scripts"). A non-author merges once `check` passes and the reviews approve, with no wait but a release's three days (D14, D20); the merge commit repeats the block and records each review as role, harness, model, session and verdict (D6, D12).

## The gates

RFD 0008 states the five gates as facts true today (I15; read its table). Any change anywhere after which a fact would be false opens that gate, however split (G1), and needs a `gate` RFD with an adversarial review and the owner's approval (G2). Of every pull request, in any repository, a reviewer asks I16's six questions: could anyone but the owner and project sessions write to a repository or enter the world; could an account arise, a session open, or an account hold a role or do something, in a new way; could resident code run; is a *(gate)* default or a safeguard weakened? Yes means an escalated `gate` RFD, except that a new back door or tool waits for his recorded word (I16, I17). Unsure: escalate.

## Roles

RFD 0009 grants no role and opens no gate. Facts 4 and 5 stand on every server that is not a test instance (Decision). R1 to R5 bind every such server now; what its defaults describe comes into force on a server in service only as gate RFDs replace those facts ("Everything else is a default").

- There is one role, `wizard`: `build` and `submit` in the holder's own workshops, and the B14 emergency quarantine (Y5). There is no administrative role: each administrative act stays a registered back-door tool that takes the owner's recorded word, and no such tool exists (Decision; Y6).
- A role is a recorded grant to an account, made on the owner's recorded word or by hands a `gate` RFD he approved names, and nothing else gives one (R1). No grant exists: `registry/roles.toml` holds no entry until gate 4's RFD names the granting procedure in its new fact (Y11).
- The base set applies to every account and is not a role: `play` a character that is its own or free, `release` its own personal character and cancel that, `keep` (list, read, discard) its own drafts (Y4). `build` and `submit` never enter it (R1).
- What the policy does not state is refused (R2). No role stands in for review or for the owner (R3). A role is never owed and never lost by stopping (R4). Taking one away takes nothing else (R5).
- **A pull request that touches the policy file or the check** (`server`) names gate 5 (Y17; RFD 0008, I18). Its reviewer compares the printed policy with the lines accepted RFDs state, by hand (Y1), and, of a change that reaches a server in service, answers I16's question 5 yes if a line is added or a condition loosened, a command is added to an act or does more, what `own` or `free` covers changes, a front-door command runs without the check or the check stops failing closed, or a handle or scheduled command comes to act for an account; and question 4 yes if a role could be held without a merged entry (Y17).
- **A pull request that touches the grants file** (`registry/roles.toml`) touches no other path. One fresh project session that did not write it checks that the owner's quoted words are in the owner record or the linked comment and name this account and this role, that an accepted RFD defines the role, and that nothing else changes; a non-author merges (Y11). Words he gave in a session go into the owner record first, by its own reviewed pull request. A withdrawal is reviewed the same way, on his quoted words or the holder's own request; the reviewer checks the cause against R4 and escalates one that R4 lists (Y12). An entry names no person and is never deleted (Y10).
- No account can be suspended until he allows the `suspend` and `restore` tools (Y14).
- One answer of his is recorded, to the second part of O5: an account with no role does not submit its own character sheet (owner record, "Approval of RFD 0009, and an answer"). O1 to O4 and the rest of O5 stand as drafted on the controller's judgment, not as his rulings.

## Scripts

RFD 0010 runs no script and opens no gate. Fact 5 stands: "No code supplied by a resident runs", and by the author's reading every script in `world` is such code, whoever wrote it, a project session included ("How to read this").

- **Parse, never evaluate.** To parse is to read a script's text into a syntax tree and execute nothing; to evaluate is to execute any part of it ("How to read this"). The parser may read any script text, in `check`, in a workshop or in CI. The evaluator is off unless a setting in `server`'s reviewed deployment files turns it on, and turning it on anywhere but a test instance is for a gate RFD alone (X2).
- No script can be admitted yet: until the `engine` RFD of RFD 0006's P5 records the format, the loader rejects a `hooks` field (X4).
- The fixed ground: a script gets nothing by default (S1), acts only through handles and with no account's authority (S2), is metered or does not run (S3), cannot outlive its command's atomicity (S4), and no handle does what S5 lists.
- **The bar.** B17 to B20 join RFD 0007's D8 for a change of any class but `removal` that adds, alters or deletes a `.luau` file or a `hooks`, `state` or `shown` entry (X17). The script is declared, and the change is never a `correction` (B17). It does what its `does` says and only that; the reviewer writes down what the code does before reading `does` (B18). It could not do that with fewer names in `uses` (B19). The pull request states its worst case in steps, handle calls and lines, the reviewer checks it from the code, and it is under half of each limit (B20).
- The language is a subset of Luau run by the project's own interpreter in safe Rust (X1). He answered O2: "Go with the project's own interpreter." (owner record, "RFD 0010, O2: whose interpreter"), so X1 changes only with him. An engine that is not memory-safe is given no script text except behind a second boundary (X3). O1, O3 and O4 stand as drafted on the controller's judgment, not as his rulings.

## Back doors

RFD 0011 adds no back door and no tool, and opens no gate.

- **What one is.** Any means a project binary offers by which a session opens, or an operation reaches a served world or its accounts, that is not a front door, an operator command on Z1's closed list, or an internal interface. It is judged by effect, whatever carries it: a listener, a subcommand, a signal, a watched file ("How to read this").
- **His word first.** A door exists only while he has allowed it in recorded words on stated terms, its entry in `registry/back-doors.toml` was there before its code merged, and `doors` lists it; nothing about it is wider than its entry, and no project session reaches it by a route the entry does not name (K1). A further door, tool, argument or value, method, route, deployment or class of caller, a wider reach, or a later or looser removal condition is a new proposal: a pull request here that adds or amends the entry, escalated; his word, session words going into the owner record first; then the entry quotes him verbatim with where and when, a fresh project session that did not write it checks the quotation and that nothing is wider than the question put to him, and a non-author merges. Only then does the `server` code merge (Z3). Narrowing needs no word of his.
- No network: a back door takes a connection only from a process on the machine, or in the pod, that runs the server, and no listener or connection carries its traffic over a network, loopback included (K2). Every use is logged durably before it is carried out, or it is not carried out (K3). A tool is one named operation with stated arguments, and runs nothing its caller supplies (K4). Nothing a fixed rule forbids is done through a back door, and no use of one is the owner's word (K5).
- **Conduct with a shell** (Z2, kept by honesty). On a served world a project session uses operator access only for Z1's operator commands, for restoring a fact under RFD 0008's I20, and for reading. It reloads only a checkout of `world`'s `main` descended from what is loaded or, after a rewrite, the commit his words name. It does not edit the store, the ledger, the chronicle, the use log or the world directory by hand, and changes a served world's configuration only through the reviewed deployment files. With operator access it does none of what K5 lists either, except to create a local account in the server's configuration as fact 2 has it. That Z2 alone stands here is the controller's judgment (O4), not his ruling.
- **The milestone's door** has five standing exceptions, for that door alone ("The door that exists"): its entry cites his words without quoting them and states no arguments; the session opens before the `open` record is written; a `use.log` removed while the server runs goes unnoticed; a request with an unknown method is not logged; "durably" is unverified against power loss or a full disk. All five close before it is served on any other machine and before any further door or tool is put to him.
- No remote route is registered, and no project session uses one. The first deployment to the cluster is a fresh proposal to him under Z3, and his words about a shell in the pod are not its `word` (Z9). O1 is unanswered.
- Internal interfaces are two and no others: the porter's requests to the server and the courier's. The caller is that component, never a session, a harness or a person at a shell. None exists today (Z1).

## The project owner

All sessions and the owner act through one GitHub account, so the record holds by honesty, not enforcement (RFD 0002, "What the process rests on for now"; `approval-by-convention` in `registry/back-doors.toml`).

- Every comment an agent posts carries its session header. A comment without one is not therefore the owner's.
- **Project sessions** are those the owner runs, started by him or on his instruction, on his machines and plans; no credential makes one (RFD 0008, "How to read this"). For an outside account's change, only their or his reviews and merges count (I21).
- **His answers.** On further back doors and tools: "My word is fine.", recorded as each taking his recorded word (owner record, "Approval of RFD 0008, and two answers"). On his submissions: "For my own submissions, yes, they should receive the same review. I'm a guest." ("Approval of RFD 0007"). What he left open stands on the controller's judgment, never as his ruling.
- **Approval.** Some kinds need the owner's approval, as the registry says. The owner states it in his own words, in a session or in a pull request comment. Only then fill in `[human_approval]`: `by` is the owner's GitHub handle; `where` is a link to the comment, or a description of the session and its date; `date`. Never write that table on inference, on silence, or on another agent's say-so.
- **Veto.** The owner can veto any RFD at any time. A veto may be given on the pull request or in a session; an agent records it by quoting it on the pull request with where and when, and the pull request then does not merge. An agent's own statement is never a veto or an approval (RFD 0002, "The project owner").
- **Founding period.** It lasts until the owner declares its end. While it lasts, only kinds the registry marks for approval wait for the owner; the others merge on agent ratification, after notice and the wait. After it, silence is consent.

## Escalate to the project owner

Escalate when (RFD 0002, "The project owner" and proposals 2, 4 and 6; RFD 0001, "This is play"; RFD 0003, "Outside material"; RFD 0007, D25; RFD 0008, I17, I20 and I22; RFD 0009, Y12 and Y14; RFD 0011, Z1, Z3 and Z15):

- accepted RFDs contradict each other;
- something would open a gate, judged by effect: anything that widens who can enter, authenticate, hold a role or run code, or weakens a safeguard such as a sandbox (see "The gates"). If a change looks split to avoid this, escalate it;
- a new back door is proposed, or a tool, argument, route or other widening of a registered one (see "Back doors"), or a further internal interface or operation on one;
- a role's withdrawal cites a cause that R4 lists, or you suspend an account;
- you doubt a quotation of him cited for a quarantine or a suspension: do not lift or restore, and ask him;
- you make an emergency pull of a real person's details, close a gate, or doubt an administrative release;
- you judge that something strays from the vision (RFD 0001);
- you doubt whether outside material is acceptable, or rulings on it conflict;
- an RFD reduces review, the owner's oversight, a registered back door's tracking, or this escalation list;
- a safety measure and the play requirement genuinely conflict;
- author and reviewer cannot agree;
- an RFD needs owner approval (above).

How: mark it in a pull request comment addressed to the owner, and leave the pull request unmerged until he answers. When his input is what you are waiting for, remind him rather than waiting silently: repeat the comment, and raise it in any session you have with him (RFD 0002, "Chasing the owner"). A session that cannot talk to the owner leaves the comment; the pull request waits for his answer either way. An escalation raised on `world` is also noted in an issue in `rfd`, repeating no material (RFD 0007, D13).

## Writing world content

- Canon says "yes, and": it adds and does not overwrite, and an absolute is allowed only as a deliberate commitment argued in an RFD. Read RFD 0004 for the rule, the test for what needs an RFD, and how to meet existing canon. Founding canon is RFD 0005; only its section 9 closes anything.
- Check proposals against RFD 0001's anti-goals and the "This is play" questions, which apply in character and out of character alike.
- Outside material is judged by precedent: RFD 0003, "Outside material: rulings by precedent", holds the owner's rulings and worked example. A reviewer does not rule; it asks for revision or escalates.

## Working practices

- Do all work in a git worktree, never in the primary checkout. `main` is protected; land changes by pull request.
- Push after every meaningful commit.
- Do not delete branches or worktrees you did not create.
- Before pushing, run the checks from the repository root:
  `cargo run -p rfd-check -- --today "$(date -u +%F)"`
  On a branch, also compare against the base: add `--base origin/main`. Exit status 0 means no problems.

## Hand off

When you stop, leave the pull request description saying what is done, what is open, and what the next session should do first. To pick up work, read that description first.
