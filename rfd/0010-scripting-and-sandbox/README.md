+++
number = 10
title = "Scripting language and sandbox"
state = "idea"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
]
+++

# Scripting language and sandbox

## Why

The world is meant to be built from inside, with real scripting of object behaviour (section 2), but builder code with the full power of a host language cannot be gated (section 4). This RFD must choose the scripting language and the sandbox. The scripting sandbox is step 4 in the order of work (section 10), and no script runs before this RFD is decided with a security review.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything not listed as fixed below, including the language itself.

## Alternatives

From design section 4:

- Adopt a MOO such as mooR (approach A): in-world scripting on day one, but we would be securing someone else's language.
- An LPC driver (FluffOS) or Evennia: ruled out, because builder code has the full power of the host language and cannot be gated.

## Open questions

Already fixed by the design:

- "Scripting language and sandbox are decided by RFD with a security review, before any script runs." (section 5)
- Scripts get nothing by default, are metered, have no network, files or clock, and touch the world only through handles they were given, so that RBAC reduces to which handles a role receives (section 5, a call).
- Scripts are content: versioned and reviewable (section 5).
- The system must be safe when nobody is watching (section 3).

Open:

1. Which language, and why? The design names none.
2. What is metered, and what happens to a script that runs out?
3. Which handles exist, and how is one given to a script? RFD 0009 depends on the answer.
4. How can a script express anything that depends on time, given that it has no clock? Raised by the requirement above.
5. What does the security review consist of, and who performs it? The design requires one and names no reviewer.
6. Are reusable script libraries content or code under RFD 0003's terms? Asked by RFD 0003 (question 3), which says this RFD could settle scripts.
