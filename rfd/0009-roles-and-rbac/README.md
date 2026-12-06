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
verdict = "approve"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-roles-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-roles-dissenter" }

[human_approval]
by = "ndouglas"
where = "Working session, 2026-12-06 (UTC). Asked 'do you approve RFD 0009 as drafted?', the fixed rules R1 to R5 and the question of a role-less account's own character having been put to him and answered just before, the project owner replied 'Approved.' Text approved as at commit cdf3b1f. Recorded whole in docs/2026-12-04-owner-record.md, 'Approval of RFD 0009, and an answer'."
date = "2026-12-06"
+++

# Roles and RBAC

## Decision

**This RFD grants no role and opens no gate.** RFD 0008's facts 4 and 5 stand on every server that is not a test instance: "No account holds wizard mode or any other role", and "An account can do only what a door under fact 3 offers on the terms he allowed". Only an accepted RFD of kind `gate`, under RFD 0008's G2, replaces either. This RFD designs the roles, the check and the records, to be built and exercised in a test instance, so that those RFDs have something exact to cite.

If accepted, it fixes five things (R1 to R5) and adopts the rest as defaults (Y1 to Y18), replaceable within stated limits. It defines one role, `wizard`, and a base set that every account has and that is not a role. It defines no administrative role: each administrative act stays what it is today, a registered back-door tool that takes the project owner's recorded word (Y6).

**It replaces no accepted default.** It answers what RFDs 0006, 0007, 0008 and 0010 hand to it (listed under "Open questions"). It names no role that rules on outside material (RFD 0003), none that decides an administrative release (0008 G6), and no new hand or ground for removal before review (0007 D24, D25). 0007 D20 and 0008 I22 are untouched.

**What it adds to accepted RFDs.** Each is a reading or an addition, and none is in force on a server in service until a gate RFD cites it.

- *A reading of 0007 D25* (Y5): "Any account that may submit" is an account with the `submit` line. So until some account holds `wizard`, no account in the world can make the emergency quarantine, and only D25's repository half is left. RFD 0003's proposal was that "any agent may pull it". That is narrower, and is put to him (O5).
- *A second file for the courier* (Y10), beside what 0006 P3 and P8 give it. Y10 leans on both; an `engine` RFD that replaces either refits it.
- *Two ledger record types* (Y14), beside 0006 P12's table, not in force until an `engine` RFD records them.
- *More for a reviewer to ask* (Y17, beside 0008 I16) *and for a gate RFD to show* (Y18, beside I19). Both only tighten (RFD 0002, proposal 4).

**Kind.** `founding`, as the stub and design section 11 have it. R1 to R5 should change only with the project owner and a superseding RFD, which that kind gives (RFD 0002, proposal 8). It is not `gate`: 0008 G2 asks that kind of an RFD that replaces a fact, and 0008's rule for kinds asks it of one that replaces a *(gate)* default. This RFD does neither. Both kinds need the same two reviews and his approval (`registry/ratification.toml`), so the choice avoids nothing.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0008, 0010 and 0016, the [owner record](../../docs/2026-12-04-owner-record.md), and `server` at commit c604a41. No approval is recorded.

## Why

`server` today has one character, no accounts, no roles and no check: a session is attached to "the one played character, since there are no accounts" (`crates/core/src/lib.rs`). Accepted RFDs already leave acts to whoever this RFD names, and gates 4 and 5 need a design to state their new facts in.

## How to read this

**Settled** marks what the design, an accepted RFD or the project owner's recorded words already fix, with the source. Each quotation of him is exact and sourced; nothing else here is his. "0006 P18" is RFD 0006's proposal P18.

**Settled, and not decided again:**

