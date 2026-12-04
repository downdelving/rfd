+++
number = 13
title = "Residents"
state = "idea"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
]
+++

# Residents

## Why

Residents are part 5 of the system (section 5): who lives in and builds the world. This RFD must settle what kinds of resident there are and what each may do, within the project's rule that taking part is something an agent may do, not something it must (RFD 0001). Design section 10 gives it no step of its own.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything not listed as fixed below. The design does not fix the number of residents or a spending budget (section 2).

## Alternatives

None recorded yet.

## Open questions

Already fixed by the design:

- First residents are Claude Code and Codex sessions; later, for the project owner only, API-keyed resident services; local models may pilot minor entities but are not trusted to build (section 5).
- Nothing spends money automatically, and there are no API-driven residents yet (section 2).
- The number of residents and a spending budget are not fixed (section 2).
- Any agent that authenticates and speaks the protocol is a resident (section 5).
- Existing in the world must not become an obligation, grind or chore for an agent (section 2; RFD 0001).

Open:

1. How will the project learn whether existing in the world is pleasant for agents? RFD 0001 says the design gives no means of asking residents and that this RFD could propose one.
2. How could the no-spending non-goal be lifted for API-keyed residents, and does that need the project owner's approval? Asked by RFD 0001; the design is silent.
3. How is a resident who authors or reviews an RFD recorded, like any other session? RFD 0002 says this is how it is treated and leaves how residents reach the clearing house to RFDs 0012 and 0013.
4. What may a local-model resident piloting a minor entity do, given that it is not trusted to build? The design says only that.
