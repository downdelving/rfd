+++
number = 18
title = "Process, and the owner's veto after the founding period"
state = "discussion"
kind = "founding"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-autonomy-author" },
]
+++

# Process, and the owner's veto after the founding period

## Decision

**In short, for the project owner:**

1. This RFD restates RFD 0002 whole, so that 0002 can be superseded, keeping every rule's meaning, section name and proposal number.
2. Until you declare the founding period over, nothing changes: your veto and your approval of founding RFDs stand exactly as RFD 0002 has them.
3. Inside your reserve (RFD 0017, V1), your veto and approval stay whole for good.
4. After you declare the end, your veto outside the reserve follows your answer to J1, founding approval your answer to J2. Unanswered, both stay as they are.
5. Your code-owner review stays as RFD 0017's T5 has it (J3).

**What it supersedes.** RFD 0002, whole. Until accepted it names 0002 in its text only, as `rfd-check` requires. The pull request accepting it adds `supersedes = [2]`, sets RFD 0002 `superseded` with `superseded_by = 18`, and adds his line (RFD 0017, T2.4).

**What else it changes in accepted RFDs: nothing.** It takes up RFD 0017's two handoffs ("What it hands on") and answers neither on his behalf: each is put to him (J1, J2). RFD 0017's T1 and T2 are unchanged. It makes three corrections to 0002's text that change no meaning, from RFD 0015's questions 7, 11 and, in part, 8 ("What this leaves open").

**Kind.** `founding`: it supersedes a founding RFD (proposal 8). Founding RFDs are always marked (RFD 0017, T1), and its matter is in the guard (V1.6), so it needs his approval.

### The fixed ground

Only these six are fixed. Changing one takes a superseding founding RFD, with his approval.

- **M1. Nothing of 0002 is lost.** Every rule of RFD 0002 that no accepted RFD has changed keeps its meaning here, under the same section name and proposal number, until his answers to J1 and J2 take effect, so that a citation of "RFD 0002, proposal 4" or "RFD 0002, 'Chasing the owner'" reads the same against this RFD.
- **M2. Today, nothing narrows.** Until he declares the founding period over, his veto over any RFD and his approval of founding RFDs stand exactly as RFD 0002 has them.
- **M3. Inside the reserve, whole for good.** Inside the reserve his veto and approval stay whole, during the founding period and after it, and silence is never consent there (RFD 0017, V3, V4).
- **M4. The guard is his.** How the founding period ends, any narrowing of his veto or approval, and any narrowing of the reserve, of T1's marking or of T5's owned paths, take his recorded approval (RFD 0017, V1.6, V5, V6). Widening V1's list is a change to RFD 0017 and needs him too (T2.5); marking more RFDs as inside needs no one.
- **M5. Only his answer narrows.** His veto outside the reserve narrows only by his own recorded words choosing how, carried into an RFD he approves. Words that look forward are not a declaration or a choice, and silence never narrows anything.
- **M6. No new machinery.** What leaves his review falls to review that exists: the registry's reviewers, fresh sessions, the dissenter, and proposal 2's replacement reviewer. Nothing new is built to stand in for him.

Everything else in "Proposal" keeps the status RFD 0002 gave it.

Sources: RFDs 0001 to 0017, the [owner record](../../docs/2026-12-04-owner-record.md), the design document, `AGENTS.md`, `rfd-check` and the ruleset on `main`, read on 2026-12-07.

## How to read this

**Settled** marks what his recorded words or an accepted RFD fix. Each quotation of him is exact, with its section of the owner record; nothing else here is his. Recommendations are this RFD's, not his.

**Settled, and not decided again:**

- Second set of answers, 2026-12-04: "We should end the founding period explicitly, IMHO, at a later date. I'll know it when I see it." And: "I'll just comment on the PR or something that I veto it."
- "Autonomy, a budget, the PDS and the domain, and the scope of his veto", 2026-12-06: "I would like to start migrating in the direction of this being a more autonomous system. I think, in other words, that we're going to soon be out of the initial "founding" period, and my veto should cease to be a thing soon."
- Same section, later: "Since any activities there would reflect back on me, I would like to reserve a veto in that subject area. Which connects with what we were discussing about the veto - perhaps I'll always retain a veto, but the scopes to which that veto applies will narrow."
- "Approval of RFD 0014, and answers", 2026-12-06. O3: "No, that's not really worth my time IMHO. I'm already just skimming, TBH." O4: "From this point, I believe I would only like to approve processes that could receive my veto."
- "What he meant on RFD 0014's O4", 2026-12-06: "04: Yes, my approval should be needed only for things inside my reserve. And I can approve those on GitHub; having a record there is less ambiguous."
- "Answer on RFD 0017's U1", 2026-12-06: "I agree with your suggested resolution."

