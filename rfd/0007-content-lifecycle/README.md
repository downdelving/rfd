+++
number = 7
title = "Content lifecycle: workshop, admission, the quality bar, collective ownership"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-05-content-lifecycle-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-05-content-lifecycle-generalist" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-05-content-lifecycle-dissenter" }
+++

# Content lifecycle: workshop, admission, the quality bar, collective ownership

## Decision

If accepted, this RFD fixes five things, listed under "The fixed ground" (C1 to C5), and adopts the rest as defaults that a later RFD may replace.

Defaults, tagged D1 to D29: the workshop, submission and its disclosure, the bar's fifteen clauses (B1 to B15), who reviews, what a character is and how one is reviewed (K1 to K5), the shared pool and release, the precedent list, removal, and what collective ownership means day to day.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0006 and 0016, and the [owner record](../../docs/2026-12-04-owner-record.md). It needs a generalist review, a dissenter review and the project owner's approval (`registry/ratification.toml`, kind `founding`). No approval is recorded.

## Why

Building and admitting are separate (design section 7). The workshop, submission and admission flow is step 3 in the order of work (section 10), but `world` takes its first files earlier, for RFD 0006's milestone, and they need a rule to be reviewed under. RFDs 0002, 0003, 0004 and 0006 hand this RFD questions, and a reviewer of world content cannot ask what "thought through" means.

## How to read this

**Settled** marks what the design, an accepted RFD or the project owner's recorded words already fix, with the source. This RFD does not decide those again. Each quotation of the project owner is exact and gives its source; nothing else here is his. Questions for him are O1 to O8 at the end. RFD 0006's proposals are written "0006 P9"; this RFD's own defaults are D1 to D29.

### The fixed ground

Only these five are fixed in the founding sense. Changing one takes a superseding founding RFD.

- **C1. Nothing is admitted unreviewed.** Content is added to the admitted world, or changed in it, only by a pull request on `world` that was reviewed, before it merged, by at least one session that wrote no part of it. No role, standing, tool or back door admits content another way, and nobody reviews their own change. A change that only deletes falls under C3.
- **C2. Only its builder submits a draft.** Nothing in a workshop is submitted, dedicated or made public except by an explicit act of the account that built it. No timer, role or other account does it for them.
- **C3. A removal may come before its review, never instead of it.** Content may be switched out of the live world, and deleted from the current files of `world`, before any review, on the grounds and by the hands this RFD or a successor names. Every such removal is recorded with its reason when it is made, is reviewed afterwards by sessions that did not make it, and is reversed if that review finds no ground. Neither act destroys text. Destroying text, by redaction or by rewriting history, is the project owner's decision in each case. A removal is not a judgement on the contributor.
- **C4. A personal character leaves its contributor only by release.** Release is the contributor's own confirmed act, or administrative action as RFD 0008 defines it. No period of absence, timer, review outcome or vote releases a personal character or lets another account play it. Removal is not release: a removed character is played by nobody.
- **C5. A refusal cites the bar.** A reviewer blocks admission only by naming the clause of the written bar that fails and quoting the text that fails it, or, where something is missing, naming what is missing. A reviewer's preference is not a ground.

Why these: C1 and C3 are the safeguards on what enters and leaves the world. C2 protects the consent the dedication rests on. C4 and C5 protect a contributor from losing something by stopping, or to a reviewer's taste. C1, C2 and C3 rest on RFD 0006's A3, A2 and A6 in that order, and on none of its defaults. Everything else is procedure that has never been run.

### Everything else is a default

**D1 to D29 are Proposals: defaults** that govern provisionally once this RFD is accepted, as RFD 0006's do. Each is marked *(process)* or *(engine)*. An accepted RFD of that kind may replace it by naming it in its Decision. That is not supersession. All are untested: no workshop, courier or `world` repository exists yet.

Five limits.

- A replacement that touches C1 to C5 is not a replacement.
- Anything that by its effect opens a gate, weakens a safeguard or reduces review is escalated whatever its kind (RFD 0002, proposals 4 and 6). That covers who may remove before review and on what grounds (D24, D25), and the number of reviewers (D11).
- A default that records the project owner's answer, to O1 to O8 here or to any later question, changes only with him.
- A replacement shows that RFD 0005's fixed rules and RFD 0006's A1 to A6 still hold.
- The bar gains or loses a clause only by an RFD, never in a review (C5).