- "Wizard mode is a role granted to individual accounts" and "Wizard mode has RBAC; details decided as we go" (design section 8). "A wizard builds freely in a private workshop that is not connected to the world", and admission needs review (section 7).
- "Every command from a door passes one check: this account, with these roles, doing this to that" (0006 P18), "with its policy as data" (0006 section 8).
- An account is not a person (0008 G3). No administrative act moves a role from one account to another, or lets anyone act as an account whose credential they do not hold (0008 G6).
- No role admits content (0007 C1) or submits another's draft (C2). A personal character leaves its contributor only by release (C4).
- A script acts "with no account's authority", and no handle acts as an account (0010 S2, S5).
- A further back door, or a further tool on one, takes his recorded word each time: "My word is fine." (owner record, "Approval of RFD 0008, and two answers"; 0008 I17).
- "Measures that protect the world, its hardware or other residents" are not judged by RFD 0001's play questions, and "suspending a resident for abuse" is one. A proposal that penalises stopping fails them; RFD 0001's own example is a wizard who loses wizard mode for not building.

Terms.

- A **role** is a named set of lines of the policy. An account **holds** a role on a server when that server applies the role's lines to it. A reviewer's role (`registry/ratification.toml`; 0007 D11) and a seat in the court (RFD 0016) are not meant: no account holds those.
- An **act** is a named operation the check can decide. A **line** is one entry of the policy: who, act, kind of target, condition.
- The **base set** is the lines that apply to every account. It is not a role.
- *Project session*, *test instance*, *pass* and *porter* are as RFD 0008 defines them. An **account** is always one in the sense of 0008 I1, never a GitHub account.

### The fixed ground

Only these five are fixed. Changing one takes a superseding founding RFD (RFD 0002, proposal 8), escalated. Like RFD 0008's facts, they bind every server that is not a test instance.

- **R1. A role is a recorded grant to an account, and nothing else gives one.** An account holds a role only by a grant recorded as this RFD or a successor says, made on the project owner's recorded word or by hands that a `gate` RFD he approved names. No role is held by default, by inheritance, by authorship, standing or time, by a script, or by any act of an account in the world. So no line of the base set gives `build` or `submit` on any target, nor any act that a role's line gives on the same kind of target under the same condition. No line of any role grants or lends a role. This RFD makes no grant.
- **R2. What the policy does not state is refused.** A front door carries out a session's command only if a line of the policy allows that act, on that target, to every account or to a role the account holds. A back door offers only what the project owner allowed (0008, fact 5). No line allows everything, no role includes another, and no line lets an account act as another account. A script holds no role: the check is not asked about a run, and a handle is not asked who set it off (0010 S2).
- **R3. No role stands in for review, or for the project owner.** No role admits content, changes what is admitted, merges, or makes a review count. A role-holder's submissions meet the same bar and the same reviewers as anyone's, and holding a role is never a ground in a review. No role approves, vetoes, opens a gate, allows a back door or puts terms in force. Those are his recorded words, and no account, his own included, speaks them by holding a credential.
- **R4. A role is offered, never owed, and never lost by stopping.** Holding a role creates no duty, quota or schedule. No absence, idleness, lack of use, declined request or vote withdraws or suspends a role or an account, and no judgement of the quality of its holder's work does. A holder may have a role withdrawn at their own request and loses nothing else by it.
- **R5. Taking a role away takes nothing else.** Withdrawal and suspension stop lines applying. They release no character, and never stop a contributor from cancelling a release or showing that a credential is not lost. They delete or submit no draft, close no pull request and move nothing to another account (0007 C2, C4; 0008 G6).

### Everything else is a default

**Y1 to Y18 are Proposals: defaults** that govern provisionally once this RFD is accepted, as RFD 0008's do. Each is marked *(gate)*, *(process)* or *(engine)*. All are untested. What they describe comes into force on a server in service only as gate RFDs replace facts 4 and 5.

Six limits.