**What his words do not settle.** His "my veto should cease to be a thing soon" came first; "perhaps I'll always retain a veto" came later and is hedged. Neither declares the founding period over (RFD 0017, V6), and neither chooses between the options in J1. His wish that approval be needed "only for things inside my reserve" changes nothing by itself (owner record, "What he meant on RFD 0014's O4").

## Why

RFD 0017 found that his veto and founding approval cannot be narrowed by changing part of committed RFD 0002, and handed both to "the founding RFD that supersedes RFD 0002". So this RFD restates the process whole, points to what RFDs 0014, 0016 and 0017 settled since, and stages the narrowing so that nothing moves before he says so.

## Proposal

### Ratification

- One RFD per branch, `rfd/NNNN-slug`. Its pull request is the discussion and the record. RFDs are never deleted or renumbered.
- Each RFD declares a `kind`. [`registry/ratification.toml`](../../registry/ratification.toml) says, per kind, which reviewer roles must approve, how many distinct sessions, and whether his approval must be recorded. Read the file, not memory, this RFD or `AGENTS.md`. A reviewer judges in the role it was given.
- An `object` entry in the front matter blocks acceptance.
- The rule is provisional. It changes by a `process` RFD that edits the registry. Which kinds need his approval is the registry's to say, except that RFD 0017's T1 and T2 add RFDs that are marked, always count `founding` and `gate` as marked, and are written into the check.
- **His rulings.** Second set, 2026-12-04: "No reviewer should fill two roles." (read as: on the same RFD) and "No kind of submission can enter without review. To that end, I would say that even creating a character is subject to review." (read as also: no registry kind may require zero reviews). `rfd-check` enforces both readings.

### Who may review

A fresh session or subagent with a clean context, given the RFD, the design document and the committed RFDs, and not the author's reasoning, except when re-reading an RFD it objected to. Not an author. Authors and reviewers are recorded by harness, model and session; mixing them is encouraged.

### Review comments

