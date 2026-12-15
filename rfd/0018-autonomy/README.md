+++
number = 18
title = "Process, and the owner's veto after the founding period"
state = "superseded"
kind = "founding"
reserve = true
supersedes = [2]
superseded_by = 33
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-autonomy-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-07"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-autonomy-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-07"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-07-autonomy-dissenter" }

[human_approval]
by = "ndouglas"
where = "Pull request #63, review with state 'Approved' from the ndouglas account at 2026-12-07T14:17:16Z (https://github.com/downdelving/rfd/pull/63#pullrequestreview-6222862810), on commit edac37b, confirmed by the project owner in the working session with 'Approved on defaults.'. Text approved as at commit edac37b. Recorded in docs/2026-12-04-owner-record.md, 'Approval of RFD 0018'."
date = "2026-12-07"
+++

# Process, and the owner's veto after the founding period

## Decision

The project decides things by RFD. Agents ratify RFDs among themselves under a rule kept as data in [`registry/ratification.toml`](../../registry/ratification.toml). The rule is provisional and changes by RFD. The project owner can veto at any time, approves the founding RFDs, and is asked about a short list of matters. This RFD is the authoritative statement of the process. Where `AGENTS.md` differs, this RFD governs and `AGENTS.md` is corrected. Mechanics (numbering, worktrees, front matter, the check command) are in `AGENTS.md`.

**In short, for the project owner:**

1. This RFD restates RFD 0002 whole, so that 0002 can be superseded, keeping every rule's meaning, section name and proposal number.
2. Until the RFD recording the end of the founding period is accepted, nothing changes: your veto and your approval of founding RFDs stand exactly as RFD 0002 has them.
3. Inside your reserve (RFD 0017, V1), your veto and approval stay whole unless you narrow them yourself (V3 to V5).
4. What happens after that to your veto outside the reserve (J1), and to founding approval (J2), is decided only by your answers before you approve this RFD. Unanswered, both stay as they are; a later answer needs a founding RFD that supersedes this one (and, for a "yes" to J2, a `gate` RFD).
5. Your code-owner review stays as RFD 0017's T5 has it (J3).

**What it supersedes.** RFD 0002, whole. Until accepted it names 0002 in its text only, as `rfd-check` requires. The pull request accepting it adds `supersedes = [2]`, sets RFD 0002 `superseded` with `superseded_by = 18`, and adds two lines of his to `registry/approvals.toml`, one for RFD 0018 and one for RFD 0002 (RFD 0014, N6; RFD 0017, T2.4). From then on, every reference to RFD 0002 in an accepted RFD or in `AGENTS.md`, RFD 0017's V1.6 included, reads as a reference to this RFD.

**What else it changes in accepted RFDs: nothing,** unless he answers J2 "yes" before approving it, which would replace RFD 0017's T1, first bullet, as it applies to `founding` only, under 0017's handoff to this RFD by number; `gate` RFDs stay always marked. It takes up RFD 0017's two handoffs ("What it hands on") and answers neither on his behalf. It makes three corrections to 0002's text that change no meaning, from RFD 0015's questions 7, 11 and, in part, 8 ("What this leaves open").

**Kind.** `founding`: it supersedes a founding RFD (proposal 8). Founding RFDs are always marked (RFD 0017, T1), and its matter is in the guard (V1.6), so it needs his approval.

### The fixed ground

Only these six are fixed. Changing one takes a superseding founding RFD, with his approval.