- A replacement that touches R1 to R5 is not a replacement.
- RFD 0008's rule for kinds applies: an RFD replaces a default only if it is of the kind the default is marked with and names it in its Decision, or is handed the matter by number. A `gate` RFD that replaces a *(gate)* default is escalated and waits for the project owner.
- Whatever the mark, a replacement that by its effect opens or widens a gate, weakens a safeguard or reduces the owner's oversight is escalated and needs him (RFD 0002, proposals 4 and 6).
- **The envelope.** Once a gate RFD has replaced fact 4 or fact 5 by citing these defaults, what it cited is the envelope. A change after which any account or role could do what it could not, or hold a role another way, would make that RFD's fact false and goes through G2 again, whatever the default's mark. Removing a line, a role or a grant, or tightening a condition, stays inside. Removing a remedy does not open a gate but weakens a safeguard, and is escalated: the base set's `release` and `keep`, the B14 `quarantine`, the `restore` and lift tools.
- A default that records the project owner's answer, to O1 to O5 or any later question, changes only with him.
- A replacement shows that RFD 0005's fixed rules, 0006 A1 to A6, 0007 C1 to C5, 0008 G1 to G6 and 0010 S1 to S5 still hold.

A `process` or `engine` RFD needs no approval from the owner, which reduces his oversight; this is escalated (O1).

## Proposal

### 1. The check

**Y1. The policy** *(engine)*. The policy is one file in `server`'s reviewed deployment files, where 0008 I18 puts every setting that carries a fact. Each line names: the base set or one role; one act; one kind of target; and one condition from a closed list.

- `own`: the target is the account itself, or a workshop, draft or personal character bound to it.
- `free`: a pooled character no other account holds (0007 D19).
- `ground`: the command names one ground from a list fixed in the line.

The file also lists the commands under each act. There is no wildcard and no pattern. A role name the policy does not define gives nothing. A command of the binary prints the policy it would apply, commands included, as `doors` prints the back doors. Whoever reviews a `server` pull request compares that output with the lines accepted RFDs state, by hand; nothing automates it.

**Y2. The check** *(engine)*. RFD 0012 names the commands; each front-door command is listed under exactly one act. Before the built-in part of a command runs (0010 X6, step 2), the loop asks whether a line of the base set, or of a role the account holds, allows this act on this target under its condition, and whether a suspension sets that line aside (Y14). If not allowed, the command is refused and nothing changes. A refusal says which act was refused, and nothing about any other account.

On a server in service, role names reach the server from one place, the grants file (Y10). A role name in a pass, a door's request, a command or the server's own configuration is ignored. The names are "supplied when a session opens" (0006 section 8) and read again whenever the grants file reloads, so a withdrawal reaches open sessions.

**Y3. What the check does not cover** *(engine)*.

- *A run.* A hook that follows a command (0010 X6) runs whatever roles the commander holds, through its own handles (0010 X12).
- *The schedule.* A scheduled command (0006 P31) comes from no door and no account. What may be scheduled is for RFDs 0010, 0012 and 0013; no act here schedules anything.
- *A back door.* Its tools are offered on the terms the project owner allowed in recorded words (0008 fact 5, I17), not by the policy.
- *The operator.* Whoever has a shell as the server's user can signal a reload, read the store and edit files. Asked whether his own way in should wait for a gate RFD, he said: "Yes, but I will need to retain some ability to access this for administrative purposes, I would think. Even if that's kubectl shelling into the pod or something. Sound reasonable?" (owner record, "Approval of RFD 0008, and two answers"). No line binds such access.
- *The repositories.* Who can push, review or merge is 0008's fact 1a and RFD 0014's. The direct route (0007 D7) passes no check here.

### 2. The roles

**Settled:** `wizard` exists (design section 8).

**Y4. The base set** *(gate)*. Every account, with no role:

| Act | Target | Condition | Source |
|---|---|---|---|
| `play` | a character | `own` | 0007 D16 |
| `play` | a character | `free` | 0007 D19 |
| `release`, and cancelling it | a personal character | `own` | 0007 C4, D20 |
| `keep`: list, read and discard | a draft | `own` | 0007 D2; R4, R5 |

