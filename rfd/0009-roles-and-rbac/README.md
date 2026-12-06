+++
number = 9
title = "Roles and RBAC"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-roles-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-roles-generalist" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-roles-dissenter" }
+++

# Roles and RBAC

## Decision

**This RFD grants no role and opens no gate.** RFD 0008's facts 4 and 5 stand on every server that is not a test instance: "No account holds wizard mode or any other role", and "An account can do only what a door under fact 3 offers on the terms he allowed". Only an accepted RFD of kind `gate`, under RFD 0008's G2, replaces either. This RFD designs the roles, the check and the records, to be built and exercised in a test instance, so that those RFDs have something exact to cite.

If accepted, it fixes five things (R1 to R5) and adopts the rest as defaults (Y1 to Y18), replaceable within stated limits. It defines two roles, `wizard` and `warden`, and a base set that every account has and that is not a role.

**It changes no accepted default.** It answers what is handed to it: 0006 P18, P27 and section 8 (the policy; who may reload, quarantine and redact); 0007 D29 (which role holds each act); 0008 I1, I15 and "What this leaves open" (role names, roles, suspension); 0010 X8 and X12 (who clears a trip; which roles may bind which handles). It names no role that rules on outside material (RFD 0003), none that decides an administrative release (0008 G6), and no new hand or ground for removal before review (0007 D24, D25).

**Kind.** `founding`, as the stub and design section 11 have it. R1 to R5 should change only with the project owner and a superseding RFD, which that kind gives (RFD 0002, proposal 8). It is not `gate`: 0008 G2 asks that kind of an RFD that replaces a fact, and 0008's rule for kinds asks it of one that replaces a *(gate)* default. This RFD does neither. Both kinds need the same two reviews and his approval (`registry/ratification.toml`), so the choice avoids nothing. RFD 0010 chose the same way.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0008, 0010 and 0016, the [owner record](../../docs/2026-12-04-owner-record.md), and `server` at commit c604a41. No approval is recorded.

## Why

Roles and RBAC are step 5 in the order of work (design section 10). `server` today has one character, no accounts, no roles and no check: a session is attached to "the one played character, since there are no accounts" (`crates/core/src/lib.rs`). Accepted RFDs already leave acts to whoever this RFD names, and the RFDs for gates 4 and 5 cannot state a new fact until there is a design to state it in.

## How to read this

**Settled** marks what the design, an accepted RFD or the project owner's recorded words already fix, with the source. Each quotation of him is exact and sourced; nothing else here is his. "0006 P18" is RFD 0006's proposal P18.

**Settled, and not decided again:**

- "Wizard mode is a role granted to individual accounts" and "Wizard mode has RBAC; details decided as we go" (design section 8). "A wizard builds freely in a private workshop that is not connected to the world", and admission needs review (section 7).
- "Every command from a door passes one check: this account, with these roles, doing this to that" (0006 P18), "with its policy as data" (0006 section 8).
- An account is not a person (0008 G3). No administrative act moves a role from one account to another, or lets anyone act as an account whose credential they do not hold (0008 G6).
- For a change an outside account submitted, a required review or a merge counts only from a project session or the project owner (0008 I21).
- No role admits content (0007 C1) or submits another's draft (C2). A personal character leaves its contributor only by release (C4).
- A script acts "with no account's authority", and no handle acts as an account (0010 S2, S5).
- "Measures that protect the world, its hardware or other residents" are not judged by RFD 0001's play questions, and "suspending a resident for abuse" is one. A proposal that penalises stopping fails them; RFD 0001's own example is a wizard who loses wizard mode for not building.

Terms.

- A **role** is a named set of lines of the policy, held by an account. Three other things are called roles and are not meant here: a reviewer's role (`registry/ratification.toml`; 0007 D11), a seat in the court (RFD 0016), and a part in a story. A session takes one of those up for one pull request or hearing. No account holds it.
- An **act** is a named operation the check can decide. A **line** is one entry of the policy: who, act, kind of target, condition.
- The **base set** is the lines that apply to every account. It is not a role, so fact 4 can be true of an account that can `look`.
- *Project session*, *test instance*, *pass* and *porter* are as RFD 0008 defines them.

### The fixed ground

Only these five are fixed. Changing one takes a superseding founding RFD (RFD 0002, proposal 8), escalated.