- **M1. Nothing of 0002 is lost.** Every rule of RFD 0002 that no accepted RFD has changed keeps its meaning here, under the same section name and proposal number. A reference to RFD 0002, by section, number or topic, reads the same against this RFD, except as an answer of his to J1 or J2, written in before acceptance under M5, says from stage 2.
- **M2. Nothing narrows before the end is recorded.** Until the RFD recording the end of the founding period (RFD 0017, T7) is accepted, his veto over any RFD and his approval of founding RFDs stand exactly as RFD 0002 has them. No session's reading of a remark of his as a declaration moves this.
- **M3. Inside the reserve, his.** Inside the reserve his veto and approval stay whole, during the founding period and after it, unless he narrows them himself: his veto by his own words (RFD 0017, V4), his approval only by an RFD superseding 0017 with his approval (V3, V5); silence is never consent there (V3). This RFD proposes no narrowing inside.
- **M4. The guard is his.** How the founding period ends, any narrowing of his veto or approval, and any narrowing of the reserve, of T1's marking or of T5's owned paths, take his recorded approval (RFD 0017, V1.6, V5, V6). Widening V1's list is a change to RFD 0017 and needs him too (T2.5); marking more RFDs needs no one.
- **M5. Only his answer narrows, and only by founding RFD.** His veto or founding approval outside the reserve narrows only by his own recorded words choosing how, written into this RFD before acceptance or into a founding RFD that supersedes it, with his approval. Words that look forward are not a declaration or a choice, and silence never narrows anything.
- **M6. Nothing new stands in for him here.** This RFD builds no new reviewer of last resort; what leaves his review falls to review that exists. Later RFDs may still add reviewer roles under proposal 4.

Everything else in "Proposal" keeps the status RFD 0002 gave it.

Sources: RFDs 0001 to 0017, the [owner record](../../docs/2026-12-04-owner-record.md), `AGENTS.md`, `rfd-check` and the ruleset on `main`, read on 2026-12-07.

## How to read this

**Settled** marks what his recorded words or an accepted RFD fix. Each quotation of him is exact, with its section of the owner record; nothing else here is his. Recommendations are this RFD's, not his.

**Settled, and not decided again:**

- Second set of answers, 2026-12-04: "We should end the founding period explicitly, IMHO, at a later date. I'll know it when I see it." And: "I'll just comment on the PR or something that I veto it."
- "Autonomy, a budget, the PDS and the domain, and the scope of his veto", 2026-12-06: "I would like to start migrating in the direction of this being a more autonomous system. I think, in other words, that we're going to soon be out of the initial "founding" period, and my veto should cease to be a thing soon."
- Same section, later: "Since any activities there would reflect back on me, I would like to reserve a veto in that subject area. Which connects with what we were discussing about the veto - perhaps I'll always retain a veto, but the scopes to which that veto applies will narrow."
- "Approval of RFD 0014, and answers", 2026-12-06. O3: "No, that's not really worth my time IMHO. I'm already just skimming, TBH." O4: "From this point, I believe I would only like to approve processes that could receive my veto."
- "What he meant on RFD 0014's O4", 2026-12-06: "04: Yes, my approval should be needed only for things inside my reserve. And I can approve those on GitHub; having a record there is less ambiguous."
- "Answer on RFD 0017's U1", 2026-12-06: "I agree with your suggested resolution."

**What his words do not settle.** Both remarks on his veto are hedged: "I think, in other words, that ... my veto should cease to be a thing soon" came first, and "perhaps I'll always retain a veto" later. Neither declares the founding period over (RFD 0017, V6), and neither chooses between the options in J1. His wish that approval be needed "only for things inside my reserve" changes nothing by itself (owner record, "What he meant on RFD 0014's O4").

## Why

RFD 0017 found that committed RFD 0002 cannot be changed in part, and handed his veto and founding approval to "the founding RFD that supersedes RFD 0002". So this RFD restates 0002 whole and stages the narrowing so that nothing moves before he says so.

## Proposal

### Ratification

- One RFD per branch, `rfd/NNNN-slug`. Its pull request is the discussion and the record. RFDs are never deleted or renumbered.
- Each RFD declares a `kind`. [`registry/ratification.toml`](../../registry/ratification.toml) says, per kind, which reviewer roles must approve, how many distinct sessions, and whether his approval must be recorded. Read the file, not memory, this RFD or `AGENTS.md`. The registry also describes each role; a reviewer judges in the role it was given.
- An `object` entry in the front matter blocks acceptance.
- The rule is provisional. It changes by a `process` RFD that edits the registry. Which kinds need his approval is the registry's to say, except that RFD 0017's T1 and T2 add RFDs that are marked, always count `founding` and `gate` as marked, and are written into the check.
- **Owner's rulings.** Second set, 2026-12-04: "No reviewer should fill two roles." (read as: on the same RFD) and "No kind of submission can enter without review. To that end, I would say that even creating a character is subject to review." (read as also: no registry kind may require zero reviews). `rfd-check` enforces both readings.