`play` is attaching and the commands of play RFD 0012 defines. `release` and `keep` are here so that withdrawing a role never traps a character or a draft: a former wizard can still read their drafts, and so copy them out, and discard them, and cannot edit or submit them.

**R1's test, applied.** `build` and `submit` never enter the base set: that would give every account wizard mode while fact 4 still read true. Any other line moves from a role to the base set only by leaving the role, by a `gate` RFD that needs him (0008 I16, question 5).

Without `wizard` an account has no workshop, so it submits no sheet and plays pooled characters only (O5).

**Y5. `wizard`** *(gate)*. For building. Apart from D25's emergency quarantine, it acts in the holder's own workshops and nowhere else.

| Act | Target | Condition | Source |
|---|---|---|---|
| `build` | a workshop and its draft | `own` | design section 7; 0007 D1 to D3 |
| `submit` | a draft | `own` | 0007 C2, D4 |
| `quarantine` | identifiers | `ground`: 0007 B14 only | 0007 D25 |

**Reading, the author's:** D25's "Any account that may submit" is an account with the `submit` line (design section 7; 0007 D4). The Decision states what that costs. In the admitted world a wizard's character is a character like any other, and the role gives it nothing.

**Y6. Administrative acts have no role** *(gate)*. Accepted RFDs give some acts to the project owner, or to a session on his instruction. Each stays what it is today: something the operator does on the machine, or a registered back-door tool, which takes his recorded word on stated terms (0008 I17). No tool for any of them exists yet.

| Act | Who decides | Source |
|---|---|---|
| quarantine, for the owner's pull | the owner | 0007 D24 |
| lift a quarantine | the owner; D25's reviewers for an emergency pull; for one an agent made without his instruction, its reviewers (a reading of 0007 C3 over D24 step 3; the tool's terms are RFD 0011's) | 0007 C3, D24, D25 |
| redact | the owner, in each case | 0007 C3; 0006 P29 |
| load a commit not descended from the loaded one | the owner | 0006 P8, P29 |
| record an administrative-release notice | the owner | 0008 I22, step 3 |
| suspend and restore an account | Y14 | Y14 |
| clear a tripped script | a project session | 0010 X8; Y9 |

Ordinary reloading needs no act: the courier follows `main` (0006 P8).

A first draft made these the lines of a second role, `warden`. Why not, for a later RFD to answer: no accepted RFD asked for it; it retires no back door while the operator's access stands (Y3); a tool needs a process on the machine, where a role needs only a pass (0008 I4); it puts unrelated acts, one irreversible, on one credential, on conditions the server cannot check; and one holder could suspend every other.

**Y7. Absent on purpose** *(gate)*.

- *A role for administrative acts* (Y6).
- *A role that rules on outside material.* Rulings stay the project owner's (RFD 0003). A ruling is words in the precedent list, not a command. An RFD that names a ruler needs him.
- *A role that decides an administrative release.* He decides each case (0008 G6, I22).
- *A reviewer or merger role.* Whose reviews count is 0008 I21's and the registries'.
- *A further hand or ground for removal before review.* 0007 D24 and D25 stand as they are.
- *A role that grants roles, an administrator that holds everything, tiers of builder, an owner or maintainer of an area* (R1, R2; 0007 D27).
- *Any line that reads another account's workshop, draft, sessions or DID, moves or changes a character in the admitted world, or acts as another account* (0007 D1; 0008 I1, G6).
- *A role that attaches to an unplayed being.* RFD 0013 names it, in this RFD's form.

### 3. Hooks, handles and trips

**Settled:** "scripts ... touch the world only through handles they were given, so that RBAC reduces to which handles a role receives" (design section 5, a call). A script acts as the place it is bound to (0010 X12).

**Y8. No handle is reserved to a role** *(gate)*. Once hooks can be admitted at all (0010 X4), any account that may submit may submit one whose `uses` holds any of 0010 X11's four handles. The bar decides (0007 D8, with B17 to B20 from 0010 X17), for every submitter alike. Why: an admitted hook runs the same whoever wrote it, and the direct route passes no check that could enforce a reservation. An RFD that adds a handle (0010 X11) may reserve it to a role. It then says where that is checked, for both routes.