- **R1. A role is a recorded grant to an account, and nothing else gives one.** An account holds a role only by a grant recorded as this RFD or a successor says, made on the project owner's recorded word or by hands that a `gate` RFD he approved names. No role is held by default, by inheritance, by authorship, standing or time, by a script, or by any act of an account in the world. No line of any role grants or lends a role. This RFD makes no grant.
- **R2. What the policy does not state is refused.** A front door carries out a session's command only if a line of the policy allows that act, on that target, to every account or to a role the account holds. A back door offers only what the project owner allowed (0008, fact 5). No line allows everything, no role includes another, and no line lets an account act as another account. A script holds no role: the check is not asked about a run, and a handle is not asked who set it off (0010 S2).
- **R3. No role stands in for review, or for the project owner.** No role admits content, changes what is admitted, merges, or makes a review count. A role-holder's submissions meet the same bar and the same reviewers as anyone's, and holding a role is never a ground in a review. No role approves, vetoes, opens a gate, allows a back door or puts terms in force. Those are his recorded words, and no account, his own included, speaks them by holding a credential.
- **R4. A role is offered, never owed, and never lost by stopping.** Holding a role creates no duty, quota or schedule. No absence, idleness, lack of use, declined request or vote, and no outcome of a review of its holder's work, withdraws or suspends a role or an account. A holder may have a role withdrawn at their own request and loses nothing else by it.
- **R5. Taking a role or a session away takes nothing else.** Withdrawal and suspension end sessions or stop lines applying. They release no character, delete or submit no draft, close no pull request and move nothing to another account (0007 C2, C4; 0008 G6).

Why these: R1 and R2 are what gates 4 and 5 measure. R3 keeps a role from becoming a way round 0007 C1 or 0008 G3. R4 and R5 protect a holder from losing something by stopping, or more than the role by losing it.

### Everything else is a default

**Y1 to Y18 are Proposals: defaults** that govern provisionally once this RFD is accepted, as RFD 0008's do. Each is marked *(gate)*, *(process)* or *(engine)*. All are untested. What they describe comes into force on a server in service only as gate RFDs replace facts 4 and 5.

Six limits.

- A replacement that touches R1 to R5 is not a replacement.
- RFD 0008's rule for kinds applies: an RFD replaces a default only if it is of the kind the default is marked with and names it in its Decision, or is handed the matter by number. A `gate` RFD that replaces a *(gate)* default is escalated and waits for the project owner.
- Whatever the mark, a replacement that by its effect opens or widens a gate, weakens a safeguard or reduces the owner's oversight is escalated and needs him (RFD 0002, proposals 4 and 6).
- **The envelope.** Once a gate RFD has replaced fact 4 or fact 5 by citing these defaults, what it cited is the envelope. A change after which any account or role could do what it could not, or hold a role another way, would make that RFD's fact false and goes through G2 again, whatever the default's mark. Removing a line, a role or a grant, or tightening a condition, stays inside.
- A default that records the project owner's answer, to O1 to O5 or any later question, changes only with him.
- A replacement shows that RFD 0005's fixed rules, 0006 A1 to A6, 0007 C1 to C5, 0008 G1 to G6 and 0010 S1 to S5 still hold.

A `process` or `engine` RFD needs no approval from the owner, which reduces his oversight; this is escalated (O1).

## Proposal

### 1. The check

**Y1. The policy** *(engine)*. The policy is one file in `server`'s reviewed deployment files, where 0008 I18 puts every setting that carries a fact. Each line names: the base set or one role; one act; one kind of target; and its conditions, from a closed list.

- `own`: the target is the account itself, or a workshop, draft or personal character bound to it.
- `free`: a pooled character no other account holds (0007 D19).
- `ground`: the command names one ground from a list fixed in the line.
- `cited`: the command carries a reference (an issue, a pull request, a merged commit). The server checks that it is present and records it with the act in the chronicle (0006 P14). It cannot check that it is true.

There is no wildcard and no pattern. A role name the policy does not define gives nothing. A command of the binary prints the policy it would apply, as `doors` prints the back doors. Whoever reviews a `server` pull request compares that output with the lines accepted RFDs state, by hand; nothing automates it.