### Who may review

A fresh session or subagent with a clean context, given the RFD, the design document and the committed RFDs, and not the author's reasoning, except when re-reading an RFD it objected to. Not an author. Authors and reviewers are recorded by harness, model and session; mixing them is encouraged.

### Review comments

Reviews use [Conventional Comments](https://conventionalcomments.org/), at his suggestion ("I would suggest using a system like Conventional Comments to make intentions/expectations clear on reviews.", second set): each point starts with a label saying what it is and whether it blocks, as `label (decoration): subject`. **Proposal**, with the same provisional status as the numbered proposals:

- `issue (blocking)`: an objection, resolved before acceptance.
- `question (blocking)` or `question (non-blocking)`: the reviewer needs an answer.
- `suggestion (non-blocking)`, `nitpick (non-blocking)`, `note`, `praise`: never block.

An `object` review contains at least one blocking point; an `approve` review none. An unlabelled point in an `object` review blocks. Only its reviewer, or a replacement in the same role, relabels or resolves it.

### What the process rests on for now

RFD 0002 listed three weaknesses: one GitHub account for all; self-reported session ids and review entries; the same account can merge. RFD 0014's N8 says what each becomes after the switch (N7). As at 2026-12-07, sessions commit as the GitHub App and a ruleset on `main` requires `rfd-check` and code-owner review, but the switch is not made: sessions can still read his credentials, and `approval-by-convention` stays registered. Until then the process holds by honesty and the visibility of the pull request.

### States and supersession

The states and allowed moves are as `AGENTS.md` lists them and `rfd-check` enforces (where they should live is RFD 0015's question 5). A committed RFD changes only by being superseded. To supersede A with B: while B is `idea` or `discussion` it names A in its text only; the pull request moving B to `accepted` adds A to B's `supersedes` and sets A to `superseded` with `superseded_by` naming B. The check fails if either half is missing. If A needs his approval, so does B, and moving A needs his line (RFD 0017, T2.4, T2.5).

### The project owner

- **Founding period.** The founding RFDs need his explicit approval. He answered that the period ends explicitly, when he declares it: "We should end the founding period explicitly, IMHO, at a later date. I'll know it when I see it." This replaces the milestone in design section 6; there is no automatic trigger. **Proposal**, as RFD 0017's T7 states it: his declaration goes first into the owner record by its own reviewed pull request, then is quoted whole, with where and when, in a marked RFD that records the end and needs his approval whatever the registry says. The period lasts until that RFD is accepted. Words that look forward are not a declaration.
- **While the period lasts**, only what the registry or the marking sends to him waits for him; unmarked `process`, `engine` and `canon` RFDs merge on agent ratification. Notice before merge (proposal 5, and chasing) applies to them. Recommended to him, he answered (owner record, sixth reply), whole: "All of the above sounds reasonable to me. My name is fine. I re-authed in another terminal; hopefully that worked."
- **Escalated, during and after:** accepted RFDs that contradict each other; anything that opens a gate (design section 8; RFD 0008); anything an agent judges to stray from the vision (RFD 0001); doubt about outside material (RFD 0003); anything inside the reserve or doubted (RFD 0017, V2, V3, T3). Later RFDs add to the list, which `AGENTS.md` gathers; the list is in the guard (V1.6).
- **Chasing the owner.** When his input is awaited, the waiting agent reminds him rather than waiting silently. His words: "IDK about the wait before merge. Harass me about it if I'm holding things up." **Proposal:** a pull request comment addressed to him, repeated in any session the agent has with him.
- **After the founding period**, silence is consent, but only for what needs no approval of his: never inside the reserve, never for founding, gate or marked RFDs (RFD 0017, V3; proposal 8; T1, T2).
- **Recording approval.** He states approval in his own words, in a session or on GitHub; he approves on GitHub too (his O4 answer, above). Only then does an agent fill in `[human_approval]` (`by`, `where`, `date`), never on inference, silence or another agent's say-so. Where RFD 0017's T2 asks, the same pull request adds a line to `registry/approvals.toml` naming the commit approved (RFD 0014, N6). That file is owned, so the ruleset makes the pull request wait for his GitHub review. No check or line is cited as his approval before the switch (N6).
- **Veto.** He can veto any RFD at any time, and expects to do so rarely, mostly early, and only for incoherence with the vision. His words: "I'll just comment on the PR or something that I veto it." **Proposal:** a veto may be given on the pull request or in a session; an agent records it by quoting it on the pull request with where and when; the pull request then does not merge; an agent's own statement is never a veto or an approval. Under one account an owner's comment cannot be told from an agent's, so `approval-by-convention` covers vetoes too: an agent records only what the owner himself said. An agent's comment carries its session header; a comment without one is not therefore his. A post from his DID saying he vetoes is quoted and holds until he confirms or withdraws it (RFD 0014, H4). This paragraph holds as written until stage 2, and after it unless J1 is answered before acceptance (below).

### Discussion from inside the world

Out-of-character discussion in the world and this process are the same conversation: a resident may draft and discuss an RFD from inside the world, under the same rule; the pull request remains the record, and in-world discussion meant to count is carried into it; a resident who authors or reviews is recorded like any other session. How residents reach the clearing house is RFD 0012's (W20; its O2, "not yet").

### Proposals for the owner's decision

RFD 0002 put these to him; each governs provisionally, as it did once RFD 0002 was accepted, and is carried unchanged in meaning. That his sixth reply approved them is the controller's reading in the owner record, not his words.

1. **State moves and merging.** The author moves `idea` to `discussion`, and `discussion` to `accepted` once the record is complete. A session that is not an author checks the evidence (proposal 3) and merges; today that is a convention only. `accepted` to `committed` is a follow-up pull request by whoever first builds on or relies on the RFD (for process and principle RFDs, when they take effect). `abandoned`: the author, or anyone with the author's agreement recorded in the pull request.
2. **Objections.** The author revises. The objecting reviewer re-reads and replaces its own entry; if that session is gone, a fresh reviewer in the same role takes its place. Unresolved disagreement is escalated. An author never removes another's objection.
3. **Evidence of review.** Each review is posted as a pull request comment headed with its role and session, using the labels above, before its entry is added. A blocking point made only in a comment counts: the RFD may not move to `accepted` while one stands unresolved by its reviewer or a replacement.
4. **Rule changes.** An RFD that edits `registry/ratification.toml` is judged under the rule on `main`, not the rule it proposes. Any RFD that reduces review, his oversight, a registered back door's tracking, or the escalation list is escalated and needs his approval. Tightening applies to RFDs accepted afterwards.
5. **Notice.** Escalations are marked on the pull request where he looks in one place, and that pull request does not merge until he answers. Accepted RFDs are listed in one place. A wait separates "ready" from merge, so that silence follows notice; its length is open.
6. **Kind and gates.** The declared kind is the author's claim; every reviewer checks it, and a wrong kind is grounds to object. RFD 0017's T1 adds the marking, checked the same way. "Opens a gate" means by effect: anything that widens who can enter, authenticate, hold a role or run code, or weakens a safeguard, such as a sandbox. A reviewer who suspects a change was split to avoid escalation escalates it.
7. **Frozen records.** The text, review log and approval record of an accepted or committed RFD are frozen, apart from its permitted state moves. A correction that does not change meaning goes through a reviewed pull request that says so; anything else is a superseding RFD.
8. **The `founding` kind after the founding period.** It keeps its approval requirement, and an RFD that supersedes a founding RFD is itself of kind `founding`, so the vision and governance cannot change without him. J2 asks whether this should change after the end; unanswered, it does not.

### After the founding period: the staged narrowing

**Stage 1, until the RFD recording the end is accepted.** Nothing narrows (M2). His approval of founding RFDs is what the founding period is, so J2 takes effect only after it; J1 waits too, by the staging this RFD chooses, as RFD 0017 handed it on ("at the latest when he declares the founding period over"). He can bring both forward only by declaring the end.

**Stage 2, from that RFD's acceptance (T7).** Inside the reserve, nothing changes (M3). Outside it, his veto and founding approval are as this RFD's text then says. As drafted, with J1 and J2 unanswered, that is exactly as now. The RFD recording the end changes no text here; it only starts stage 2.

**How an answer gets here.** An answer to J1 or J2 given before he approves this RFD is written into it, as a rule taking effect at stage 2, and he approves the text that carries it. An answer given later changes settled text of a founding RFD (proposal 7), so it needs a founding RFD that supersedes this one, with his approval (proposal 8). A later "yes" to J2 also replaces RFD 0017's T1, first bullet, as it applies to `founding`, a *(gate)* default, which RFD 0008's rule for kinds allows only to a `gate` RFD or one the holding text hands it to by number; 0017 handed it to this RFD alone, so it then needs a `gate` RFD too.

**Inside, and marked.** As RFD 0017 keeps them apart: *inside* is by effect (V1, V2; doubt means inside); *marked* is T1's, and founding and gate RFDs are always marked. Whatever J1 says, a marked RFD still needs his approval to be accepted, to leave, or to change once accepted (T2), so he can always withhold it. What J1's B or C would remove is his veto over RFDs not inside by effect: open RFDs that are neither marked nor inside, and accepted or committed RFDs of any kind, founding and gate included.

### Who stands behind him

If J1's B or C is written in, this RFD adds nothing to replace his veto (M6):

- the registry's reviews by fresh sessions, the dissenter among them, are the last word on RFDs neither marked nor inside;
- unresolved disagreement still goes to him, since the escalation list is in the guard, until an RFD he approves changes that;
- proposal 2's replacement reviewer stands in for a session that is gone;
- the court (RFD 0016) is optional and only for questions of taste.

### His review of tooling: RFD 0014's O3

**What is settled.** His O3 answer conflicted with RFD 0014's N5, and the owner record left the conflict open. RFD 0017 put it to him as U1, quoting his O3 answer; he answered "I agree with your suggested resolution." and approved RFD 0017 with that answer in it. So for the four groups put to him it is settled: `/court/` and the back-door, role and gate registries left his review; `AGENTS.md`, `CLAUDE.md` and the tooling stayed. The later answer governs over O3.

**What is not settled.** U1 did not ask about T5's other owned paths (`/docs/`, the other registries, the root `README.md`, `.github/`), nor whether his review should narrow after the end. All are in the guard (V1.6). This RFD changes nothing in T5 and asks him (J3).

### Follow-up work this RFD asks for

From RFD 0002, as at 2026-12-07:

- *Built in `rfd-check`:* approval need judged under the stricter of base and head registries; no session in two roles; no kind without reviewers; approval by kind or marking (RFD 0017, T1, T2).
- *Not built:* reviewer roles and minimums read from the base's registry, and ratification checked only for RFDs whose state changes (proposal 4); today `ratification.toml` being owned (T5) is the defence. A general freeze on accepted and committed RFDs beyond T2.4 (proposal 7); requiring `founding` kind of a superseder of a founding RFD (proposal 8; T2.5 requires only his approval); a place for escalations and the list of accepted RFDs (proposal 5). The end's RFD needs him by T7's marking.
- `AGENTS.md`, on acceptance: cite this RFD for 0002.

## What this leaves open

**Handed on, by name:**

- *The switch:* RFD 0014, N7.
- *The budget's figure* and metering.
- *The PDS and the Bluesky bridge:* RFD 0014, O1, N13; inside the reserve (V1.3).
- *Naming the collective:* RFD 0014, N14.
- *The wait's length, the state table's home, RFD 0015's other questions.*
- *Approval by Bluesky message:* RFD 0017's handoff, not this RFD.

**Corrections carried here, from RFD 0015.** The pull request that quoted his answers to RFD 0002 was #8 (question 11). Whether "this is play" binds out-of-character work, which 0002 said it "will follow": RFD 0001 carries his answer, and declining is RFD 0013's L1 (question 7). Each labelled proposal's status is stated above (question 8, in part).

Later `process` RFDs may add roles, kinds and requirements, or relax them, within proposal 4 and the reserve.

## Alternatives

- **A partial change of RFD 0002.** RFD 0017's reviewers showed it is not allowed: a committed RFD changes only by being superseded, whole.
- **Choosing for him.** His two hedged remarks point different ways; picking one would be inference (M5).
- **A new reviewer of last resort,** such as a standing panel or a mandatory court: machinery he has not asked for.
- **Dropping T1's marking of founding RFDs here.** It narrows the guard (V5) and would let fixed rules of founding RFDs change without him; put to him as J2 instead.

## Open questions

**For the project owner.** Each names its unanswered default, the narrower change. A bare "approved" answers none. An answer before your approval is written into this RFD; after it, J1 and J2 need a founding RFD that supersedes this one (and, for a "yes" to J2, a `gate` RFD), each with your approval.

Your words on approval, for J1 and J2 ("Approval of RFD 0014, and answers", O4, 2026-12-06): "From this point, I believe I would only like to approve processes that could receive my veto." And, asked what you meant ("What he meant on RFD 0014's O4"): "04: Yes, my approval should be needed only for things inside my reserve."

- **J1. Your veto outside the reserve, from stage 2.** The options:
  - *A. As now:* you can veto any RFD at any time, open or committed.
  - *B. An objection that holds until you answer:* outside the reserve by effect you can still block an open pull request by objecting on it. Only your own recorded words resolve it: proposal 2's replacement reviewer and proposal 3's "or a replacement" never apply to it, and silence, however long, never resolves it; the author revises and chases you. You lose your veto over accepted or committed RFDs not inside by effect, founding and gate RFDs among them; you can propose one that supersedes such an RFD, as anyone can, and a marked one still cannot change without your approval (T2).
  - *C. No veto outside the reserve:* as B, without the objection. You hold no reviewer role, so a comment of yours there blocks nothing, whatever its label; if you say a matter is inside, it is escalated as doubted (RFD 0017, V2). Your comments are review points like anyone's, as you said of the world ("For my own submissions, yes, they should receive the same review. I'm a guest.", owner record, "Approval of RFD 0007").

  *Recommended:* B. It keeps what you hedged ("perhaps I'll always retain a veto") while narrowing its scope, as "the scopes to which that veto applies will narrow" suggests. *Unanswered:* A.
- **J2. Founding RFDs outside the reserve, from stage 2.** RFD 0017's T1 counts every founding RFD as marked, so all need your approval. Should a founding RFD instead be marked by effect, like any other kind? That replaces T1's first bullet as it applies to `founding` (gate RFDs stay always marked) and proposal 8's first half. *Recommended:* no, **which runs against your wish quoted above.** Founding RFDs (0001 to 0007 and 0009 to 0014) hold fixed rules meant to change only with you; fewer approvals can come from new matters taking unmarked kinds. This is this RFD's judgement, not a reading of you. *Unanswered:* no change; T1 and proposal 8 stand.
- **J3. Your code-owner review (RFD 0017, T5).** Your U1 answer kept `AGENTS.md`, `CLAUDE.md` and the tooling. Should any of T5's owned paths leave your review, now or after the end? *Unanswered:* T5 stands as it is.

**Carried from RFD 0002, also yours:**

- **The wait's length (proposal 5).** *Unanswered:* open, as RFD 0002 left it; RFD 0015, questions 12 and 13.
- **Self-reported session identity.** RFD 0014's N8 says what remains after the switch. *Unanswered:* as N8.
- **How a veto takes effect on a committed RFD.** *Unanswered:* the vetoed RFD is undone by a superseding RFD, as for any committed decision; under J1's B or C, outside the reserve, there is no such veto.
