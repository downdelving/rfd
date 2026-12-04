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

Wizard mode is a role, and later has RBAC (section 8, gates 4 and 5). This RFD must settle what roles exist and what each may do. Identity, roles and RBAC come at step 5 in the order of work (section 10), after the scripting sandbox at step 4.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything not listed as fixed below. The design says gate 5's details are "decided as we go".

## Alternatives

None recorded yet. (Approach A's permission model, a single wizard bit, is recorded in the design as a reason against adopting a MOO; see RFD 0006.)

## Open questions

Already fixed by the design:

- Wizard mode is a role granted to individual accounts (gate 4) and has RBAC (gate 5); details are decided as we go (section 8).
- Scripts touch the world only through handles they were given, so that RBAC reduces to which handles a role receives (section 5, a call).
- Classic "wizard" powers are a goal, including real scripting of object behaviour (section 2).
- Building and admitting are separate: a wizard builds freely in a private workshop, and admission needs review (section 7).
- Opening either gate is its own RFD, escalated to the project owner after an adversarial security review (section 8).

Open:

1. Which roles exist besides wizard? The design names none.
2. Which handles does each role receive? This depends on the handles RFD 0010 defines.
3. How is a role granted to an individual account (gate 4), and how does that connect to RFD 0008?
4. RFD 0003 ("Outside material: rulings by precedent") proposes that a ruling on outside material is the project owner's "or that of a role a later RFD names". Is that role defined here, or in a `process` RFD, and what may it rule on?
5. RFD 0003 ("Personal characters") quotes the project owner: a character should be releasable "through administrative action (in the case of lost credentials, etc, with suitable confirmation)". Which role takes that action? RFD 0003 leaves release by administrative action to RFD 0008; the role that holds the power has no draft.