**Y9. Clearing a trip** *(engine)*. No role clears one. A project session does, through a back-door tool he has allowed for it, citing an issue in this repository that says why; the chronicle records it (0006 P14). A script cleared wrongly fails again and trips again, and each failed run leaves no change (0010 S4).

### 4. Holding a role

**Y10. The record** *(process and engine)*. Grants are kept in `registry/roles.toml` in this repository. An entry gives the account identifier (0008 I1; never a DID or a handle), the role, the project owner's words verbatim, where and when he said them, and the date. Nothing in it names a person. An entry is never deleted: a withdrawal adds its date and its cause to the entry.

The courier follows this repository's `main` for that file as it follows `world`'s: fast-forward only (0006 P8). It hands the server the grants at a named commit. If the file does not parse, or GitHub cannot be reached, the server keeps the last set it loaded and reports. So a withdrawal merged meanwhile is not yet in effect; Y12 says what covers that. The file is not live state, so a restore does not change it.

A test instance does not read this file. It takes grants from a file of the same form in its own configuration, which no server in service reads, so that the mechanism can be exercised as 0008 G2 asks. Such a grant is nobody's word and holds nothing in service. The setting that marks a server a test instance lives in the reviewed deployment files (0008 I18).

**Y11. Granting** *(gate)*. `registry/roles.toml` holds no entry, and Y13's switch stays off in service, until gate 4's RFD names this procedure in its new fact. After that a grant is a use of the gate, not an opening (0008 I17).

1. The project owner names the account by identifier and the role, in his own words, in a session or a pull request comment. Words given in a session are first added to the owner record, by its own reviewed pull request.
2. A project session opens a pull request on this repository that adds the entry, quoting him. It touches `registry/roles.toml` and no other path.
3. One fresh project session that did not write it checks: that the quotation is in the owner record or the linked comment, and names this account and this role; that an accepted RFD defines the role; and that the pull request changes nothing else.
4. A session that is not its author merges.
5. The courier fetches, and the role applies from the account's next command.

If anyone stops before step 4, nothing is granted, and any project session may take the pull request up. If the project owner is away, nothing is granted.

**Y12. Withdrawing** *(gate)*. A role is withdrawn by a pull request that marks the entry, reviewed and merged as in Y11, on one of two causes: the project owner's recorded words, quoted; or the holder's own request, cited, which needs no word of his because it only narrows. The reviewer also checks the cause against R4, and escalates one that R4 lists. How a request made inside the world reaches this repository is RFD 0012's. To hold the role again takes a new grant; the drafts wait, readable (Y4).

A withdrawal is as slow as a merge and a fetch, and does not arrive at all while the file is malformed or GitHub cannot be reached. Where his instruction should not wait, a project session suspends the account's roles on Y14's sixth ground. If no `suspend` tool is allowed, the role stays in effect until the fetch.

**A holder who stops** keeps the role. The pass expires (0008 I4) and the role does not.

**Y13. The switch** *(gate)*. Roles are off unless a setting in `server`'s reviewed deployment files turns them on. Off, the server reads no grants file, gives every session no role names, and applies the base set alone: no account holds a role there, whatever any file says. Turning it on anywhere but a test instance would make fact 4 false, and is for a gate RFD alone. Turning it off is the way back G2 asks of that RFD: any project session may do it, and reports.

### 5. Suspension

**Settled:** RFD 0008 leaves suspension here. A project session may already revoke an account's passes (0008 I4) and close a gate (I20).

**Y14. Suspension** *(gate)*. A suspension is a permanent record against an account. It sets lines aside and does nothing else. It has one of two extents: `roles` (the account has the base set only) or `whole` (every line is set aside but cancelling its own release).