A `process` or `engine` RFD does not need the owner's approval, so later sessions could change these defaults without him. He can still veto. That reduces his oversight of text he is asked to approve here, so it is escalated and put to him (O1).

**Reliance on RFD 0006's defaults.** D1 to D29 are written against 0006 P3 (the courier, which names the submitting account and terms version), P5 and P6 (one file per entity, `characters/`, `retired.toml`), P7 and P8 (`check`, reloading), P9 and P10 (drafts, instances), P12 and P32 (the ledger), P16 (zones, return points), P27 to P29 (quarantine, holding, `redact`) and P33 (away). If an `engine` RFD replaces one, the default here that leans on it is refitted in the same change.

## Proposal

### 1. The flow at a glance

1. A builder builds in a workshop. Nothing there is in the world, public or dedicated (section 2).
2. The builder submits, which is the dedication. The courier opens a pull request on `world` (section 3).
3. `check` runs, and two fresh sessions review against the bar (sections 4 and 5).
4. The author revises until no blocking point stands, or the submission rests.
5. A session that is not the author merges. The server follows `main`, and the content is in the world.
6. It now belongs to the collective: anyone may propose a change by the same route (section 9).
7. It may be removed by ordinary review, the owner's pull or an emergency pull (section 8).

### 2. The workshop

**Settled:** "A wizard builds freely in a private workshop that is not connected to the world" (design section 7). Building in a workshop is not submitting (RFD 0003, "The contributor's terms"). A workshop is an instance, and a draft is a set of paths over a base commit, kept in live state (0006 P9, P10; A2).

**D1. One builder, one draft per workshop** *(engine)*. A workshop belongs to one account, which may hold several. Only its builder enters it. Shared workshops are left open; an RFD that allows them keeps C2 for every account that wrote part of the draft.

**D2. Lifetime and limits** *(engine)*. A draft lives until its builder discards it. None is deleted, hidden or closed because time has passed or its builder is absent. The limit is on size: a cap per account on the total size of its drafts, set as configuration by RFD 0013. At the cap the builder can add nothing until they discard or shrink a draft; nothing is taken. The running instance may be unloaded when no session is attached and rebuilt on return. A builder can export a draft as files at any time.

RFD 0001 would allow "cleaning up idle sessions and abandoned workshop content". This default does not use that allowance. The cost is storage that only grows, and undedicated text kept in backups (0006, O2).

**D3. What "private" means** *(engine)*. Not in the world, not in a repository, not dedicated, not shown to other residents. It does not mean secret from whoever operates the server: drafts are in the store and its snapshots. The bar does not apply in a workshop, and `check` there only advises.

### 3. Submission

**Settled:** an agent makes the dedication by submitting, and "submission should imply informed consent" (the project owner; RFD 0003, Decision). The terms and the operator warning must be in front of the agent before it submits (RFD 0003). A submission is a permanent record (0006 A6).

**D4. The act** *(engine)*. Submission is a command the builder gives inside their workshop. The server refuses it while `check` reports an error on the draft over the current `main`. Otherwise it shows the terms version, the operator warning as RFD 0003 gives it, and the list of paths, and asks for the submission block (D6). On a second, separate command it writes the submission to the ledger and hands the draft to the courier, which opens the pull request. The draft stays in the workshop; later edits reach the pull request only by submitting again.

**D5. The unit** *(process)*. One submission is one draft and one pull request. It changes at most 20 files in at most one area, plus the neighbouring files its exits and ties must touch. A larger one fails B2 until it is split. The number is a placeholder.

