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

Building and admitting are separate (section 7). This RFD must settle how content gets from a wizard's private workshop into the shared world, what it is reviewed against, and what collective ownership means once it is in. The workshop, submission and admission flow is step 3 in the order of work (section 10). RFDs 0001, 0003 and 0004 each leave it questions.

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
- "Once admitted, content belongs to the collective. The author has no special privilege; changes go through the same process." (section 7)
- Anything substantial enters the world through an RFD (section 7).
- In-world submission opens a pull request; review, history and rollback come from git (section 4).
- Outside IP, incoherence and large empty or generic areas are anti-goals that become review rules on a repository (sections 2 and 4).

Open:

1. What is the written bar, in wording a reviewer can test? RFD 0001's anti-goals 1 to 3 and RFD 0003's outside-IP tests are inputs.
2. Does RFD 0004's "yes, and" rule bind admitted content, or only RFDs? Asked by RFD 0004.
3. What is the disclosure format for what a contributor drew on, how are test outcomes and doubts recorded, and where do worked examples live? Handed over by RFD 0003.
4. What is the removal process for admitted content credibly reported as taken from outside work, and does removal reach repository history or only the world? Handed over by RFD 0003, whose interim rule is awaiting the project owner's decision.
5. At what point does workshop content come under the contribution terms: when it is submitted, as RFD 0003 proposes? Handed over by RFD 0003.
6. What happens to abandoned workshop content? RFD 0001 names its clean-up as an example of a safety measure.
7. Who reviews content for admission, and in what reviewer roles? The design says only that reviewers' kinds will be needed later (section 6).