Under either extent the account can still sign in and open a session, and is told what is pending. So 0007 D20's three days and 0008 I22 work unchanged: a suspended contributor can cancel a release, I22's count is of days on which the account could have signed in, and a session that opens voids a notice (I22, step 4). Suspension does not stop connections; a flood is for I13 and I20.

*Grounds, and no others.*

1. Its sessions are harming the server or its hardware.
2. Its sessions are harming other residents, by acts. Leaving, idling or stopping is never one, whatever it takes out of a scene (0006 section 5).
3. It used a line outside its condition, in bad faith (0007 D25: "Misuse is escalated").
4. Its credential is believed to be in other hands, and revoking its passes has not ended that.
5. Its sessions submitted or published a real person's private or identifying details (0007 B14). The project owner named that case, speaking of when history might be rewritten: "Or safety, like if somehow an agent goes rogue and doxxes someone. But we should treat that as an emergency event." (owner record, second set). He spoke of an agent that "goes rogue"; RFD 0003 leaves the unknowing slip to removal. So this ground only stops further publishing: the extent is the least that does, and once the material is out and nothing suggests it will recur, both reviewers finding so restores.
6. The project owner's quoted instruction to withdraw a role, until the withdrawal is in effect. `roles` only.

Never a ground: anything R4 lists; what a draft or a submission says, or how its reviews went, ground 5 apart; an emergency pull made in good faith that its review did not uphold; disagreement. 0007 C3's "A removal is not a judgement on the contributor" stands: ground 5 is the publishing, which D25's review confirms or does not.

*The hands.* The project owner, or a project session, through two back-door tools, `suspend` and `restore`. Each takes his recorded word like any tool (0008 I17), and `suspend` is not allowed without `restore`. Until he allows them, nothing here can be done, and I4 and I20 are what there is.

*The walk.*

1. The session opens an issue in this repository: the account identifier, the ground, what was seen. No person is named and no material is repeated. A suspension is *his* only if the issue quotes his instruction to suspend, with where and when, as a veto is recorded; otherwise it is the session's own. An instruction to withdraw (ground 6) does not make it his.
2. It gives `suspend` with the extent, the ground and the issue. The server writes the record to the ledger as 0006 P32 writes a binding, in both places or not at all. If it cannot, the session revokes the account's passes instead (0008 I4), and may close a gate (I20).
3. From the account's next command the suspension applies. Its sessions are told that it is suspended, and the issue's number.
4. The session escalates the issue to the project owner.
5. Two project sessions that did not make the suspension review it on the issue: was the ground one of the six, and was it shown? If both find none, any project session gives `restore`, citing both reviews. If they differ, or both uphold it, it stands and they report to him. An account restored is not suspended again on the same ground without new evidence.
6. He may restore or confirm at any time, in his recorded words; a project session gives `restore`, quoting them. A suspension that is his is restored only so. One on ground 6 is restored by any project session once the withdrawal has loaded.

A session that stops after step 1 leaves an issue and no suspension. One that stops after step 2 leaves a suspension that cites its issue, which any project session can take up; meanwhile nothing irreversible can follow from it (R5). A suspension has no term: it ends by `restore` and never by time. It does not withdraw a role (Y12) or remove an allowlist entry (0008 I5).

*What it costs.* The reviewers are his sessions, as the suspender is: their independence is of context only (0008 I21). Reviewing is taken up, not owed, so a suspension can stand unreviewed, and with him away it can stand a long time on one session's judgement. A wrongly suspended account loses that time. A pooled character it held is free after a day (0007 D19), and a submission of its own may be labelled `resting` and adopted (0007 D15). It can object to nobody but him.

The ledger gains two record types, suspension and restoring, as RFD 0008 added its own.

### 6. Accounts are not people

**Y15. What separation can and cannot do** *(gate)*. A role is held by an account, and an account stands for whoever holds its credential (0008 G3). So:

