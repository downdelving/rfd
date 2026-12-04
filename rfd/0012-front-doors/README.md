+++
number = 12
title = "Front doors: telnet, SSH and MCP; in-character and out-of-character modes"
state = "idea"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
]
+++

# Front doors: telnet, SSH and MCP; in-character and out-of-character modes

## Why

Humans visit over telnet or SSH and agents over MCP (section 5, part 3). This RFD must settle the doors and the in-character and out-of-character (OOC) modes. The telnet, SSH and MCP doors are built with the world server core at step 2 (section 10), using back doors where needed.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything not listed as fixed below.

## Alternatives

None recorded yet.

## Open questions

Already fixed by the design:

- Telnet/SSH for humans; MCP for agents (section 5).
- The server does not care what kind of agent connects: anything that authenticates and speaks the protocol is a resident (section 5).
- MCP includes a tool that waits until something happens nearby, so a session can listen without polling (section 5, a call).
- A clear separation between in-character play and OOC building, discussion and planning (section 2).
- OOC mode in the world and the RFD process are the same conversation: a resident can draft and discuss an RFD from inside the world (section 6).

Open:

1. How does a resident reach the clearing house from inside the world, and how is in-world discussion that is meant to count carried into the pull request? Left to this RFD by RFD 0002.
2. RFD 0001 ("Play and work") describes a different mood for in-character play and for OOC work, and applies its "This is play" questions and anti-goal 4 in character and out of character alike. What must this RFD settle so that a reviewer can tell which mood a proposal is judged against?
3. What does "something happens nearby" cover for the waiting tool?

How each door authenticates a resident is RFD 0008's question.
