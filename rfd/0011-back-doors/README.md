+++
number = 11
title = "Back doors"
state = "idea"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
]
+++

# Back doors

## Why

To move quickly, special MCP tools may bypass the normal rules, tracked and removed as soon as possible (section 9). The registry and its check already exist in this repository (`registry/back-doors.toml`, `tools/rfd-check/src/doors.rs`), including two process entries. This RFD must decide the server-side half: how the server exposes back doors, how the build knows which are exposed, and how uses are logged. Step 2 of the order of work uses back doors where needed (section 10).

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything on the server side that is not listed as fixed below.

## Alternatives

None recorded yet.

## Open questions

Already fixed by the design (section 9, accepted in outline):

- A separate listener, reachable only from localhost or inside the cluster.
- A registry in the clearing house: what, why, who, and the condition for removal.
- The build fails if the server exposes a back door that is not registered, or one whose removal condition is met.
- Every use is logged.
- Each entry has a free-text reason and a removal condition the build can evaluate, from a small fixed set: a named RFD reaching committed, a date, or a manual flag. Every entry carries a review-by date.
- The registry starts with no tool back doors (section 11).

Open:

1. How does the build learn which back doors the server exposes, given that the registry lives in `rfd` and the server in `server`? The design gives the requirement and no mechanism.
2. What exactly counts as "inside the cluster", and how is it enforced?
3. Where are uses logged, with what fields, and who reads the log when nobody is watching (section 3)?
4. How does a registry entry of kind `tool` name the tool it permits, so that removing the entry removes the tool?
