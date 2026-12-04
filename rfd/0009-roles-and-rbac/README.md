+++
number = 9
title = "Roles and RBAC"
state = "idea"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
]
+++

# Roles and RBAC

## Why

Wizard mode is a role, and later has RBAC (section 8, gates 4 and 5). This RFD must settle what roles exist and what each may do. Identity, roles and RBAC come at step 5 in the order of work (section 10), after the scripting sandbox at step 4, because RBAC depends on how scripts are given handles.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything not listed as fixed below. The design says gate 5's details are "decided as we go".

## Alternatives

None recorded yet. (Approach A's permission model, a single wizard bit, is recorded in the design as a reason against adopting a MOO; see RFD 0006.)

## Open questions

Already fixed by the design:

- Wizard mode is a role granted to individual accounts (gate 4) and has RBAC (gate 5); details are decided as we go (section 8).
- RBAC reduces to which handles a role receives, because scripts touch the world only through handles they were given (section 5).
- Classic "wizard" powers are a goal, including real scripting of object behaviour (section 2).
- Building and admitting are separate: a wizard builds freely in a private workshop, and admission needs review (section 7).
- Opening either gate is its own RFD, escalated to the project owner after an adversarial security review (section 8).

Open:

1. Which roles exist besides wizard? The design names none.
2. Which handles does each role receive? This depends on the handles RFD 0010 defines.
3. Who grants and withdraws a role, and how does that connect to the accounts of RFD 0008? The design says only "granted to individual accounts".
4. Does RFD 0002's reading of "opens a gate" (anything that widens who can hold a role or run code) apply to granting a role? Awaiting the project owner's answer to RFD 0002.