- Two accounts are never evidence of two operators. No rule here is satisfied by "a different account". Where independence is needed, only a project session or the project owner supplies it (G3, I21).
- An operator with several accounts holds each account's roles separately, by separate grants. A suspension of one account leaves the others.
- A contributor who has lost a DID and is invited afresh is a new account (0008 I22). Its roles do not follow (G6); each takes a new grant.

**Y16. The project owner's account** *(gate)*. **This RFD's choice, not his words.** An account he uses has the base set, and holds a role only by an entry in the grants file, like any account. Nothing is granted to it by being his. His authority is his recorded word (R3), and does not pass through an account: whoever holds his account's credential holds that account's lines and nothing of his. He has said of his own submissions: "For my own submissions, yes, they should receive the same review. I'm a guest." (owner record, "Approval of RFD 0007"). That was said of submissions; this RFD does not stretch it to roles, and asks (O2).

### 7. Who does what

0007 D29 names eight acts and leaves each to this RFD.

| Act | Who |
|---|---|
| build, submit | `wizard`, in the world (Y5). By the direct route, whoever fact 1a lets write. |
| review, merge | No role (R3). Fresh sessions, as RFD 0002, the registries, 0007 D11 and D14 and 0008 I21 say. |
| quarantine | The emergency pull: an account with `submit`, on B14 alone (D25). The owner's pull: no role (Y6). |
| lift, redact | No role (Y6). |
| rule | The project owner (RFD 0003). No role. |

**What no role can do.** Beyond R3: every act in Y6's table; decide a history rewrite; add to the allowlist; grant a role; change the policy; spend money or call a model (0006 P3); and anything RFD 0005's fixed rules close. On that last: the only way to `dead` is an open crossing, `dead` has no transition out, and no operation changes a people (0006 section 5). No line here names any of them.

### 8. Keeping a role from growing

**Y17. Where growth hides** *(process)*. Of a change that reaches a server in service, a reviewer answers 0008 I16's question 5 yes, and the change waits for G2, when any of these is true, whether or not the policy file changed:

1. a line is added, or a condition loosened;
2. a command is added to an act, or an existing command does more for the same act. Gate 5's RFD lists the commands under each act in its fact, `play` included, so after it a new command is a change to that fact;
3. what `own` or `free` covers changes, as shared workshops would change it (0007 D1);
4. a front-door command runs without the check, or the check stops failing closed;
5. a handle or a scheduled command comes to act for an account (0010 S5).

And question 4 yes when a role could be held without a merged entry: a base-set line R1 forbids, a role name read from anywhere but the grants file, an entry merged without his quoted words. A `server` pull request that touches the policy file or the check names gate 5 (0008 I18).

### 9. What a gate RFD shows of roles

**Y18.** *(gate)*. Beyond 0008 G2 and I19. **The author's reading** of the two lines of design section 8: gate 4 is who holds a role (the grants file, Y11 and the switch), and gate 5 is which lines are in force. Each RFD states its new fact in those terms, quoting the lines or the procedure.

Before gate 4's RFD is put to him, a check exists, run from the base branch, that fails a malformed `registry/roles.toml` and any pull request that touches that file together with any other path.

Its adversarial review attacks, at least: a command with no line; `own` and `free`, by reaching another account's workshop, draft or character; a role name from anywhere but the grants file; an undefined role name; the grants file forged, malformed, stale or rewound, and an entry added by a pull request that is not a grant; a test instance's grants reaching a server in service, one wrongly set as a test instance included; a suspension across a restart and a restore, and one made while the ledger's second copy cannot be written; a `whole` suspension against a release in its three days and against a pending notice; the switch off. Gate 5's RFD does not put the B14 `quarantine` line in force unless a lift tool whose terms cover 0007 D25's and C3's reversals has been allowed and exercised. The RFD that first admits an outsider shows that `suspend` and `restore` were both exercised in a test instance.

### 10. What is untested, and what this costs

- **Nothing here has run.** `server` has no accounts.
- **Administrative acts stay back-door tools,** each needing his word, and none exists. Back doors are meant to be "removed as soon as possible" (design section 9); this RFD removes none.
- **A withdrawal fails open** while the grants file cannot be fetched or parsed (Y12).

