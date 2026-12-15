+++
number = 28
title = "Exception 5 for a tool added to an admitted door: RFD 0026 PL1 widened"
state = "superseded"
kind = "founding"
reserve = true
supersedes = [26]
superseded_by = 33
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-11-pl1-tools-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-11"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-11-rfd0028-generalist-r3q5" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-11"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-11-rfd0028-dissenter-r3x5" }

[human_approval]
by = "ndouglas"
where = "His words in the working session on 2026-12-11 at 19:12:51Z, whole: 'Approved.' (owner record, 'A small founding RFD, and approval of RFD 0028 (2026-12-11)'), on the text as at commit 7fbf743. Recorded by the acceptance commit of pull request #94, which merges only with an approving review from the ndouglas account on its head, confirmed by him in a session; the merge commit records both (RFD 0021, L1)."
date = "2026-12-11"
+++

# Exception 5 for a tool added to an admitted door: RFD 0026 PL1 widened

## Decision

**In short, for the project owner:**

1. *What this is.* The small founding RFD you picked. Today RFD 0026 lets exception 5 count as closed when a new *door* is put to you, but not when a new *tool* is added to a door you already have. This RFD changes that one point, for tools that keep nothing new. Such a tool counts once PL3's crash runs pass on the commit put to you. Next in line is `say` (RFD 0027, `rfd` #93), which meets this.
2. *What it does not cover.* A tool that keeps a new kind of record. That tool needs its own crash tests, or a founding RFD of its own.
3. *What it does not show.* It does not show that your disk keeps what it says it saved. That stays unverified, as it is under 0026.
4. *What else changes.* PL3 items 1 and 4 read for tools as for doors: the runs must pass on the commit put to you for the tool, and a failure there ends the reading for a tool built there. If a later change makes an added tool keep a new kind of record, the reading ends for that tool, and the change is a new ask to you. 0026's risk table gains one row, for the front door's own log.
5. *What stays.* Everything else in 0026: PL2 and PL4, the rest of the risk table, and O9 and O10. Exception 5 stays open for the milestone door served on any other machine. The pull request that accepts this RFD also marks 0026 superseded and corrects two sentences of `AGENTS.md`. Those are bookkeeping, and they carry no new rule.
6. *Cost.* No money and no hardware. One approval from you, and one answer (O11).

**Kind.** `founding`. RFD 0026 says that changing PL1 to PL4 "takes a superseding founding RFD, escalated", and 0026 is itself `founding` (RFD 0018, proposal 8). So this RFD needs two reviews and his approval (`registry/ratification.toml`; RFD 0017, T2.5).

**Marking.** `reserve = true`. Every `founding` RFD is marked (RFD 0017, T1). It also takes up the matter of RFDs 0011, 0025 and 0026, which are all marked (T3).

**Gates.** Under 0008 I16, questions 1 to 5 are no. Question 6 is yes, because this RFD lets a safeguard count as met without the verification it names, for more than it did before. So nothing is opened here. PL1 is *applied* to a tool only by the RFD that puts the tool to him, and every new tool takes his recorded word (0008 I17, O7). That RFD cites this RFD and PL3's runs.

**Supersedes RFD 0026, narrowly.** This RFD does not read alongside 0026. Two RFDs that both state PL1 would contradict each other, and 0026's fixed ground allows a change only by supersession. So this RFD incorporates *RFD 0026's text as at commit `6ce2aaa`, `rfd/0026-power-loss-as-damage/README.md`*, which is part of this RFD. With it come RFD 0025 and RFD 0011 as 0026 carries them. All of that text governs as written, except for the five places below.

1. PL1 reads as given under "Proposal".
2. In PL3 item 1, "the commit its `gate` RFD puts to him" also means the commit that the RFD adding a tool puts to him. In PL3 item 4, "a door built there" also means a tool built there.
3. In 0026's "What it supersedes, and how", the sentence "exception 5 stays open for putting a further tool to him and for the milestone door being served elsewhere" reads: exception 5 stays open for putting to him a further tool that PL1 does not cover, and for the milestone door being served elsewhere.
4. In 0026's Decision item 1, "a tool added later to a door already registered still waits for a real test" reads: a tool added later to a door already admitted counts as PL1 says, and any other added tool still waits for a real test.