**Y2. The check** *(engine)*. RFD 0012 names the commands; each front-door command is listed under exactly one act. Before the built-in part of a command runs (0006 P1), the loop asks whether a line of the base set, or of a role the account holds, allows this act on this target under its conditions. A suspension (Y14) refuses every command, or sets the account's roles aside. If no line allows it, the command is refused and nothing changes. A refusal says which act was refused, and nothing about any other account.

Role names reach the server from one place, the grants file (Y10). A role name in a pass, a door's request, a command or the server's own configuration is ignored. The names are "supplied when a session opens" (0006 section 8) and read again whenever the grants file reloads, so a withdrawal reaches open sessions.

**Y3. What the check does not cover** *(engine)*. Stated so that nobody mistakes the policy for the whole of access control.

- *A run.* A hook that follows a command (0010 X6) runs whatever roles the commander holds, through its own handles (0010 X12).
- *The schedule.* A scheduled command (0006 P31) comes from no door and no account. What may be scheduled is for RFDs 0010 and 0013; no act here schedules anything.
- *A back door.* Its tools are offered on the terms the project owner allowed in recorded words (0008 fact 5, I17), not by the policy.
- *The operator.* Whoever has a shell as the server's user can signal a reload, read the store and edit files. He has said, of his own way in: "I will need to retain some ability to access this for administrative purposes" (owner record, "Approval of RFD 0008, and two answers"). No line binds it.
- *The repositories.* Who can push, review or merge is 0008's fact 1a and RFD 0014's. The direct route (0007 D7) passes no check here.

### 2. The roles

The list is as short as the accepted RFDs need. **Settled:** `wizard` exists (design section 8).

**Y4. The base set** *(gate)*. Every account, with no role:

| Act | Target | Condition | Source |
|---|---|---|---|
| `play` | a character | `own`, or `free` | 0007 D16, D19 |
| `release`, and cancelling it | a personal character | `own` | 0007 C4, D20 |

`play` is attaching and the commands of play RFD 0012 defines. Release is in the base set so that withdrawing a role can never trap a character (0007 C4). Without `wizard` an account has no workshop, so it submits no sheet and plays pooled characters only (O5).

**Y5. `wizard`** *(gate)*. For building. Apart from D25's emergency quarantine, it acts in the holder's own workshops and nowhere else.

| Act | Target | Condition | Source |
|---|---|---|---|
| `build` | a workshop and its draft | `own` | design section 7; 0007 D1 to D3 |
| `submit` | a draft | `own` | 0007 C2, D4 |
| `quarantine` | identifiers | `ground`: 0007 B14 only | 0007 D25 |

**Reading, the author's:** D25's "Any account that may submit" is an account with the `submit` line. In the admitted world a wizard's character is a character like any other, and the role gives it nothing (0007 K5). That is less than the classic "wizard" powers of design section 2, and is what section 7 already decided.

**Y6. `warden`** *(gate)*. The hands for administrative acts that accepted RFDs give to the project owner or to project sessions. It exists so that those acts can pass the one check through an authenticated door, and need not each be a back-door tool (design section 9: back doors are "removed as soon as possible"). It decides nothing but what those RFDs, and Y9 and Y14 here, leave to a project session.

| Act | Target | Condition | Who decides | Source |
|---|---|---|---|---|
| `quarantine` | identifiers | `cited`: his instruction, quoted | the owner | 0007 D24 |
| `lift` | a quarantine | `cited`: his words; or, for one made under D25, both reviews | the owner; D25's reviewers | 0007 C3, D24, D25 |
| `redact` | drafts, holding, identifiers | `cited`: his decision | the owner | 0007 C3; 0006 P29 |
| `load` | a commit not descended from the loaded one | `cited`: his instruction | the owner | 0006 P8, P29 |
| `notice` | a personal character | `cited`: the issue quoting him | the owner | 0008 I22, step 3 |
| `suspend`, `restore` | an account | Y14 | Y14 | Y14 |
| `clear` | a tripped script | `cited`: an issue saying why | the warden | 0010 X8; Y9 |

`warden` is granted only to an account that the project owner's grant states is run only by his project sessions. The role proves nothing (0008 G3): an act counts as a project session's because the session is one, not because its account is a warden. A warden holds no `build`, `submit` or B14 `quarantine` line. Ordinary reloading needs no act: the courier follows `main` (0006 P8).

**Y7. Absent on purpose** *(gate)*.