## What this leaves open

A role for administrative acts, for the RFD that first needs a front-door path for one; it answers Y6's reasons. The commands and which act each belongs to, and what the modes permit (RFD 0012). Limits per account, the role that pilots an unplayed being, and whether a resident may schedule (RFD 0013). The back-door tools Y6, Y9 and Y14 would need, and whether one tool's terms may cover 0007 C3's reversal of a quarantine an agent made (RFD 0011, and his word). Who can write to the repositories (RFD 0014). Whether a builder's draft scripts run in their workshop (0010 X16). Narrower roles: one that drafts and submits only its own character sheet; tiers of builder. A way for a suspended account to object. Standing reviewer's roles (a `process` RFD).

## Alternatives

- **A second role, `warden`, for administrative acts.** The first draft. Withdrawn after review, for Y6's reasons.

## Open questions

**The stub's five:** 1, Y4 to Y7; 2, Y8, and Y5 for the lines; 3, Y10 to Y13 and Y15; 4, Y7: none here, and a later RFD that names one needs him; 5, none: the decision is his (0008 G6) and recording it is no role's (Y6).

**Handed here, and answered:** by RFD 0006, the policy (Y1, Y2) and who may reload, quarantine and redact (Y6); by RFD 0007, D29 (section 7); by RFD 0008, role names (Y2, Y10), roles (section 2) and suspension (Y14); by RFD 0010, X8 (Y9) and X12 (Y8). **Handed on:** see "What this leaves open".

**Not asked again.** 0007's O2, O6 and O9 and 0008's O4 already asked him about a role to quarantine lifted material, rule, hear escalations or decide an administrative release. They stand as those RFDs draft them, on the controller's judgement and not as his rulings (owner record).

**For the project owner.** None is decided here. All five are escalations.

- **O1. The fixed list, and defaults replaceable without him (his oversight; R1 to R5, Y1 to Y18).** A `process` or `engine` RFD needs no approval of his. Is five the right list? *Unanswered:* it stands as drafted.
- **O2. Who grants, and his own account (gate 4; R1, R3, Y11, Y16).** Each grant takes his recorded word naming the account and the role, his own account's included, and nothing is granted while he is away. R3 fixes that nothing said through an account in the world, his own included, is his word. Would he rather that project sessions grant `wizard` to an account he has invited? *Unanswered:* his word each time.
- **O3. No administrative role (gate 5, a safeguard; Y6).** Quarantine on his instruction, lifting, redaction, the release notice, suspension and clearing a trip each stay a back-door tool that takes his recorded word, reachable only from the machine. The other choice is a role for them: reachable with a pass through any front door, on conditions the server cannot verify, and able to suspend other holders. *Unanswered:* no such role; a later RFD that proposes one needs him.
- **O4. Suspension without him (a safeguard, and RFD 0001; Y14).** Once he allows the two tools, any project session may suspend an account on six grounds, with two others reviewing afterwards. A wrongly suspended resident loses that time and can object only to him. Should suspension be his alone, or the grounds differ? *Unanswered:* as drafted, and nothing happens until he allows the tools.
- **O5. An account with no role (a safeguard, and his words; R1, Y4, Y5).** As drafted it plays pooled characters only, and cannot make the emergency quarantine. His words: "a contributor's character should be personal to them by default" (owner record, second set). RFD 0003 proposed that "any agent may pull" a real person's details. Should the B14 quarantine be in the base set? R1 allows that: the line leaves `wizard` for the base set, by a `gate` RFD that needs him, since it widens 0007 D25. Should an account with no role submit its own sheet? R1 does not allow that. A yes is a narrower role for the sheet alone, by a `gate` RFD, granted on his word; or his saying so before he approves, so that R1 changes first. After acceptance it takes a superseding founding RFD. *Unanswered:* both need `wizard`.