5. In 0026's "What is risked" table, after the use log's row, a row is added: *What:* the front door's log (`door.log`, 0012 W21). *Lost by a power cut on such storage:* the latest connection, session and command lines; they are written unsynced, so the tail is likely lost, not just possibly. *How bad:* low, because it is not K3's use log and holds no arguments or speech (W21). *What limits it:* it is an operator's log, kept 30 days and never published (W21; `front.rs`), and nothing the world serves depends on it.

Items 3 and 4 are named by the controller's ruling (2026-12-11), following both reviews of round 1. Item 5 is the controller's ruling (2026-12-11), following round 2: 0026 omitted `door.log`, and the row is a small, honest change that closes that gap instead of carrying it forward.

From acceptance, a reference to RFD 0026 (or through it to 0025 or 0011) in an accepted RFD or in `AGENTS.md` reads as a reference to this RFD. Until then this RFD names 0026 in its text only (AGENTS.md, "Supersession"). The pull request that accepts this RFD does five things:

- adds `supersedes = [26]` here;
- sets RFD 0026 to `superseded`, with `superseded_by = 28`;
- adds his approvals lines for both RFDs (RFD 0017, T2.4);
- corrects two sentences in `AGENTS.md`'s "Back doors", so that they say what PL1 says: the one saying exception 5 "counts as closed for putting a further door to him, with the tools that door's own `gate` RFD puts to him with it, and for nothing else", and the one saying "It stays open for putting to him a further tool, one added to a door already registered";
- adds the option he picked, quoted under "Why", to the owner record (RFD 0021, L1 step 4).

This RFD's own questions start at O11.