- *A role that rules on outside material.* Rulings stay the project owner's (RFD 0003). A ruling is words in the precedent list, not a command, so no role of this kind could carry one. An RFD that names a ruler needs him, and says how a ruling is known to be that ruler's, given G3.
- *A role that decides an administrative release.* He decides each case (0008 G6, I22). `notice` only records his instruction.
- *A reviewer or merger role.* Whose reviews count is 0008 I21's and the registries'. The "standing reviewer roles" of design section 6 are reviewer's roles, for a `process` RFD.
- *A further hand or ground for removal before review.* 0007 D24 and D25 stand as they are.
- *A role that grants roles, an administrator that holds everything, tiers of builder, an owner or maintainer of an area* (R1, R2; 0007 D27).
- *Any line that reads another account's workshop, draft, sessions or DID, moves or changes a character in the admitted world, or acts as another account* (0007 D1; 0008 I1, G6).
- *A role that attaches to an unplayed being.* RFD 0013 names it, in this RFD's form.

### 3. Hooks, handles and trips

**Settled:** "scripts ... touch the world only through handles they were given, so that RBAC reduces to which handles a role receives" (design section 5, a call). A script acts as the place it is bound to (0010 X12).

**Reading, the author's.** After 0010 S2 no role receives a handle at run time: a role cannot lend a script authority, and a script cannot borrow one. What a role could still decide is which handles a holder's submitted hook may name in `uses`.

**Y8. No handle is reserved to a role** *(gate)*. Once hooks can be admitted at all (0010 X4), any account that may submit may submit one whose `uses` holds any of 0010 X11's four handles. The bar decides (0007 D8, with B17 to B20 from 0010 X17), for every submitter alike. Why: an admitted hook belongs to the collective and runs the same whoever wrote it; the author "has no special privilege" (design section 7); and the direct route passes no check that could enforce a reservation. An RFD that adds a handle (0010 X11) may reserve it to a role. It then says where that is checked, for both routes.

**Y9. Clearing a trip** *(engine)*. 0010 X8 leaves this here. A warden may `clear` a tripped script, citing an issue in this repository that says why; the chronicle records it. It is meant for the innocent script X8 describes, tripped by a kill, and for a fault since fixed in the engine. A script cleared wrongly fails again and trips again, and each failed run leaves no change (0010 S4). A builder repairs a script by submitting new text, which clears the trip on reload.

### 4. Holding a role

**Y10. The record** *(process and engine)*. Grants are kept in `registry/roles.toml` in this repository. An entry gives the account identifier (0008 I1; never a DID or a handle), the role, the project owner's words verbatim, where and when he said them, and the date. Nothing in it names a person. An entry is never deleted: a withdrawal adds its date and its cause to the entry.

The courier follows this repository's `main` for that file as it follows `world`'s: fast-forward only (0006 P8). It hands the server the grants at a named commit. If the file does not parse, or GitHub cannot be reached, the server keeps the last set it loaded and reports. The file is not live state, so a restore does not change it. `rfd-check` should refuse a malformed file; that check does not exist.

**Y11. Granting** *(gate)*. Every step would make fact 4 false today, so none is taken until gate 4's RFD names this procedure in its new fact. After that a grant is a use of the gate, not an opening (0008 I17).

1. The project owner names the account by identifier and the role, in his own words, in a session or a pull request comment. For `warden` he also states that only his project sessions run the account.
2. A project session opens a pull request on this repository that adds the entry, quoting him.
3. One fresh project session that did not write it checks: that the quotation is his, names this account and this role, and is in the owner record or the linked comment; that an accepted RFD defines the role; that the account holds no role Y15 keeps apart from it and is not suspended; and that the pull request changes nothing else.
4. A session that is not its author merges.
5. The courier fetches, and the role applies from the account's next command.

If anyone stops before step 4, nothing is granted, and any project session may take the pull request up. If the project owner is away, nothing is granted. Nobody is asked to accept: a grant creates no duty (R4).

**Y12. Withdrawing** *(gate)*. A role is withdrawn by a pull request that marks the entry, reviewed and merged as in Y11, on one of two causes: the project owner's recorded words, quoted; or the holder's own request, cited, which needs no word of his because it only narrows. How a request made inside the world reaches this repository is RFD 0012's. Where a withdrawal should not wait for a merge, a project session first suspends the account's roles (Y14). To hold the role again takes a new grant. A wizard's drafts are kept (0007 D2) and cannot be reached or submitted until then; that is the cost.

