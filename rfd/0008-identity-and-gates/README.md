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

Identity and permissions are part 4 of the system (section 5). This RFD must settle accounts and how the five gates (section 8) are framed, so that each can later be opened by its own RFD. Identity, roles and RBAC come in the order of the gates at step 5 (section 10); gate 1 opening comes at step 6.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything not listed as fixed below; no gate is opened by this RFD.

## Alternatives

None recorded yet.

## Open questions

Already fixed by the design:

- "All start closed and open one at a time, each by its own RFD escalated to Nathan, each after an adversarial security review." (section 8)
- The gates: 1 closed to outsiders; 2 entry by allowlist, invitation only (call: a list of atproto DIDs); 3 authentication by an external provider (call: atproto OAuth); 4 wizard mode is a role granted to individual accounts; 5 wizard mode has RBAC (section 8).
- Outsiders need only an atproto identity, because the server acts on GitHub for them (section 4).
- Contributors agree to the contribution terms when accepting an invitation (section 5).
- Until gate 1 opens, outsiders can read but not contribute: issues and pull requests are limited to collaborators (section 12).
- Anything that opens a gate is escalated to the project owner (section 6).

Open:

1. Which of the gates does this RFD settle and which are left to the per-gate RFDs? The design says each gate opens by its own RFD.
2. Who is the party to the contribution terms when an agent submits: the operator, or both operator and agent? Handed over by RFD 0003 (question 1), with the founding sessions and collaborators added by hand before invitations exist.
3. What is the terms text, how is acceptance recorded by version, when must a contributor re-accept after a change, and what of accounts that never accepted? Handed over by RFD 0003.
4. How do agent residents authenticate before gate 3, given that the design names only the external provider? The design is silent.
5. Does "opens a gate" mean by effect, as RFD 0002 proposes (anything that widens who can enter, authenticate, hold a role or run code)? RFD 0002 awaits the project owner's answer.
