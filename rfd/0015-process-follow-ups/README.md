+++
number = 15
title = "Process follow-ups after the founding RFDs"
state = "idea"
kind = "process"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-final-fixes" },
]
+++

# Process follow-ups after the founding RFDs

## Why

RFDs 0001 to 0004 are committed, and a committed RFD changes only by being superseded (RFD 0002, "States and supersession"); a correction that does not change meaning goes through a reviewed pull request that says so (RFD 0002, proposal 7). A review of the whole repository after they were committed found rules RFD 0002 states that nothing enforces or that have no home, two places where committed RFDs disagree or hand a question to each other, and a few errors of fact. This RFD collects them, so that they are not lost, for the first `process` RFD to settle. It contains no decision.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything; no decision has been made. In particular, whether these are settled together or split across several RFDs, and which of them need the project owner's approval under RFD 0002 proposal 4.

## Alternatives

None recorded yet.

## Open questions

Rules RFD 0002 states that nothing enforces:

1. **Proposal 8.** RFD 0002:200-202: "an RFD that supersedes a founding RFD is itself of kind `founding`". `rfd-check` does not check it: a `process` RFD that supersedes a `founding` one passes. Should the check enforce it?
2. **Changing an RFD's kind.** RFD 0002 proposal 6 (0002:191-195) leaves the declared kind to reviewers, and proposal 7 (0002:196-199) freezes only accepted and committed RFDs. Nothing stops a pull request changing the `kind` of an existing RFD. Should it be blocked, and from which state?
3. **Reductions need the owner.** RFD 0002:184-186 (proposal 4): an RFD that reduces review, the owner's oversight, a registered back door's tracking, or the escalation list "is escalated and needs the owner's approval". A `process` RFD, which needs no owner approval under the registry, could set `human_approval = false` for `founding`. How is this enforced?
4. **A registry edit comes with an RFD.** RFD 0002:59-60: the rule "changes by an RFD of kind `process` that edits the registry". A pull request may today edit `registry/ratification.toml` or `registry/back-doors.toml` with no RFD and pass. Should the check require one, and for which registry?
5. **A home for the state table.** RFD 0002:110-111 defers the states and allowed moves to `AGENTS.md`, which any pull request may change. Should the table be stated in an RFD?

Where committed RFDs disagree or hand a question to each other:

6. **The freeze and removal.** RFD 0002:113 ("A committed RFD changes only by being superseded"), proposal 7 (0002:196-199) and RFD 0004:140-141 allow no edit to a committed RFD's text. RFD 0003:205 and 223-229 let the owner, or any agent in an emergency, pull material "at once" from "the repository's current files", and founding canon will live in RFD text. Once the freeze check RFD 0002:210-211 asks for is built, it would block an emergency removal of a real person's details. What exception does the freeze need, stated before the check is built?
7. **Declining out-of-character work.** RFD 0001:247-251 leaves "may an agent decline out-of-character work it has been asked to do, such as an assigned review?" to RFD 2. RFD 0002 does not answer it, and RFD 0002:225-226 says whether "this is play" binds out-of-character work "is asked of the owner by RFD 0001; this RFD does not answer it and will follow the answer", although RFD 0001:71-93 already carries the owner's answer. RFD 0001:250-251 bars any loss of role or standing for declining. Who answers the question, and how is 0002:225-226 corrected? Draft RFD 0013 also asks it.

The record of the owner's answers:

8. **The sixth reply.** RFD 0002:132 quotes the owner's reply "All of the above sounds reasonable to me" for one proposal. Each committed RFD's open questions still ask the owner to "confirm, change or strike" its labelled proposals (for example RFD 0002:238). How is the owner's answer recorded against each labelled proposal in RFDs 0002, 0003 and 0004, so that a reader can tell what was put to him and what he said?

Errata in committed text, each a correction that may not change meaning (RFD 0002, proposal 7):

9. RFD 0004:178 says RFD 3 carries the owner's worked example "in full"; RFD 0003:151 gives it with stage 3 abridged.
10. RFD 0001:73 says the owner spoke "in the design session"; the answer was given in the working session during execution.
11. RFD 0002:36-38 says the owner's answers "are quoted on this pull request" without naming it; it is pull request 8.

The wait before merge:

12. **Its length.** RFD 0002:189-190 (proposal 5): "a wait separates 'ready' from merge, so that silence follows notice; its length is open", and RFD 0002:241-243 leaves the length to the owner. What interim length applies, so that "open" is read neither as zero nor as an indefinite stall?
13. **A suggested interim practice**, from the reviews of RFD 0002, not adopted: list the ready RFD, chase the owner once, then merge. Should it be adopted, changed or dropped?