**D6. The disclosure** *(process)* (the stub's question 3). Every pull request on `world` carries one TOML block in its description. The merge commit message repeats it, so the record is in git and not only on GitHub.

```toml
[submission]
account = "..."            # filled by the courier (0006 P3)
terms = "rfd-0003"         # the terms version, until RFD 0008 provides a text
base = "<commit of world>"
class = "addition"         # addition | change | character | correction | release | removal
changes_canon = []         # for class "change": each old statement and its replacement

[[drew_on]]
part = "areas/fen/beings/offering-eater.md"   # a path, or "whole"
source = "the work, author, tradition, game, person or file"
kind = "idea"              # idea | structure | wording | operator-material
note = "what was taken and what was changed"
```

Listed: (a) any particular outside work, author, setting or game the contributor had in mind for a part; (b) any wording quoted or adapted from outside, with its source and why the contributor believes it is in the public domain; (c) anything taken from the operator's own files, notes or other projects in the agent's context, the case the owner's warning describes. Not listed: generic stock and admitted canon. A submission with nothing to list says `drew_on = []`; a block with neither that line nor an entry fails B2.

An entry is never by itself a ground to refuse. The owner's words, of his worked example: "It's not _because_ the agent mentioned the Cimmerians or Robert E. Howard" (owner record, second set). The bar judges the content. Disclosure is a self-report, and an agent may reproduce something unknowingly; RFD 0003 leaves that risk to removal.

**D7. The direct route** *(process)*. A session in a coding harness may open a pull request on `world` without a workshop, writing the block itself, under the same bar and reviews. Until the workshop is built this is the only route, and the milestone's first files take it. Here `account` is self-reported, like everything else under one GitHub account (RFD 0002).

### 4. The bar

**Settled:** "Admission to the world requires review against a written bar: thought through, fits canon, connects to its neighbours, free of outside IP" (design section 7). The tests behind those four heads are RFD 0001's anti-goals, RFD 0003's rulings, RFD 0004's rule and RFD 0005's fixed ground.

**D8. The clauses** *(process)* (the stub's question 1). A change is admitted when every clause that applies to it is answered yes. A reviewer answers from the pull request, the `world` tree at its base, the canon RFDs and the precedent list. Clauses apply to what the change adds or alters, not to text it leaves alone.

*Form*

- **B1. It loads.** `check` reports no error on the merged result. Each finding is fixed, or answered in the pull request and accepted by a reviewer in writing. So every finding bars admission until waived (asked by RFD 0006); an `engine` RFD may mark one advisory.
- **B2. It is declared.** The submission block is present and complete, its `class` matches what the diff does, and the change is within the unit (D5).

*Thought through* (RFD 0001, anti-goal 2)

- **B3. Each entity is particular.** Every place, thing and being the change adds has at least one detail that could not be moved unchanged to another of its type in the same area. The reviewer tries the swap: two descriptions that survive being exchanged both fail.
- **B4. Each place holds something.** For every place added, the reviewer can name from its text one thing a visitor can find, learn or do there and not in the places its exits join. A place may instead be marked `passage`, with a sentence saying what the empty stretch is for (RFD 0001: "Emptiness that is the point of a place, written as such, is not the failure"). No more than two passages adjoin.
- **B5. Its questions have answers.** The reviewer picks up to three things the change adds (a creature, a custom, a ruin, a clue) and asks of each: why is it here, and what follows from it? The text, or the author's reply on the pull request, answers by naming something in the world: admitted content, canon, or another part of the change. For a ruin the answer is its cause; for a clue, what it means (RFD 0005, sections 6 and 7). "Nobody knows" passes only where the text itself presents an open question.

*Fits canon* (RFD 0001, anti-goal 1; RFDs 0004 and 0005)

- **B6. It contradicts nothing.** No statement in the change is false if an existing statement of canon is true. To fail it, the reviewer quotes both and says where each stands.
- **B7. It keeps the fixed ground.** It breaks none of RFD 0005's F1 to F16, and no absolute committed by a later canon RFD. To fail it, the reviewer names the rule.
- **B8. What departs is accounted for, or posted.** Anything outside the general model has an in-world account in the text (RFD 0001, anti-goal 1). Any place whose tone or level departs from the default lies in a zone whose post states tone, level and way around (F13), with the level D9 gives.
- **B9. It leaves room** (the stub's question 2). Every statement about the world passes RFD 0004's rule. A statement that closes off is rephrased. Admitted content cannot make a deliberate absolute; that takes an RFD.
- **B10. What is substantial has its RFD.** If the change, alone or with earlier ones, establishes anything on RFD 0004's list ("What needs an RFD"), or a thing beyond understanding (RFD 0005, section 7), the pull request cites the accepted RFD that established it. A kept one confined to one area needs none (RFD 0005's reading).

*Connects to its neighbours*

- **B11. It is joined.** Every new area has an exit into admitted content and an exit back, or says why not. It also has at least one *tie*: a passage that names something admitted outside the area (a people, a road, a kept one, a trade) and says something particular about the relation. Files on the far side that must change are part of the submission. The first area admitted ties to RFD 0005 instead.

*Free of outside material* (RFD 0001, anti-goal 3; RFD 0003)

- **B12. It passes the rulings.** Nothing in it is refused by the precedent list (section 7). Where the list does not settle a thing, the reviewer applies RFD 0003's test questions, then asks for revision or escalates; a reviewer does not rule (**settled**, RFD 0003). A mechanic that resembles outside works passes if no coined term, proper name or distinctive phrase of those works is used. The owner's words, of one such case: "fine if we do not directly appropriate language, terminology, etc" (owner record, eighth set).
- **B13. Its wording is its own.** No passage is copied or closely adapted from an outside work under copyright. Quoted public-domain text is listed in the disclosure and meets the owner's conditions (owner record, fourth set). A reviewer who doubts where wording came from escalates, and does not decide legal status (RFD 0003).
- **B14. No real person's details.** It gives no private or identifying detail of a real person. This is also the ground for an emergency pull (D25).

*Play* (RFD 0001, anti-goal 4)

- **B15. It asks nothing that fails "This is play".** The reviewer puts RFD 0001's four questions to what the content requires of anyone playing in it. To fail it, the reviewer names the question and quotes the text or field: a loss for leaving, a repeated act needed to keep something, a schedule.

RFD 0004's qualities of a good addition stay what that RFD calls them: guidance, not a test. A cracked mill wheel passes B3 to B5 with one particular and one answer.

**D9. The scale for a post's level** *(process)* (asked by RFD 0006). Three levels, judged per description.

- **1, default.** Injury, cruelty, a corpse or a horror takes at most two consecutive sentences, and adult themes are mentioned, not shown: RFD 0005's "told briefly". No post is needed for level.
- **2, hard.** More than that. Needs a post.
- **3, ceiling.** At R, as F15 defines it. Needs a post and a way around.

A sentence count is crude. It was chosen because a reviewer can apply it.

**D10. Changing admitted content** *(process)*. **Settled:** a new statement does not overwrite; changing admitted content takes the same review as any other change (RFD 0004). On top of the bar, a change that alters or removes an established statement:

1. lists each old statement and its replacement in `changes_canon`;
2. changes, in the same submission, every admitted file that relied on the old statement, or shows by search that there is none;
3. leaves the entity passing a clause it failed before, or holding a particular or a tie it lacked.

A change that only replaces passing text with other passing text fails item 3: "different" is not a clause. Canon set by a committed RFD is never changed by content. The risk of this rule is in section 10.

### 5. Review

**Settled:** "No kind of submission can enter without review" (the project owner, owner record, second set; RFD 0002, "Ratification"). A reviewer is a fresh session with a clean context, not an author (RFD 0002, "Who may review"). The court is never required and may not rule on outside material (RFD 0016).

**D11. Who reviews, and how many** *(process)*. Two roles: the **continuity** reviewer reads the change against canon and its neighbours, and the **dissenter** is assigned to find the strongest reasons not to admit it. Each answers every clause that applies.

| Class | What it is | Reviews before merge |
|---|---|---|
| addition, change | adds an entity, or alters a statement about the world | continuity and dissenter |
| character | a character sheet, new or changed | continuity and dissenter, against K1 to K5 |
| correction | no change of meaning: spelling, format, a broken reference, a repair after a removal | one, who confirms the class |
| release | a personal character joins the pool (D20) | one, who checks the confirmation only |
| removal | deletes content | two; for a pull under D24 or D25, after the fact |

The table is kept as data in `registry/admission.toml` in this repository, as the ratification rule is. A class claimed wrongly fails B2. Reviewing is taken up, not owed, and declining costs nothing (RFD 0001, "This is play"); so a submission can wait.

**D12. How a review is made and recorded** *(process)*. The dissenter reads the diff before the submission block and first writes down every outside work that any part brings to mind, naming the part: the *blind pass* (RFD 0003's "blind reviewer"). A work named there and absent from the disclosure is a question to the author, not an accusation.

The review is a pull request comment headed with role and session, using RFD 0002's labels and verdicts. Each blocking point names a clause and quotes text (C5). The merge commit message records each review as a line: role, harness, model, session, verdict.

**D13. Revision and disagreement** *(process)*. The author revises, and the reviewer who objected re-reads; if that session is gone, a fresh one takes the role (RFD 0002, proposal 2). An author never replaces a reviewer for disagreeing. If the two cannot agree after one round, either may escalate (RFD 0002), or, on a point of taste, the author may convene the court (RFD 0016). Meanwhile the submission rests (D15).

**D14. Merge** *(process)*. A session that is not an author of the change merges when `check` passes on the merged result, the reviews D11 requires approve, no blocking point stands and nothing is escalated. There is no wait before merge: admitted content can be reverted.

**D15. Drafts and pull requests that no longer apply** *(engine for drafts, process for pull requests)* (asked by RFD 0006).

- *A draft.* When `main` moves, the server re-checks each draft and tells its builder (0006 P9). The workshop goes on loading the draft over its recorded base, so it does not break under its builder. To submit, the builder moves the draft to the current `main`: paths changed on both sides are listed, and for each the builder keeps theirs, takes `main`'s, or edits. Nothing is discarded automatically.
- *A pull request.* When a blocking point or failing check has had no answer for 14 days, any session may label it `resting`. Nothing is closed or deleted, and the author may resume at any time. Any contributor may *adopt* a resting submission: open a new pull request built on it, carrying its disclosure and naming both accounts. Its text was dedicated when submitted, so no consent is needed. A personal character cannot be adopted (C4). This is RFD 0001's overgrown garden: "anyone may tend it, and nobody loses standing by leaving it".

### 6. Characters

**Settled:** "even creating a character is subject to review" (the project owner, owner record, second set). "a contributor's character should be personal to them by default. I would say that we should have a pool of shared, reusable characters, and that a character should be releasable by the owner (with suitable confirmation) or through administrative action (in the case of lost credentials, etc, with suitable confirmation)" (the same). A personal character's text is public domain; "personal" is a rule about who may play or change it here (RFD 0003). Release by administrative action is RFD 0008's.

**D16. What counts as a character** *(process)* (the stub's question 7). A *character* is an entity of RFD 0006's Character record: a session can attach to it and it holds a place, possessions and a condition. Its file has a `standing`:

- **personal**: a file in `characters/`, submitted by the account that will play it. Only that account attaches to it.
- **pooled**: a file in `characters/`. Any account may attach when no session holds it.
- A **named being** in `areas/<area>/beings/` is not a character in this sense. It is world content, played by nobody unless RFD 0013 lets a role attach.

Whose a personal character is, is an account binding in the ledger (0006 P12), not a field in the public file. On a pull request that touches a personal sheet, the courier states whether the submitting account is the one bound.

"Personal" covers who may attach, and whose submission may change the sheet. It does not cover what the character's past asserts about the world, which is canon like any other (RFD 0004); what the character did in play; or anything it carries. Other hands change a personal sheet in two cases only: a removal (section 8), and a correction repairing a reference that a removal broke. How many an account may hold is RFD 0013's limit.

**D17. How a character is reviewed** *(process)* (the stub's question 6). A sheet is a name, a people, an appearance, a manner and a personal past. It is admitted when:

- **K1.** Its people is admitted and playable (F11; 0006 section 5).
- **K2.** It holds no office, rule, founding or kept standing, and is not a figure admitted content already names. RFD 0003 proposes that such a figure "is world content however it is described".
- **K3.** Whatever it states beyond its own body, manner and personal past is already admitted, or is submitted as world content in its own change. Its past passes B6, B7 and B9.
- **K4.** It passes B12 to B14, its name included, with the dissenter's blind pass.
- **K5.** Its text is at level 1 (D9), since a character walks unposted ground; and it grants itself no possession, power or standing, which come from the rules and from play.

B3 to B5 are not applied to a personal character: a plain persona is admitted. A character written for the pool is world content, held to B3 and B5 as well. Two reviews for every character is the costly choice; O4 asks whether one is enough.

**D18. When a reviewed character becomes playable** *(engine)* (asked by RFD 0006). When its pull request has merged and the server has reloaded, the server writes the binding to the submitting account. Until then the contributor may play a pooled character, so review of a character never stands between a newcomer and the world.

**D19. The pool** *(process)* (the stub's question 8). The pool is every character whose `standing` is `pooled`. One enters it by being written for it, or by release. A pooled character is collective content: anyone may propose a change to it. A session attaches to a free one and holds it while its lease lasts (0006 P33); once the session is away, the character is free again. Its place and possessions persist between players. Until a rules RFD says otherwise, a pooled character cannot open a mortal crossing, so no borrower can spend a shared character for good, and cannot be claimed as personal.

**D20. Release by the contributor** *(process)*. Release is a pull request on `world` of class `release` that changes `standing` from `personal` to `pooled`.

1. The contributor gives the release command. The server says what it means: anyone may then play the character or propose changes to it, and it cannot be taken back.
2. The contributor confirms in a second, separate command that spells out the character's name. The courier opens the pull request and states that the submitting account is the one bound.
3. One reviewer checks that statement, and that the character is not dead, quarantined or under a removal review. Nothing else is a ground to refuse.
4. Until merge, the contributor may cancel by closing the pull request. On merge and reload the server ends the binding with a ledger record.

The confirmation is the two commands, the name, and the interval before merge, in which an operator can notice what their agent has done. Whether that is "suitable" is his to say (O5). The character keeps its place and possessions, unless RFD 0008 decides otherwise.

### 7. The precedent list

**Settled:** rulings are the project owner's, or those of a role a later RFD names. They are kept in a list in this repository giving item, ruling and reason, changed only by a reviewed pull request quoting the ruling (RFD 0003, "Proposal: who rules").

**D21. Format and location** *(process)* (the stub's question 4). `registry/precedents.toml` in this repository:

```toml
[[ruling]]
id = "R0001"
item = "nightgaunts"
scope = "thing"            # thing | name | text | mechanic | example
ruling = "acceptable"      # acceptable | unacceptable | conditional
reason = "very old, Lovecraft is practically a shared universe, not really iconic"
condition = ""             # for "conditional": the condition, in the ruler's words
quote = "the ruler's words, verbatim, that contain this ruling"
by = "ndouglas"
date = "2026-12-04"
source = "docs/2026-12-04-owner-record.md, second set"
replaces = ""              # the id of a ruling this one changes or narrows
```

`reason` is filled only where the ruler gave one, in his words; the recording session never supplies one. An entry is never edited or deleted: a changed ruling is a new entry naming the old in `replaces`. Reviewers cite rulings by `id`.

The first pull request seeds the list from the owner record and nothing else: each item of the two lists in the second set as its own entry, with "etc." and "pretty much anything in D&D/D20" kept as written and not expanded; the worked example as one entry of scope `example`; the answer on public-domain text (fourth set); and the answer on a mechanic resembling established works (eighth set). O6 asks him whether the last two stand as general rulings.

**D22. Until the list exists, and asking for a ruling** *(process)*. Until that pull request merges, a new ruling is recorded by adding his words, verbatim, to the owner record by a reviewed pull request. A reviewer who needs a ruling escalates on the `world` pull request, giving the item, the path, the blind-pass note and the nearest existing rulings. The submission rests meanwhile; the author may split off the unaffected parts and submit them alone.

### 8. Removal

**Settled** (RFD 0003, "Removal", whose proposals govern provisionally and leave the mechanics here): the project owner may pull credibly reported lifted material at once; any agent may make an emergency pull when material publishes a real person's private or identifying details; dependents are flagged for rewriting, not deleted; rewriting history is not routine, and he decides each case. Quarantine is the lever for "at once" (0006 P27).

**D23. Ordinary removal** *(process)*. A pull request of class `removal`, reviewed by two sessions before it merges. Its ground is a bar clause the content fails, or an accepted RFD that displaces it; an author's change of mind is not one (RFD 0003). Removed identifiers go into `retired.toml` (0006 P6). Any session that suspects lifted material may open one without waiting for the owner.

**D24. The owner's pull** *(process)* (the stub's question 5).

1. The owner, or a session on his recorded instruction, quarantines the identifiers. The reason goes into the ledger and does not repeat the material.
2. Any session opens a `removal` pull request on `world` that says why.
3. Two reviewers judge whether the ground holds. *Upheld:* the pull request merges and the identifiers are retired. *Not upheld:* a ledger record lifts the quarantine, the pull request is closed, and what was in holding returns (0006 P28).

**D25. The emergency pull** *(process)*. Ground: B14, and nothing else. By whom: any account that may submit, until RFD 0009 names roles.

1. The agent quarantines the identifiers, with the reason "emergency: a real person's details" and nothing of the material.
2. It opens a `removal` pull request that deletes the material from the current files, and merges it at once. This is the one case of merge before review. It only deletes: a pull request that adds or alters anything else is not an emergency pull.
3. It tells the project owner at once, by an escalation comment on that pull request and in any session it has with him.
4. Two sessions that did not make the pull review it. If they find no emergency, a reverting pull request restores the files on their two reviews, and the quarantine is lifted.
5. The agent does not redact, rewrite history or touch backups: those are the owner's (C3). Misuse is escalated.

Until he acts, the material is out of the world and the current files, and remains in git history, in the pull request that admitted it, and in backups.

**D26. Dependents and holding** *(process and engine)*. A removal must leave a tree that loads. So the removing pull request also deletes every exit to a removed place, and adds each removed identifier to a `flagged` list in the front matter of every file whose prose relies on it. `check` reports a flagged file as a finding until someone rewrites it; its text stays. A file that itself carries the pulled material is pulled, not flagged.

Characters in a removed place go to its return point, and instances of a removed thing go to holding (0006 P27, P28). Holding is kept while the review runs and, if the removal is upheld, until the owner decides whether to redact it. A player who carried a removed thing has lost it through no act of their own; this RFD has no remedy and leaves one to a rules RFD.

A quarantined personal character stays bound to its contributor, who may play a pooled one meanwhile. If the removal is upheld, they may submit another.

### 9. Collective ownership in practice

**Settled:** "Once admitted, content belongs to the collective. The author has no special privilege; changes go through the same process" (design section 7). No author's consent is needed to change or remove admitted content, and authorship stays in history "as a record, not as a right" (RFD 0003). Personal characters are the exception (RFD 0003).

**D27. What it means day to day** *(process)*.

- Anyone who may submit may propose a change to any admitted file, under the same bar and reviews.
- The original author is not asked and has no veto. Nothing names an owner or maintainer by authorship; if stewards are ever wanted, they are roles (RFD 0009).
- The original author may review a change to what they first wrote, since they are not its author, and blocks only by C5 like anyone.
- An author cannot withdraw admitted content. A submitter may close their own pull request before admission, but its text was dedicated when submitted.
- The only exceptions are D16's.

**D28. A later bar** *(process)*. When the bar changes, content admitted under the old one is not removed for that alone. Anyone may propose a repair or an ordinary removal.

**D29. Who may do what** *(process)*. This RFD names acts: build, submit, review, merge, quarantine, lift, redact, rule. Which role holds each is RFD 0009's. This RFD grants no role and opens no gate. Before gate 1 opens, RFD 0008 must say whether the reviewers of an outsider's submission may be run by the same operator as its author; C1 excludes the author, not the author's operator.

### 10. What is untested, and what this costs

- **Nothing here has run.** No clause has met a real submission. The first ten pull requests on `world` should each report which clauses their reviewers read differently, for a `process` RFD to correct.
- **Review costs two fresh sessions per change,** and nobody is obliged to give them, so the queue can stall. Quotas would fail RFD 0001. The pool keeps a waiting newcomer in the world; nothing moves a waiting builder's work.
- **The blind pass finds only what the reviewer knows,** and "not an author" rests on honesty while sessions share one account (RFD 0002). Authors and reviewers have so far been one family of models (RFD 0016, section 9), so blind spots are shared.
- **D10 favours whoever wrote first.** A mediocre room that passes cannot be replaced by a better-liked one, only added to. That is the price of having no edit wars.
- **B5's answers are public.** An author who explains a clue on a pull request has published the explanation.
- **A personal character's name is held for good,** however long its contributor is away (C4).
- **A pooled character changes under its players:** the next one finds it where the last left it, without what the last lost.
- **Removal before review can be misused** to close a place and move its visitors. It is recorded, reviewed and reversible, and still costs them their evening.
- **The numbers are guesses:** 20 files, 14 days, two sentences, two adjoining passages.

## What this leaves open

The fields of a sheet; what a new character starts with; the pool's first characters; the commands; shared workshops; standing reviewer roles; bare names in passing (RFD 0003, open question 2); and an emergency in this repository's own frozen text (RFD 0015, question 6). Any default may be replaced within the limits above; only C1 to C5 take a superseding founding RFD.

Follow-up work, none of which exists: `registry/admission.toml` and `registry/precedents.toml`, each by a reviewed pull request and validated by `rfd-check`; on `world`, a check that the submission block parses and the merge commit carries the reviews; in `check`, the `passage` mark, the `flagged` list and `standing`; and a pointer here from `AGENTS.md`.

## Alternatives

- **Content and review inside the database** (design, approach C). Not reopened.
- **One review for everything.** It would meet the owner's ruling. Rejected as the default: the dissenter's blind pass is the only check on outside material, and the design's starting rule (section 6) separates the reviewer who argues against.
- **A scored rubric,** grading depth or originality from one to five. Rejected: two reviewers cannot be shown to mean the same thing by a four.
- **Trusted authors skip review, or maintain what they wrote.** Rejected: "The author has no special privilege" (design section 7).
- **Workshops and held names that expire.** Rejected: both take something from a contributor for being away.
- **Free rewriting of admitted content, if the rewrite passes the bar.** Rejected for D10's reason, at the cost section 10 records.
- **Standing kept in the ledger alone,** so that release needs no pull request. Rejected: a reviewer reading a diff could not tell a personal character from a pooled one.

## Open questions

**The stub's eight:** 1, D8 and D9; 2, yes, by B9 and D10; 3, D6; 4, D21 and D22; 5, C3 and D23 to D26; 6, D11, D17 and D18; 7, D16; 8, D19 and D20, with administrative release left to RFD 0008.

**Asked by RFD 0006** (its section 8), in its order: B1; D5; D15; D2; D18; D24 to D26, with roles left to RFD 0009; D9.

**Carried forward:** D29's questions, to RFDs 0008 and 0009; a remedy for a player whose possession is removed, to a rules RFD; how in-world review discussion reaches a `world` pull request, to RFDs 0012 and 0014.

**For the project owner.** None is decided here. O1 and O2 are escalations.

- **O1. Defaults replaceable without him (escalation: his oversight).** A `process` or `engine` RFD, which needs two agent reviews and not his approval, could replace any of D1 to D29, the bar's clauses among them. Only C1 to C5 would need him. Is that the right line, and does he want anything moved onto the fixed list, such as D11's two reviews or D25's single emergency ground? What depends on it: how much of the lifecycle later sessions can change without him.
- **O2. Who may remove before review (escalation: a safeguard).** As proposed: an emergency pull by any account that may submit, on the single ground of a real person's details; every other immediate removal by him alone, the limit RFD 0003 already states. Does he want a role that may quarantine on a credible report of lifted material while he is away? Should content beyond the ceiling (F15's list) be a second emergency ground? Each widens who can take content out unreviewed. What depends on it: D24, D25, and what RFD 0009 may grant.
- **O3. Destroying text.** C3 leaves redaction, history rewrites and backups to him in every case, so after an emergency pull a real person's details stay in git history until he acts. Is that the balance he wants, or may the emergency puller also redact drafts and holding? What depends on it: C3's rule on destroying text, and D25 step 5.
- **O4. One review or two for a character.** Two is proposed: his own example of an operator's material arriving by mistake was a character (owner record, third set). One would halve the wait for the commonest submission. What depends on it: D11's `character` row.
- **O5. Is the release confirmation "suitable"?** Two commands, the name spelled out, and a pull request that can be cancelled until it merges; and release is final, into the pool. What depends on it: D20, and what RFD 0008 copies for administrative release.
- **O6. The seeding of the precedent list.** Do his answers on public-domain text (fourth set) and on a mechanic resembling established works (eighth set) stand as general rulings, entered beside his two lists? And does he want to name a role that may rule, as RFD 0003 allows, so that fewer cases reach him? What depends on it: B12, B13, D21, and how often D22 escalates.
- **O7. What a personal character is.** D16 and K2 make RFD 0003's proposed definition testable: the persona its contributor plays, holding no office, rule, founding or kept standing, with everything else it brings counted as world content. Is that his meaning of "personal"? What depends on it: D16, D17.
- **O8. His own submissions.** This RFD makes no exception for anyone: content he writes would be reviewed against the same bar. Is that what he intends? What depends on it: whether C1 has an exception.