Sources, read on 2026-12-11: AGENTS.md; RFDs 0006 (P20, O1), 0011 ("The door that exists"), 0017 (T1), 0018, 0021 (L1), 0022 ("Exception 5", S3, S8), 0025 ("The fixed ground") and 0026; the draft RFD 0027 (`rfd` #93, S8, SP2); `server`'s `main`, `.github/workflows/crash.yml` (his commit `e84a28e`) and `crates/downdelving/src/` (`door.rs`, `front.rs`, `mcp.rs`, `doors.rs`); and both reviews on `rfd` #94. Where this text relies on the controller's rulings, it says so. Those rulings are the controller's, not his.

## Why

RFD 0026's PL1 leaves exception 5 open for a tool added to a door already registered. The controller ruled on 2026-12-10, as PL1 records, that such a tool "joins by an accepted RFD under 0022 S3 or as a question under I17, not by the door's own `gate` RFD, so PL3's runs on that door's commit would not bind it". This RFD closes that gap for tools that keep nothing new.

**What he picked.** In the controller's Claude Code session `cf9414df-3485-4c57-aeeb-ff2346113c99`, at 2026-12-11T18:42:12Z, he picked an option in a question. The option was a label that the controller wrote: "Small founding RFD (Recommended)". Its text, whole, read: "A short founding RFD amends 0026 PL1, so a tool later added to an admitted door counts once PL3's crash runs pass on that tool's own commit. You approve it once. Nothing else changes." These are the controller's words, which he picked. They are not his own words. This is a go-ahead to draft. It is not his approval of this text, and it answers no question here. He did not pick the other two options: retiring the milestone door (0022 O2), and a power-loss test. The option said "Nothing else changes". In substance that holds, but the accepting pull request also does the bookkeeping that Decision item 4 lists.

**This widens what 0026 lets be put to him, and the risk is of the same kind.** The widening is real: more code can reach his world without a power-loss test. The risk stays the same kind only because PL1 is limited to tools that keep nothing new (the controller's ruling, 2026-12-11, following both reviews). Such a tool runs in the same server, on the same machine and disk. It writes only kinds of record that 0026's "What is risked" already lists, or that the door's admitted tools already write. For `mcp-front-door`, that is a line in `door.log` naming the command and its outcome (0012 W21; `server`'s `front.rs`). `door.log` is kept apart from the use log, its lines are written unsynced, and it is not under PL3's kill tests. RFD 0026 omitted it: it was not in 0026's table when 0026 let 0022's door be put to him, and 0026 never weighed it. This RFD adds it to the table (supersession item 5) rather than carry the gap forward. So an added tool that writes only such lines adds nothing to what a power cut could lose beyond that table.

PL3's runs on the commit put to him do not test the tool itself. Their loops never call it. What they show is that the existing writers still order and recover correctly on that tree. That is why PL1's condition about what the tool writes is a condition, not a disclosure. A tool that keeps a new kind of record falls outside the table, and the runs cannot see it. PL4 item 5 (quarantine and redaction records) and item 6 (outsiders) still end the reading for tools as for doors.

**`say` meets the condition.** RFD 0027's SP2 says the text of a `say` "is never written to the ledger, the store, the door log, the use log or any file". The only trace is a `door.log` line naming the command and its outcome, the same kind the door's other tools write.

## Proposal

**PL1, as it reads from acceptance** (fixed, as 0026 has it):

> **PL1. Exception 5, closed for putting doors, and tools added to them, to him.** Exception 5 counts as closed for two purposes, and for nothing else.
>
> The first is putting a further door to him (the "door" in "before any further door or tool is put to him"), with the tools its own `gate` RFD puts to him with it. PL3 item 1 binds those tools on that commit.
>
> The second is putting to him a tool that an RFD puts to him to add to a door already admitted on this reading (the "tool" in that sentence). This counts only if three things hold:
>
> - The tool writes nothing to any store beyond the kinds of record that "What is risked" lists, or that the door's admitted tools already wrote when the door was admitted (for `mcp-front-door`, its `door.log` line naming the command and its outcome, 0012 W21). A tool that keeps a new kind of record is not covered. It needs its own kill and LazyFS tests passing on the commit put to him, or a founding RFD.
> - PL3's runs pass on the commit that RFD puts to him: the short kill loops of the store, the ledger and the use log in `ci`, and `crash` on that commit's tree. "Failed" and "not run" both count as not passing.
> - That RFD cites those runs.
>
> Either way, it counts only while PL2 and PL3 are met, nothing in PL4 has happened, and, for an added tool, the tool still writes nothing beyond the first condition. A later change to the server that would make an added tool keep a new kind of record ends this reading for that tool. That change is a new ask to him, as 0022 S8.2 has it for doors, and it needs its own tests as the first condition says. Exception 5 stays open for the milestone door being served on any other machine. "Durably" stays unverified against power loss. Any RFD that puts a door or tool to him on this reading says so in its Decision, and cites this RFD. For a tool, that RFD also says how the tool meets the first condition.

## What this leaves open

- 0006 O1 and the power-loss test, which he deferred "for the time being".
- 0026's O9 and O10, and every other question 0026 carried, stand as they were left.
- Code that lands after the commit put to him, short of a new kind of record. For doors, 0022 S8.2 limits that code to narrowing. PL1 ends the reading for a tool that later keeps a new kind of record (the controller's ruling, 2026-12-11, following the dissenter's round 2); any other limit on later code is for the RFD adding the tool.
- `crash.yml`'s paths. His commit `e84a28e` added `crates/downdelving/src/uselog.rs`, `door.rs` and `uselog_crash.rs`. `door.rs` is the milestone door's code. A front-door tool that touches only `mcp.rs`, `front.rs` or `doors.rs` still needs his dispatch of `crash` (see O11).
- RFD 0027 waits on this RFD's acceptance. Its S8 then cites this RFD instead of choosing a route.

## Alternatives

- *Retire the milestone door first* (0022 O2). He did not pick it.
- *A power-loss test.* He deferred it on 2026-12-09, and did not pick it here.
- *Disclosure only.* An adding RFD would say what new records a tool keeps, and his word on that RFD would judge the risk. Both reviews and the controller's ruling rejected this, because it lets exception 5 count as closed for a risk that 0026's table does not hold.
- *Have each tool's `gate` RFD argue the point itself.* A `gate` RFD cannot read founding text (0022, "Exception 5").

## Open questions

**For the project owner.** A bare "Approved." leaves O11 at its default. It is not your ruling on O11, and PL1 then stays as written.

- **O11. A `crash` run on every added tool's commit.** Must every added tool wait for `crash` to pass on the commit put to you, even a tool that stores nothing, like `say`? *Default:* yes.

  *Why yes:* the run does not test the tool. It shows that the existing writers (the store, the ledger and the use log) still order and recover correctly on that tree. That makes it a cheap tripwire against a tool's change quietly touching their write paths.

  *What it costs:* a CI run. Also, possibly your dispatch. `crash` runs by itself on pull requests touching the store, the use log, `door.rs` and a few other paths (your commit `e84a28e`). A front-door tool's pull request that touches only `mcp.rs`, `front.rs` or `doors.rs` does not trigger it, so you would start it by hand.

  *A "no"* would be written into PL1 at P′ (RFD 0021, L1 step 2), dropping `crash` and keeping `ci`'s short loops.
