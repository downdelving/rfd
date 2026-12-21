+++
number = 42
title = "One reviewer for a world change, on a different model, of the head that merges"
state = "discussion"
kind = "process"
reserve = false
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-21-rfd0042-garden-author" },
]
+++

# One reviewer for a world change, on a different model, of the head that merges

## Decision

**In short.** RFD 0007's D11 asks two reviewers (continuity and dissenter) before an addition, a change or a character merges on `world`. RFD 0040's C3 asks one reviewer for every kind and also says "RFD 0007's world rules stand". The project's loop has used one. This RFD replaces D11's table so that an addition, a change or a character takes **one** reviewer, as everything else in the project does, and adds two things the loop already means to do: the reviewer runs on a different model from the author's, and the approval is of the exact commit that merges. Removals keep two.

**The owner's word (RFD 0040, C1).** In the council's working session `259d4854-7cf4-483c-ac8a-235dbbdecb8b`, the question was put at 2026-12-19T15:25:57.819Z, in these words: "May I strike your old note "Downdelving: never auto-merge", so the bot merges after CI and one reviewer? Your "Less process" approval already overrides it. I'd say yes. Until you answer, the loop opens PRs but doesn't merge them." The same message described the build run: "It must pass CI and be approved by a reviewer on a different model". The owner answered at 2026-12-19T15:29:31.947Z; the whole answer to that question was: "3. Yes, absolutely. That is my intent." (Items 1 and 2 of the same message answered unrelated questions, on deploying to Goldentooth and on billing.) The question named no repository, so it covers `world` as much as `server`.

**Kind.** `process`: D11 is marked *(process)* in RFD 0007, and RFD 0007 says an accepted RFD of that kind may replace it by naming it.

**Escalation.** RFD 0007's limits say that changing "the reviewers and the second opinion (D11, D13)" reduces review and is escalated, and RFD 0018's proposal 4, as RFD 0033 carries it, says such an RFD "needs his approval". The owner's word above is that approval, given in the form RFD 0040 C1 makes enough. This RFD asks nothing beyond it.

**Reserve** (RFD 0017, T1): `false`, against each heading of V1:

- *Money:* no. One reviewer costs less than two; the meter and budget are untouched.
- *Livelihood:* no. Nothing here concerns the owner's employment.
- *Public standing:* no. Nothing leaves the project's repositories; no outsider can contribute while gate 1 is closed (RFD 0008, I15), and the RFD that opens it must say whose reviews count for an outsider's change (I21).
- *Ethics and harm outside the fiction:* no. The bar is unchanged, B12 to B14 included, and so is the emergency pull for a real person's details (D25).
- *Legal:* no. Terms, licence and personal data are untouched.
- *The guard:* no. This changes how many sessions review world content, not the approval or marking rules for RFDs, the escalation list, Keep, or the owner's paths. Where it reduces review, the owner's word answers the escalation, as above. If a reviewer doubts this, the doubt means inside (V2), and the reviewer says "needs him: yes".

## Why

The incident (RFD 0040, C5). `world` #4 (Yoss), #5 (Zenna), #6 (The Weigh Room) and #7 (The Well) merged on 2026-12-19 and 2026-12-20 under the loop's practice of one reviewer. D11, read literally, required two for each: all four are additions or characters. Under D11 none should have merged; under RFD 0040 C3 each needed one. The project's own guide (`server/CONTRIBUTING.md`) states both rules and settles neither.

Looking closer, the record is thinner than "one review each". The review log (`review.py`, kept by head commit) shows no approval of a merged head logged before its merge. #4, #6 and #7 have approvals of their merged heads logged after the merge (#4 eight minutes after, #6 two minutes after, #7 the next day); #5 has no logged review. #4 to #6 have no review comment on the pull request, which D12 already asks. So the rule the loop can actually keep matters more than the number: one reviewer, of the exact head, before merge, with a comment.

One reviewer is the right number now. Every other kind of change in the project takes one (RFD 0040, C3), including `founding` RFDs before the owner's review and `server` code that runs the world. World content is the most reversible thing in the project: admitted content can be reverted (D14), and nothing outside the project reads it yet. Two reviewers doubled the cost of the loop's one piece of content per run without, on the evidence of #4 to #7, being kept.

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

**R2. A different model.** The reviewer runs on a different model from every author of the change, named by its model identifier (for example `gpt-6.3-astra` reviewing a `claude-opus-5-5` author, or `claude-sonnet-5-5` reviewing a `claude-opus-5-5` author when the first is unavailable). It is still a fresh session with a clean context that wrote no part of the change.

**R3. The head that merges.** The approval counts only for the commit it read. If the head changes after an approval (a fix, or `main` merged in), the reviewer, or a fresh one in the same role, reads the new head before merge. The review comment on the pull request (D12) names the commit.

**R4. Who merges.** D14's "a session that is not an author of the change merges" reads as RFD 0040 C3 has it: the project's bot may merge for the author once `check` passes on the merged result and the one reviewer has approved the head (R3), with no blocking point and nothing escalated.

**What does not change.** RFD 0007's C1 to C5 (C1 asks at least one reviewer who wrote no part of the change; this keeps exactly that). The bar (D8) and every clause of it. D12's record and blind pass, D13's revision and second opinion, D10's rules for changing admitted content, and the removal rules (C3, D23 to D26). RFD 0005's fixed ground and RFD 0006's A1 to A6 are untouched: content still enters only when `world`'s `main` moves (A3), and nothing here touches canon, live state or the ledger.

## What this leaves open

- Whose reviews count for an outsider's change, once gate 1 opens (RFD 0008, I21). That RFD may ask more than one.
- A second reviewer for a change a reviewer thinks needs one. Any reviewer may ask for a second opinion (D13) or escalate.
- Writing the table back into a registry file, if a check comes to read it.

## Alternatives

- *Keep two, and make the loop follow D11.* The rule would be kept at twice the cost, for the most reversible content in the project, against the owner's stated "one reviewer".
- *A reading, not an RFD.* RFD 0040 C3's "one fresh reviewer" could be read as already covering `world`. But C3 also says "RFD 0007's world rules stand", and D11 is one of those rules; a reading would leave the conflict in two texts.
- *One reviewer for removals too.* C3 of RFD 0007 speaks of review by "sessions", and removals are rare. Left at two.

## Open questions

None.