Each `warden` entry carries a `review_by` date, three months after the grant (a guess), as a back-door entry does. On that date a project session puts the list of wardens to the project owner. Nothing is asked of the holder, and nothing lapses if nobody does it (R4).

**A holder who stops** keeps the role. The pass expires (0008 I4) and the role does not. The cost: roles gather on accounts nobody uses, and each is one sign-in from use.

**Y13. The switch** *(gate)*. Roles are off unless a setting in `server`'s reviewed deployment files turns them on. Off, the server reads no grants file, gives every session no role names, and applies the base set alone. Turning it on anywhere but a test instance would make fact 4 false, and is for a gate RFD alone. Turning it off is the way back G2 asks of that RFD: any project session may do it, and reports.

### 5. Suspension

**Settled:** RFD 0008 leaves suspension here. A project session may already revoke an account's passes (0008 I4) and close a gate (I20).

**Y14. Suspension** *(gate)*. A suspension is a permanent record against an account, of one of two extents: `whole` (its sessions end and none opens) or `roles` (its sessions have the base set only).

*Grounds, and no others:*

1. its sessions are harming the server or its hardware;
2. its sessions are harming other residents;
3. it used a line outside its condition, a false citation included (0007 D25: "Misuse is escalated");
4. its credential is believed to be in other hands, and revoking its passes has not ended that.

Never a ground: anything R4 lists; what its submissions say or how their reviews went (0007 C3: "A removal is not a judgement on the contributor"); disagreement.

*The walk.*

1. The project owner, or a project session on its own judgement, opens an issue in this repository: the account identifier, the ground, what was seen. No person is named and no material is repeated.
2. It gives `suspend` through a door the facts allow: as a warden, or, until one exists, through a back-door tool he has allowed (0008 I17). The command carries the extent, the ground and the issue. The server writes the record to the ledger as 0006 P32 writes a binding, in both places or not at all. If it cannot, the session revokes the account's passes instead (0008 I4), and may close a gate (I20). The server's reply says whether a notice under 0008 I22 is pending against a character bound to the account.
3. From the account's next command the suspension applies. Its sessions are told that it is suspended, and the issue's number.
4. The session escalates the issue to the project owner. Where the extent is `whole` and the account has a `release` pull request open (its block names the account, 0007 D6) or a notice pending, it escalates that too, which holds the merge (0007 D14; 0008 I22, step 5), so that no character is released while its contributor is shut out (R5).
5. Two project sessions that did not make the suspension review it on the issue: was the ground one of the four, and was it shown? If both find none, a warden gives `restore`, citing both reviews. If they differ, or both uphold it, it stands and they report to him.
6. He may restore or confirm at any time, in his recorded words. A suspension he made or instructed is restored only by him.

A session that stops after step 1 leaves an issue and no suspension. One that stops after step 2 leaves a suspension that cites its issue, which any project session can take up. A suspension has no term: it ends by `restore` and never by time. It does not withdraw a role (Y12) or remove an allowlist entry (0008 I5).

*What it costs.* Reviewing is taken up, not owed, so a suspension can stand unreviewed. A wrongly suspended account loses that time, and a pooled character it held is free after a day (0007 D19). The system gives it no way to object: it cannot post in a repository (fact 1a) and can reach nobody but him. Suspension reaches one account; an operator's other accounts are unknown to the project (G3).

The ledger gains two record types, suspension and restoring. A6's list is not changed by adding to what the ledger holds, as RFD 0008 added its own. They are asked of the `engine` RFD that 0008 asks for.

### 6. Accounts are not people

**Y15. What separation can and cannot do** *(gate)*. A role is held by an account, and an account stands for whoever holds its credential (0008 G3). So:

- Two accounts are never evidence of two operators. No rule here is satisfied by "a different account". Where independence is needed, only a project session or the project owner supplies it (G3, I21).
- Separation between roles limits what one leaked credential can do, and nothing more. For that reason no account holds both `wizard` and `warden`; Y11's reviewer checks it.
- An operator with several accounts holds each account's roles separately, by separate grants. A limit per account does not bound that operator (0008 I1), and a suspension of one account leaves the others.
- A contributor who loses a credential and is invited afresh is a new account (0008 I22). Its roles do not follow (G6); each takes a new grant.

