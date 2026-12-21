+++
number = 42
title = "One reviewer for a world change, on a different model, of the head that merges"
state = "discussion"
kind = "process"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-21-rfd0042-garden-author" },
]

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-21"
reviewer = { harness = "claude-code", model = "claude-sonnet", session = "2026-12-21-rfd0042-dissenter-7c3f" }
+++

# One reviewer for a world change, on a different model, of the head that merges

## Decision

**In short.** RFD 0007's D11 asks two reviewers (continuity and dissenter) before an addition, a change or a character merges on `world`. RFD 0040's C3 asks one reviewer for every kind and also says "RFD 0007's world rules stand". The project's loop has used one. This RFD replaces D11's table so that, while gate 1 is closed, an addition, a change or a character takes **one** reviewer, as everything else in the project does, and adds two things the loop already means to do: the reviewer runs on a different model from the author's, and the approval is of the exact commit that merges. Removals and the emergency pull are unchanged, at two.

**The owner's word (RFD 0040, C1).** In the council's working session `259d4854-7cf4-483c-ac8a-235dbbdecb8b`, the question was put at 2026-12-19T15:25:57.819Z, in these words: "May I strike your old note "Downdelving: never auto-merge", so the bot merges after CI and one reviewer? Your "Less process" approval already overrides it. I'd say yes. Until you answer, the loop opens PRs but doesn't merge them." Earlier in the same message, the project's session (not the owner) described the build run: "It must pass CI and be approved by a reviewer on a different model, under a spending cap the agents can't edit." The owner answered at 2026-12-19T15:29:31.947Z; the whole answer to that question was: "3. Yes, absolutely. That is my intent." (Items 1 and 2 of the same message answered unrelated questions, on deploying to Goldentooth and on billing.)

That word was a yes to the bot merging after CI and one reviewer, put as striking an old note; it did not name `world` or D11. RFD 0040, which the owner approved, also says "RFD 0007's world rules stand". Reading the yes as covering `world` content would be an inference, and Keep 7 forbids inferring the owner's word. So this RFD is marked and asks the owner directly (O1).

**Kind.** `process`: D11 is marked *(process)* in RFD 0007, and RFD 0007 says an accepted RFD of that kind may replace it by naming it.

**Escalation.** RFD 0007's limits say that changing "the reviewers and the second opinion (D11, D13)" reduces review and is escalated, and RFD 0018's proposal 4, as RFD 0033 carries it, says such an RFD "needs his approval". D11 also sits beside the owner's settled lines ("No reviewer should fill two roles"), and RFD 0007 says a default that records the owner's answer changes only with the owner. So it needs the owner's approval, asked as O1.

**Reserve** (RFD 0017, T1): `true`. It reduces review and changes a default beside the owner's recorded answers, and RFD 0017 V1.6 puts the escalation list, which names D11, inside the guard. Doubt means inside (V2). It is accepted only with the owner's approval (RFD 0034, R1). Money, livelihood, public standing and legal matters are untouched: no outsider can contribute while gate 1 is closed (RFD 0008, I15), and R5 limits this RFD to that time.

## Why

The incident (RFD 0040, C5). `world` #4 (Yoss), #5 (Zenna), #6 (The Weigh Room) and #7 (The Well) merged on 2026-12-19 and 2026-12-20 under the loop's practice of one reviewer. D11, read literally, required two for each: all four are additions or characters. Under D11 none should have merged; under RFD 0040 C3 each needed one. The project's own guide (`server/CONTRIBUTING.md`) states both rules and settles neither.

Looking closer, the record is thinner than "one review each". The build reviewer's log (`review.py`'s `openai-reviews.jsonl`, by head commit; it also logs the Claude reviewer that stands in) shows, for #4 and #6, an approval of the merged head logged only after the merge (eight and two minutes after); #6's earlier approvals were of an older head. #5 has no entry in that log and no review comment; whether it was reviewed some other way is not recorded. #7 was reviewed properly: a Claude reviewer's approval of the merged head was posted on the pull request 85 seconds before the merge (its log entry was written later). #4 to #6 have no review comment on the pull request, which D12 already asks. So the rule the loop can actually keep matters as much as the number: one reviewer, of the exact head, before merge, with a comment.