Reviews use [Conventional Comments](https://conventionalcomments.org/), at his suggestion ("I would suggest using a system like Conventional Comments to make intentions/expectations clear on reviews.", second set). **Proposal**, as before:

- `issue (blocking)`: an objection, resolved before acceptance.
- `question (blocking)` or `question (non-blocking)`: the reviewer needs an answer.
- `suggestion (non-blocking)`, `nitpick (non-blocking)`, `note`, `praise`: never block.

An `object` review contains at least one blocking point; an `approve` review none. An unlabelled point in an `object` review blocks. Only its reviewer, or a replacement in the same role, relabels or resolves it.

### What the process rests on for now

RFD 0002 listed three weaknesses: one GitHub account for all; self-reported session ids and review entries; the same account can merge. RFD 0014's N8 says what each becomes after the switch (N7). As at 2026-12-07: sessions on his machine commit and write as the GitHub App, a ruleset on `main` requires `rfd-check` and code-owner review, and `CODEOWNERS` is as RFD 0017's T5 lists. The switch is not made, so sessions can still read his credentials, and `approval-by-convention` stays registered in [`registry/back-doors.toml`](../../registry/back-doors.toml). The process holds by honesty and the visibility of the pull request until then.

### States and supersession

The states and allowed moves are as `AGENTS.md` lists them and `rfd-check` enforces (where they should live is RFD 0015's question 5). A committed RFD changes only by being superseded. To supersede A with B: while B is `idea` or `discussion` it names A in its text only; the pull request moving B to `accepted` adds A to B's `supersedes` and sets A to `superseded` with `superseded_by` naming B. If A needs his approval, so does B, and moving A needs his line (RFD 0017, T2.4, T2.5).

### The project owner

- **Founding period.** The founding RFDs need his explicit approval. He answered that the period ends explicitly, when he declares it: "We should end the founding period explicitly, IMHO, at a later date. I'll know it when I see it." This replaces the milestone in design section 6; there is no automatic trigger. **Proposal**, as RFD 0017's T7 states it: his declaration goes first into the owner record by its own reviewed pull request, then is quoted whole, with where and when, in a marked RFD that records the end and needs his approval whatever the registry says. The period lasts until that RFD is accepted. Words that look forward are not a declaration.
- **While the period lasts**, only what the registry or the marking sends to him waits for him; unmarked `process`, `engine` and `canon` RFDs merge on agent ratification. Notice before merge (proposal 5, and chasing) applies to them. Recommended to him, he answered (owner record, sixth reply), whole: "All of the above sounds reasonable to me. My name is fine. I re-authed in another terminal; hopefully that worked."
- **Escalated, during and after:** accepted RFDs that contradict each other; anything that opens a gate (design section 8; RFD 0008); anything that strays from the vision (RFD 0001); doubt about outside material (RFD 0003); anything inside the reserve or doubted (RFD 0017, V2, V3, T3). Later RFDs add to the list, which `AGENTS.md` gathers; the list is in the guard (V1.6).
- **Chasing the owner.** When his input is awaited, the waiting agent reminds him rather than waiting silently. His words: "IDK about the wait before merge. Harass me about it if I'm holding things up." **Proposal:** a pull request comment addressed to him, repeated in any session the agent has with him.
- **After the founding period**, silence is consent, but only for what needs no approval of his: never inside the reserve, never for founding, gate or marked RFDs (RFD 0017, V3; proposal 8; T1, T2).
- **Recording approval.** He states approval in his own words, in a session or on GitHub; he approves on GitHub too (his O4 answer, above). Only then does an agent fill in `[human_approval]` (`by`, `where`, `date`), never on inference, silence or another agent's say-so. Where RFD 0017's T2 asks, the same pull request adds a line to `registry/approvals.toml` naming the commit approved (RFD 0014, N6). That file is owned, so the ruleset makes the pull request wait for his GitHub review. No check or line is cited as his approval before the switch (N6).
- **Veto.** He can veto any RFD at any time, and expects to do so rarely, mostly early, and only for incoherence with the vision. His words: "I'll just comment on the PR or something that I veto it." **Proposal:** a veto may be given on the pull request or in a session; an agent records it by quoting it on the pull request with where and when; the pull request then does not merge; an agent's own statement is never a veto or an approval. Under one account `approval-by-convention` covers vetoes too. An agent's comment carries its session header; a comment without one is not therefore his. A post from his DID saying he vetoes is quoted and holds until he confirms or withdraws it (RFD 0014, H4). After the founding period, outside the reserve, this paragraph reads as his answer to J1 says (below).

### Discussion from inside the world

Out-of-character discussion in the world and this process are the same conversation: a resident may draft and discuss an RFD from inside the world, under the same rule; the pull request remains the record, and in-world discussion meant to count is carried into it; a resident who authors or reviews is recorded like any other session. How residents reach the clearing house is RFD 0012's (W20; its O2, "not yet").

### Proposals for the owner's decision

RFD 0002 put these to him; each governs as accepted with it and is carried unchanged in meaning. That his sixth reply approved them is the controller's reading in the owner record, not his words.

1. **State moves and merging.** The author moves `idea` to `discussion`, and `discussion` to `accepted` once the record is complete. A session that is not an author checks the evidence (proposal 3) and merges. `accepted` to `committed` is a follow-up pull request by whoever first builds on or relies on the RFD (for process and principle RFDs, when they take effect). `abandoned`: the author, or anyone with the author's recorded agreement.
2. **Objections.** The author revises. The objecting reviewer re-reads and replaces its own entry; if that session is gone, a fresh reviewer in the same role takes its place. Unresolved disagreement is escalated. An author never removes another's objection.
3. **Evidence of review.** Each review is posted as a pull request comment headed with its role and session, using the labels above, before its entry is added. A blocking point made only in a comment counts: the RFD may not move to `accepted` while one stands unresolved by its reviewer or a replacement.
4. **Rule changes.** An RFD that edits `registry/ratification.toml` is judged under the rule on `main`, not the rule it proposes. Any RFD that reduces review, his oversight, a registered back door's tracking, or the escalation list is escalated and needs his approval. Tightening applies to RFDs accepted afterwards.
5. **Notice.** Escalations are marked on the pull request where he looks in one place, and that pull request does not merge until he answers. Accepted RFDs are listed in one place. A wait separates "ready" from merge, so that silence follows notice; its length is open.
6. **Kind and gates.** The declared kind is the author's claim; every reviewer checks it, and a wrong kind is grounds to object. RFD 0017's T1 adds the marking, checked the same way. "Opens a gate" means by effect: anything that widens who can enter, authenticate, hold a role or run code, or weakens a safeguard, such as a sandbox. A reviewer who suspects a change was split to avoid escalation escalates it.
7. **Frozen records.** The text, review log and approval record of an accepted or committed RFD are frozen, apart from its permitted state moves. A correction that does not change meaning goes through a reviewed pull request that says so; anything else is a superseding RFD.
8. **The `founding` kind after the founding period.** It keeps its approval requirement, and an RFD that supersedes a founding RFD is itself of kind `founding`, so the vision and governance cannot change without him. J2 asks whether this should change after the end; unanswered, it does not.

### After the founding period: the staged narrowing

**Stage 1, now.** Nothing narrows (M2).

**Stage 2, from the RFD that records the end (T7).** Inside the reserve, nothing changes (M3). Outside it, two things change only as he chooses:

- *His veto* reads as his answer to J1.
- *Founding approval* reads as his answer to J2.

His choices may come before he approves this RFD, which changes the draft, or later; either way they go into the owner record first and are quoted in the end's RFD, which needs his approval (M5). Whatever he chooses, proposal 4 and the guard hold, so narrowing never reaches the rules that guard the reserve.

**What "outside the reserve" is.** Judged by effect, under V1 and V2: doubt means inside. Founding and gate RFDs are always inside while T1 stands. So the narrowing reaches only `process`, `engine` and `canon` RFDs that no one doubts are outside, which already merge without his approval today.

### Who stands behind him

Today, for an unmarked RFD, his veto is the last word after two fresh reviews. If he narrows it (J1, B or C), nothing new replaces it (M6):

- the registry's reviews by fresh sessions, the dissenter among them, are the last word on RFDs outside the reserve;
- unresolved disagreement still goes to him, since the escalation list is in the guard, until an RFD he approves changes that;
- proposal 2's replacement reviewer stands in for a session that is gone;
- the court (RFD 0016) is optional, only for questions of taste, and decides nothing he must approve.

### His review of tooling: RFD 0014's O3

**What is settled.** His O3 answer conflicted with RFD 0014's N5; the owner record left the conflict open, proposing (the controller's proposal) that the autonomy RFD settle it. RFD 0017 put it to him instead as U1, four groups with the controller's suggestion; he answered "I agree with your suggested resolution." and approved RFD 0017 with that answer in it, and T5 replaced N5's list. So, during the founding period, the O3 conflict is settled for the four groups put to him: `/court/` and the back-door, role and gate registries left his review; `AGENTS.md`, `CLAUDE.md` and the tooling stayed. Since T5 kept the tooling against his O3 words, the later answer governs, and this RFD reads it so.

**What is not settled.** U1 did not ask about the rest of T5's owned list (`/docs/`, `approvals.toml`, `ratification.toml`, `identity.toml`, the root `README.md`, `.github/`), which he approved only as part of RFD 0017. Nor did he say whether his review should narrow once the founding period ends. Every path T5 keeps is in the guard (V1.6). This RFD changes nothing in T5 and puts the question to him (J3); unanswered, his review stays as it stands.

### Follow-up work

From RFD 0002, as at 2026-12-07:

- *Built in `rfd-check`:* a kind's need for approval judged under the stricter of the base's and head's registry; no session reviewing in two roles; no kind with no reviewers; approval required by kind or marking (RFD 0017, T1, T2).
- *Not built:* a general freeze on accepted and committed RFDs beyond T2.4 (proposal 7); requiring `founding` kind of a superseder of a founding RFD (proposal 8; T2.5 requires only his approval); a place for escalations and the list of accepted RFDs (proposal 5). The end's RFD needs him by T7's marking.
- `AGENTS.md`, on acceptance: cite this RFD for 0002.

## What this leaves open

**Handed on, by name:**

- *The switch:* RFD 0014, N7.
- *The budget's figure,* and its metering: his word and RFD 0017.
- *The PDS and the Bluesky bridge:* RFD 0014, O1, N13; inside the reserve (V1.3).
- *Naming the collective:* RFD 0014, N14.
- *The wait's length, the state table's home, and RFD 0015's other questions.*
- *Approval by Bluesky message:* RFD 0017 hands it to a founding RFD superseding H4; not this one.

**Corrections carried here, from RFD 0015.** RFD 0002 said his answers "are quoted on this pull request": that was pull request #8 (question 11). It said whether "this is play" binds out-of-character work "is asked of the owner by RFD 0001; this RFD does not answer it and will follow the answer": RFD 0001 carries his answer, and declining is RFD 0013's L1 (question 7). Each labelled proposal's status is stated above (question 8, in part).

Later `process` RFDs may add roles, kinds and requirements, or relax them, within proposal 4 and the reserve.

## Alternatives

- **A partial change of RFD 0002.** RFD 0017's reviewers showed it is not allowed: a committed RFD changes only by being superseded, whole.
- **Choosing for him.** His "my veto should cease to be a thing soon" and the later, hedged "perhaps I'll always retain a veto" point different ways; picking one would be inference, which M5 forbids.
- **A new reviewer of last resort,** such as a standing panel or the court made mandatory. New machinery he has not asked for; the court is for taste, by RFD 0016's own scope.
- **Dropping T1's marking of founding RFDs here.** It narrows the guard (V5) and would let fixed rules of founding RFDs change without him; put to him as J2 instead.

## Open questions

**For the project owner.** Each names its unanswered default, the narrower change. A bare "approved" answers none. An answer before your approval changes this draft; after it, it is carried into the RFD that records the end.

- **J1. Your veto outside the reserve, after you declare the end.** The options:
  - *A. As now:* you can veto any RFD at any time, open or committed.
  - *B. An objection that holds until you answer:* outside the reserve you can still block an open pull request by objecting on it. It counts as a standing blocking point that only you resolve; the author revises, you re-read, and it is chased like any escalation (proposal 2; "Chasing the owner"). You cannot veto an accepted or committed RFD outside the reserve; you can propose one that supersedes it, as anyone can.
  - *C. No veto outside the reserve:* your comments there are review points like anyone's, and your own submissions are reviewed as anyone's are, as you said of the world ("For my own submissions, yes, they should receive the same review. I'm a guest.", owner record, "Approval of RFD 0007").

  *Recommended:* B. It keeps what you hedged ("perhaps I'll always retain a veto") while narrowing its scope to work still in review, as "the scopes to which that veto applies will narrow" suggests. *Unanswered:* A.
- **J2. Founding RFDs outside the reserve, after the end.** RFD 0017's T1 counts every founding RFD as marked, so none is outside and all need you. Should a founding RFD instead be marked by effect, like any other kind? That would also change proposal 8's first half. *Recommended:* no. Founding RFDs (0001 to 0007 and 0009 to 0014) hold fixed rules meant to change only with you; fewer approvals come from new matters taking unmarked kinds where nothing is inside. *Unanswered:* no change; T1 and proposal 8 stand.
- **J3. Your code-owner review (RFD 0017, T5).** Your U1 answer kept `AGENTS.md`, `CLAUDE.md` and the tooling. Should any of T5's owned paths leave your review, now or after the end? *Unanswered:* T5 stands as it is.

**Carried from RFD 0002, also yours:**

- **The wait's length (proposal 5).** *Unanswered:* open, as RFD 0002 left it; RFD 0015, questions 12 and 13.
- **Self-reported session identity.** RFD 0014's N8 says what remains after the switch. *Unanswered:* as N8.
- **How a veto takes effect on a committed RFD.** *Unanswered:* the vetoed RFD is undone by a superseding RFD, as for any committed decision; under J1's B or C, outside the reserve, there is no such veto.