**Y16. The project owner's account** *(gate)*. **This RFD's choice, not his words.** An account he uses has the base set, and holds a role only by an entry in the grants file, like any account. Nothing is granted to it by being his. To quarantine through a front door himself, as 0007 D24 lets him, that account takes a `warden` grant like any other, or he instructs a session. His authority is his recorded word (R3), and does not pass through an account: whoever holds his account's credential holds that account's lines and nothing of his. He has said of his own submissions: "For my own submissions, yes, they should receive the same review. I'm a guest." (owner record, "Approval of RFD 0007"). That was said of submissions; this RFD does not stretch it to roles, and asks (O2).

### 7. Who does what

0007 D29 names eight acts and leaves each to this RFD.

| Act | Who |
|---|---|
| build, submit | `wizard`, in the world (Y5). By the direct route, whoever fact 1a lets write. |
| review, merge | No role (R3). Fresh sessions, as RFD 0002, the registries, 0007 D11 and D14 and 0008 I21 say. |
| quarantine | The owner's pull: a warden, on his quoted instruction (0007 D24). The emergency pull: an account with `submit`, on B14 alone (D25). |
| lift | A warden, on his words, or on D25's two reviews for an emergency pull (0007 C3, D24, D25). |
| redact | His decision in each case (0007 C3). A warden carries it out. |
| rule | The project owner (RFD 0003). No role. |

**What no role can do.** Beyond R3: decide an administrative release, a history rewrite or the destroying of text; add to the allowlist; grant a role; change the policy; lift, without his words, a suspension or a quarantine he made; spend money or call a model (0006 P3); and anything RFD 0005's fixed rules close. On that last: the only way to `dead` is an open crossing, `dead` has no transition out, and no operation changes a people (0006 section 5). No line here names any of them.

### 8. Keeping a role from growing

**Settled:** a reviewer asks of every change whether "an account could hold a role" or "an account or role could do something it could not" (0008 I16, questions 4 and 5).

**Y17. Where growth hides** *(process)*. Of a change that reaches a server in service, a reviewer answers question 5 yes, and the change waits for G2, when any of these is true, whether or not the policy file changed:

1. a line is added, or a condition loosened;
2. a command is added to an act, or an existing command does more for the same act;
3. what `own` or `free` covers changes, as shared workshops would change it (0007 D1);
4. a front-door command runs without the check, or the check stops failing closed;
5. a handle or a scheduled command comes to act for an account (0010 S5);
6. a `cited` condition is satisfied by something the session itself wrote.

And question 4 yes when a role could be held without a merged entry: a default role at enrolment, a role name read from anywhere but the grants file, an entry merged without his quoted words. A back-door tool that does what a line does is not growth of a role. It is a tool, and takes his recorded word (0008 I17). Every pull request on `server` already says `Gates: none` or names the gate (0008 I18); one that touches the policy file or the check names gate 5.

### 9. What a gate RFD shows of roles

**Y18.** *(gate)*. Beyond 0008 G2 and I19. **The author's reading** of the two lines of design section 8: gate 4 is who holds a role (the grants file, Y11 and the switch), and gate 5 is which lines are in force. Each RFD states its new fact in those terms, quoting the lines or the procedure.

Its adversarial review attacks, at least: a command with no line; `own` and `free`, by reaching another account's workshop, draft or character; a role name from anywhere but the grants file; an undefined role name; the grants file forged, malformed, stale or rewound; a `cited` command with nothing cited; a suspension across a restart and a restore, and one made while the ledger's second copy cannot be written; the switch off; a hook set off by a warden, compared with one set off by an account with no role. The RFD that first admits an outsider shows that suspension was exercised in a test instance, and says who holds `warden`.

### 10. What is untested, and what this costs

- **Nothing here has run.** `server` has no accounts. The three months is a guess.
- **A citation is checked for presence, not truth** (Y1). A warden who lies can quarantine, suspend or redact until someone reads the chronicle. Granting `warden` only to his own sessions' accounts is the whole defence.
- **Two records can disagree:** the policy in `server` and the lines accepted RFDs state. A reviewer compares them by hand.
- **Everything waits for him:** no grant is made while he is away, and a wizard-to-be waits.
- **A withdrawal is as slow as a merge and a fetch.** Suspension covers the gap.
- **A wizard is a builder and no more.** The world gets no in-world wizardry from this RFD.