The incident shows the rule was not kept; it does not by itself show that one is the right number. The case for one: every other kind of change in the project takes one (RFD 0040, C3), including `founding` RFDs before the owner's review and `server` code that runs the world. While gate 1 is closed, every change comes from the project's own sessions, and nothing outside the project reads the world yet. Most admitted content can be reverted (D14). The exception is a real person's details (B14), which stay in git history after a pull (RFD 0007, O3); B14 is on the bar the one reviewer applies, and the emergency pull (D25) is unchanged.

## Proposal

**R1. D11's table is replaced.** D11's first paragraph stands, with one change: its two roles become one. The one reviewer of an addition, a change or a character holds the `dissenter` role, assigned to find the strongest reasons not to admit it, and reads the change against canon and its neighbours as continuity did; the bar (D8) is what both readings test. The table reads:

| Class | What it is | Reviews |
|---|---|---|
| addition, change | adds an entity, or alters a statement about the world | one before merge |
| character | a character sheet, new or changed | one before merge |
| correction | no change of meaning: spelling, format, a broken reference, a repair or flag after a removal or a D10 change | one before merge, who confirms the class |
| release | a personal character joins the pool (D20) | one before merge |
| removal | removes content | two before merge; for an emergency pull (D25), two after it |

The owner's settled words in D11 stand: "No kind of submission can enter without review" and "No reviewer should fill two roles". With one role there is nobody filling two; where two reviewers remain (a removal), they are different sessions.

D11's sentence "The table is kept as data in `registry/admission.toml` in this repository" is struck: that file was never written, and this RFD holds the table until a check needs to read it.

**R2. A different model.** The reviewer runs on a different model from every author of the change, named by its model identifier, and from a different provider where one is available (for example `gpt-6.3-astra` reviewing a `claude-opus-5-5` author). When none is, a different model from the same provider stands in (say `claude-sonnet-5-5` for a `claude-opus-5-5` author), and the review comment says the provider's reviewer was unavailable and why. It is still a fresh session with a clean context that wrote no part of the change.

**R3. The head that merges.** The approval counts only for the commit it read. If the head changes after an approval (a fix, or `main` merged in), the reviewer, or a fresh one in the same role, reads the new head before merge. The review comment on the pull request (D12) names the commit.

**R4. Who merges.** D14's "a session that is not an author of the change merges" reads as RFD 0040 C3 has it: the project's bot may merge for the author once `check` passes on the merged result and the one reviewer has approved the head (R3), with no blocking point and nothing escalated.

**R5. While gate 1 is closed.** R1 and R4 hold only while gate 1 is closed (RFD 0008, I15), that is, while every change comes from the project's own sessions. The RFD that opens gate 1 says whose reviews count for an outsider's change (I21); until it does, D11's table as RFD 0007 wrote it governs again from the moment gate 1 opens.

**What does not change.** RFD 0007's C1 to C5 (C1 asks at least one reviewer who wrote no part of the change; this keeps exactly that). The bar (D8) and every clause of it. D12's record and blind pass, D13's revision and second opinion, D10's rules for changing admitted content, and the removal rules (C3, D23 to D26). RFD 0005's fixed ground and RFD 0006's A1 to A6 are untouched: content still enters only when `world`'s `main` moves (A3), and nothing here touches canon, live state or the ledger.

## What this leaves open

- Whose reviews count for an outsider's change, once gate 1 opens (RFD 0008, I21). That RFD may ask more than one.
- A second reviewer for a change a reviewer thinks needs one. Any reviewer may ask for a second opinion (D13) or escalate.
- Writing the table back into a registry file, if a check comes to read it.

## Alternatives

- *Keep two, and make the loop follow D11.* Twice the review sessions for each piece of content the loop adds, while every change is the project's own; and the loop's practice, which the owner said yes to, is one reviewer.
- *A reading, not an RFD.* RFD 0040 C3's "one fresh reviewer" could be read as already covering `world`. But C3 also says "RFD 0007's world rules stand", and D11 is one of those rules; a reading would leave the conflict in two texts.
- *One reviewer for removals too.* C3 of RFD 0007 speaks of review by "sessions", and removals are rare. Left at two.

## Open questions

**For the owner.**

- **O1. One reviewer for `world`.** May an addition, a change or a character on `world` take one reviewer instead of two, on a different model from the author's, while gate 1 is closed (R1 to R5)? The one reviewer reads the change against the canon and the bar, and tries to find reasons not to admit it. Removals stay at two. *Default: yes.* Without an answer, nothing changes: D11's two reviewers stand, and the loop holds `world` pull requests for a second reviewer.
