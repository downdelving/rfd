+++
number = 28
title = "Exception 5 for a tool added to an admitted door: RFD 0026 PL1 widened"
state = "discussion"
kind = "founding"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-11-pl1-tools-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-11"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-11-rfd0028-generalist-k3v8" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-11"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-11-rfd0028-dissenter-k4q8" }
+++

# Exception 5 for a tool added to an admitted door: RFD 0026 PL1 widened

## Decision

**In short, for the project owner:**

1. *What this is.* The small founding RFD you picked. Today RFD 0026 lets exception 5 count as closed when a new *door* is put to you, but not when a new *tool* is added to a door you already have. This RFD changes that one point. A tool added later counts the same way once PL3's crash runs pass on the commit that adds it. Next in line is `say` (RFD 0027, `rfd` #93).
2. *What it does not show.* It does not show that your disk keeps what it says it saved. That stays unverified, as it is under 0026.
3. *What stays.* Everything else in 0026: PL2 to PL4, the risk table, and O9 and O10. Exception 5 stays open for the milestone door served on any other machine.
4. *Cost.* No money and no hardware. One approval from you.

**Kind.** `founding`. RFD 0026 says that changing PL1 to PL4 "takes a superseding founding RFD, escalated", and 0026 is itself `founding` (RFD 0018, proposal 8). So this RFD needs two reviews and his approval (`registry/ratification.toml`; RFD 0017, T2.5).

**Marking.** `reserve = true`. Every `founding` RFD is marked (RFD 0017, T1). It also takes up the matter of RFDs 0011, 0025 and 0026, which are all marked (T3).

**Gates.** Under 0008 I16, questions 1 to 5 are no. Question 6 is yes, because this RFD lets a safeguard count as met without the verification it names, for more than it did before. So nothing is opened here. PL1 is *applied* to a tool only by the accepted RFD that adds the tool, and every new tool takes his recorded word (0008 I17, O7). That RFD cites this RFD and PL3's runs.

**Supersedes RFD 0026, narrowly.** It does not read alongside 0026. Two RFDs that both state PL1 would contradict each other, and 0026's fixed ground allows a change only by supersession. So this RFD incorporates *RFD 0026's text as at commit `6ce2aaa`, `rfd/0026-power-loss-as-damage/README.md`*, which is part of this RFD. With it come RFD 0025 and RFD 0011 as 0026 carries them. All of that text governs as written, except that PL1 reads as given below, and in PL3 items 1 and 4 "the commit its `gate` RFD puts to him" and "a door built there" also mean the commit that adds a tool under PL1 and a tool built there.

From acceptance, a reference to RFD 0026 (or through it to 0025 or 0011) in an accepted RFD or in `AGENTS.md` reads as a reference to this RFD. Until then this RFD names 0026 in its text only (AGENTS.md, "Supersession"). The pull request that accepts this RFD does four things:

- adds `supersedes = [26]` here;
- sets RFD 0026 to `superseded`, with `superseded_by = 28`;
- adds his approvals lines for both RFDs (RFD 0017, T2.4);
- corrects the sentence in `AGENTS.md`'s "Back doors" that says exception 5 stays open "for putting to him a further tool".

This RFD's own questions start at O11.

Sources, read on 2026-12-11: AGENTS.md; RFDs 0006 (P20, O1), 0011 ("The door that exists"), 0017 (T1), 0018, 0021 (L1), 0022 ("Exception 5", S3, S8), 0025 ("The fixed ground") and 0026; and the draft RFD 0027 (`rfd` #93, S8).

## Why

RFD 0026's PL1 leaves exception 5 open for a tool added to a door already registered. The controller ruled on 2026-12-10, as PL1 records, that such a tool "joins by an accepted RFD under 0022 S3 or as a question under I17, not by the door's own `gate` RFD, so PL3's runs on that door's commit would not bind it". This RFD closes that gap. It makes PL3's runs on the commit that adds the tool the condition, cited in the RFD that adds it.

He chose this, whole, in the controller's Claude Code session `cf9414df-3485-4c57-aeeb-ff2346113c99`, at 2026-12-11T18:42:16Z, by picking an option in a question: "Small founding RFD (Recommended)". The option he picked read: "A short founding RFD amends 0026 PL1, so a tool later added to an admitted door counts once PL3's crash runs pass on that tool's own commit. You approve it once. Nothing else changes." This is a go-ahead to draft. It is not his approval of this text, and it answers no question here. He rejected the other two options: retiring the milestone door (0022 O2), and a power-loss test.

**This widens what 0026 lets be put to him, and the risk is of the same kind.** The widening is real: more code can reach his world without a power-loss test. The risk is still the same kind, for four reasons:

- An added tool runs in the same server, on the same machine and disk.
- It writes through the same store, ledger and use log that PL3's kill and LazyFS loops exercise.
- Each of its calls is in the use log, as the door's own tools' calls are.
- PL3's runs bind the tool's own commit, as they bound the door's under 0026.

What a power cut could lose is still 0026's "What is risked" table. That holds only if the tool keeps nothing of a new kind. So the RFD that adds the tool says what, if anything, the tool writes that the table does not list. PL4 item 5 (quarantine and redaction records) and item 6 (outsiders) still end the reading for tools as for doors.

## Proposal

**PL1, as it reads from acceptance** (fixed, as 0026 has it):

> **PL1. Exception 5, closed for putting doors and their added tools to him.** Exception 5 counts as closed, and for nothing else, for two purposes. The first is putting a further door to him (the "door" in "before any further door or tool is put to him"), with the tools its own `gate` RFD puts to him with it; PL3 item 1 binds them on that commit. The second is putting to him a tool added, by an accepted RFD, to a door already admitted on this reading (the "tool" in that sentence). Either way, it counts as closed only while PL2 and PL3 are met and nothing in PL4 has happened. For an added tool, it also counts only if PL3's runs pass on the commit that adds the tool: the short kill loops of the store, the ledger and the use log in `ci`, and `crash` on that commit's tree, where "failed" and "not run" both count as not passing. The RFD adding the tool cites those runs. Exception 5 stays open for the milestone door being served on any other machine. "Durably" stays unverified against power loss. Any RFD that puts a door or tool to him on this reading says so in its Decision, says what the tool writes that "What is risked" does not list, and cites this RFD.

## What this leaves open

- 0006 O1 and the power-loss test, which he deferred "for the time being".
- 0026's O9 and O10, and every other question 0026 carried, stand as they were left.
- RFD 0027 waits on this RFD's acceptance. Its S8 then cites this RFD instead of choosing a route.

## Alternatives

- *Retire the milestone door first* (0022 O2). He rejected it.
- *A power-loss test.* He deferred it and rejected it here.
- *Have each tool's `gate` RFD argue the point itself.* A `gate` RFD cannot read founding text (0022, "Exception 5").

## Open questions

**For the project owner.** A bare "Approved." leaves O11 at its default and is not your ruling on it.

- **O11. Tools that store nothing.** Must a tool that writes nothing to disk, like `say`, still wait for `crash` on its own commit? *Default:* yes. It costs a CI run, and whether a tool "stores nothing" is a claim the run helps check.