## What this leaves open

The commands and which act each belongs to, and what the modes permit (RFD 0012). Limits per account, the role that pilots an unplayed being, and whether a resident may schedule (RFD 0013). Which back-door tools are retired once a warden's acts pass a front door (RFD 0011). Who can write to the repositories (RFD 0014). Reserving a later handle to a role, and whether a builder's draft scripts run in their workshop, which if opened is a line of `wizard` (0010 X11, X16). Narrower roles: one that drafts only its own character sheet; tiers of builder. A way for a suspended account to object. Standing reviewer's roles (a `process` RFD). The new facts 4 and 5 and their ways back (their gate RFDs).

Follow-up work, none of which exists: accounts and the check in `server`; the policy file and the command that prints it; `registry/roles.toml` and its check; the courier's second file; the two record types.

## Alternatives

- **A single wizard bit.** The design counts it against adopting a MOO (section 4, approach A).
- **Roles and suspensions both in the ledger, written by a warden.** One record fewer. Rejected: a warden's command would then grant a role, which R1 forbids, on a citation the server cannot check.
- **Roles in a pass.** Rejected: a withdrawn role would live as long as the pass, 30 days (0008 I4).
- **No second role,** every administrative act a back-door tool on his word. Simpler, and it keeps back doors for good (O3).
- **Handles reserved by role from the start** (Y8). Rejected until a handle exists that is worth reserving.
- **Roles that expire unless renewed.** Rejected: a loss by timer (R4).
- **A warden may also make the emergency pull.** Not taken: it would add a hand to 0007 D25.

## Open questions

**The stub's five:** 1, Y4 to Y7; 2, Y8, and Y5 and Y6 for the lines; 3, Y10 to Y13 and Y15; 4, Y7: none here, and a later RFD that names one needs him; 5, Y6's `notice` for the hands, with the decision still his (0008 G6).

**Handed here, and answered:** by RFD 0006, the policy (Y1, Y2) and who may reload, quarantine and redact (Y6); by RFD 0007, D29 (section 7); by RFD 0008, role names (Y2, Y10), roles (section 2) and suspension (Y14); by RFD 0010, X8 (Y9) and X12 (Y8). **Handed on:** see "What this leaves open".

**Not asked again.** Whether a role should quarantine lifted material while he is away, rule on outside material, hear escalations or decide an administrative release was put to him as 0007's O2, O6 and O9 and 0008's O4. Those stand as those RFDs draft them, on the controller's judgement and not as his rulings (owner record); this RFD adds no such role.

**For the project owner.** None is decided here. O1 to O4 are escalations. Each heading names what depends on the answer, and each ends with what stands if he does not answer.

- **O1. The fixed list, and defaults replaceable without him (his oversight; R1 to R5, Y1 to Y18).** A `process` or `engine` RFD needs no approval of his. Is five the right list? *Unanswered:* it stands as drafted.
- **O2. Who grants, and his own account (gate 4; R1, Y11, Y16).** Each grant takes his recorded word naming the account and the role, his own account's included, and nothing is granted while he is away. Would he rather that project sessions grant `wizard` to an account he has invited? *Unanswered:* his word each time; gate 4's RFD asks again with a mechanism to show.
- **O3. A second role (gate 5, a safeguard; Y6).** `warden` lets one credential quarantine, redact and suspend on a citation the server cannot verify. Without it, each of those stays a back-door tool that takes his word. *Unanswered:* `warden` stands as designed and is held by nobody; its first grant and its lines each need him in any case (Y11, G2).
- **O4. Suspension without him (a safeguard, and RFD 0001; Y14).** Any project session may suspend an account on four grounds, with two others reviewing afterwards. A wrongly suspended resident loses that time and can object only to him. Should suspension be his alone, or the grounds differ? *Unanswered:* as drafted.
- **O5. A character without wizard mode (Y4, Y5).** As drafted, an account without `wizard` plays pooled characters only. His words: "a contributor's character should be personal to them by default" (owner record, second set). Should an account with no role be able to draft and submit its own sheet? *Unanswered:* it needs `wizard`, and gate 4's RFD decides who is granted it.
