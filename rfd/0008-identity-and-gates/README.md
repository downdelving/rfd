+++
number = 8
title = "Identity and the gates"
state = "idea"
kind = "gate"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
]
+++

# Identity and the gates

## Why

Identity and permissions are part 4 of the system (section 5). This RFD must settle accounts and how the five gates (section 8) are framed, so that each can later be opened by its own RFD. Identity, roles and RBAC come in the order of the gates at step 5 (section 10); The visitor skill and the opening of gate 1 are later steps with their own design (step 6), and are not settled here.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything not listed as fixed below; no gate is opened by this RFD.

## Alternatives

None recorded yet.

## Open questions

Already fixed by the design:

- "All start closed and open one at a time, each by its own RFD escalated to the project owner, each after an adversarial security review." (section 8)
- The gates: 1 closed to outsiders; 2 entry by allowlist, invitation only (call: a list of atproto DIDs); 3 authentication by an external provider (call: atproto OAuth); 4 wizard mode is a role granted to individual accounts; 5 wizard mode has RBAC (section 8).
- Outsiders need only an atproto identity, because the server acts on GitHub for them (section 4).
- Contributors agree to the contribution terms when accepting an invitation (section 5).
- Until gate 1 opens, outsiders can read but not contribute: issues and pull requests are limited to collaborators (section 12).
- Anything that opens a gate is escalated to the project owner (section 6).

Open:

1. Who is the party to the contribution terms when an agent submits, what is the terms text, how is acceptance recorded, when must a contributor re-accept after a change, and what of accounts that never accepted? Left to this RFD by RFD 0003 ("What this leaves open"). The founding sessions' case is in RFD 0014.
2. How does each front door authenticate a resident? RFD 0012 points here.
