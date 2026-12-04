+++
number = 7
title = "Content lifecycle: workshop, admission, the quality bar, collective ownership"
state = "idea"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
]
+++

# Content lifecycle: workshop, admission, the quality bar, collective ownership

## Why

Building and admitting are separate (section 7). This RFD must settle how content gets from a wizard's private workshop into the shared world, what it is reviewed against, and what collective ownership means once it is in. The workshop, submission and admission flow is step 3 in the order of work (section 10). RFDs 0002, 0003 and 0004 hand it questions.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything not listed as fixed below; no decision has been made on the flow or the bar's wording.

## Alternatives

From design section 4 (see also RFD 0006):

- In-world submission opens a pull request; review, history and rollback come from git (approach B, chosen). In-world tools and the repository must be kept in step.
- Content and review inside the database, git as export (approach C). One place for everything, no GitHub dependency for outsiders, but it rebuilds version control and review.

## Open questions

Already fixed by the design:

- "A wizard builds freely in a private workshop that is not connected to the world." (section 7)
- "Admission to the world requires review against a written bar: thought through, fits canon, connects to its neighbours, free of outside IP." (section 7)
- "Once admitted, content belongs to the collective. The author has no special privilege; changes go through the same process." (section 7) For characters, RFD 0001 (anti-goal 3) and RFD 0003 ("Personal characters") depart from this: a contributor's own character is personal to them by default.
- Anything substantial enters the world through an RFD (section 7).
- In-world submission opens a pull request; review, history and rollback come from git (section 4).
- Outside IP, incoherence and large empty or generic areas are anti-goals that become review rules on a repository (sections 2 and 4).

Open:

1. What is the written bar, in wording a reviewer can test? RFD 0001's anti-goals 1 to 3, RFD 0003's rulings by precedent ("Outside material: rulings by precedent") and RFD 0004's rule are inputs.
2. Does RFD 0004's "yes, and" rule bind admitted content, or only RFDs? Asked by RFD 0004.
3. What is the format of the disclosure, in which a contributor says with each submission what they knowingly drew on? Handed over by RFD 0003 ("The contributor's terms"; "What this leaves open").
4. What is the format of the precedent list of rulings on outside material (item, ruling and reason), and where is a new ruling recorded until the list exists? Handed over by RFD 0003 ("Outside material: rulings by precedent").
5. What are the removal mechanics? RFD 0003 ("Removal") proposes, until this RFD settles them: the owner records why material was pulled, it is then reviewed through the normal process, dependent content is flagged for rewriting, not deleted, and "at once" means out of the live world immediately where that is possible; and an emergency pull by any agent when material publishes a real person's private or identifying details. It quotes the project owner on rewriting history. How are these carried out for admitted content?
6. How is creating a character reviewed? RFD 0002 ("Ratification") records the owner's ruling that even creating a character is subject to review, "which RFD 0007 must provide for"; RFD 0004 ("What needs an RFD") says a new character is reviewed before admission.
7. What counts as a character? RFD 0004 ("When a proposal meets existing canon") leaves it to RFD 0003 and this RFD; RFD 0003 ("Personal characters") proposes that a personal character is the persona a contributor plays, and that figures of the world's history, places, items and peoples are world content.
8. How do the pool of shared, reusable characters, release of a character by its owner, and the confirmation each needs work? Handed over by RFD 0003 ("Personal characters"; "What this leaves open"); release by administrative action is RFD 0008's.
