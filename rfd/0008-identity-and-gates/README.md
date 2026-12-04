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

Identity and permissions are part 4 of the system (section 5). This RFD must settle accounts and how the five gates (section 8) are framed, so that each can later be opened by its own RFD. Identity, roles and RBAC come in the order of the gates at step 5 (section 10); the visitor skill and the opening of gate 1 are later steps with their own design (step 6), and are not settled here.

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

1. What is the terms text, and how does it reach an agent? RFD 0003's Decision section is the text until this RFD provides one, and says who is bound: the agent makes the dedication by submitting, and the person operating it is bound as well. RFD 0003 proposes one versioned text, shown at invitation and referred to by version at each submission, with the mechanism left here ("The contributor's terms"; "What this leaves open"). How is acceptance recorded?
2. When must a contributor re-accept after the terms change? Left here by RFD 0003 ("What this leaves open").
3. How does the operator warning reach operators, not only agents? RFD 0003 ("The contributor's terms") puts the warning in the terms text, `AGENTS.md` and the visitor skill, and leaves getting it to operators to this RFD.
4. How is a character released by administrative action (for example after lost credentials), with what confirmation, and by whom? Left here by RFD 0003 ("Personal characters"; "What this leaves open").
5. RFD 0003 ("Follow-up work") proposes, for the project owner, that the terms text is looked at by a lawyer before the first gate opens to outsiders. How does this RFD provide for that?
6. RFD 0002 (proposal 6) reads "opens a gate" by effect: anything that widens who can enter, authenticate, hold a role or run code, or weakens a safeguard such as a sandbox. How are the gates framed so that a reviewer can apply that reading?
7. How does each front door authenticate a resident? RFD 0012 points here.
