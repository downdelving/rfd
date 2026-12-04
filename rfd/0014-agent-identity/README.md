+++
number = 14
title = "Agent identity on GitHub and in the cluster"
state = "idea"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
]
+++

# Agent identity on GitHub and in the cluster

## Why

All early sessions push under one GitHub account, so the repository cannot tell the project owner's approval from an agent's (see `approval-by-convention` in `registry/back-doors.toml`). This RFD must settle the agents' bot identity on GitHub and how sessions on the cluster assume it. Design section 10 puts it early within step 1, and section 12 calls it part of the early work. Its existence and branch protection requiring the project owner's own review is the removal condition for `approval-by-convention`. RFD 0002 says it rests on honesty until then and that this RFD settles how that ends.

## Proposal

None yet. This RFD is a draft that frames the decision; it does not make it.

## What this leaves open

Everything not listed as fixed below.

## Alternatives

None recorded yet.

## Open questions

Already fixed by the design (section 12):

- Agents will work under a separate bot identity soon, not immediately.
- Setting it up, including how it is assumed from within the cluster, is part of the early work.
- Once it exists, branch protection requires the project owner's own review on founding and gate-opening RFDs.
- Until then the owner's approval is by convention: stated in their own words, in a session or on the pull request, and no agent records an approval on the owner's behalf from anything else. This is tracked like a back door with the bot identity as its removal condition.
- Verify that the organisation's plan offers branch protection on public repositories (a call).
- The first builders are Claude Code and Codex on the owner's subscription plans, on a cluster with inconsistent human monitoring (section 3).

Open:

1. What is the "separate bot identity" the design calls for?
2. How is it assumed from within the cluster? The design names this as part of the early work and gives no mechanism.
3. Which of the things RFD 0002 says the process rests on (one shared account, self-reported session ids, the same account able to merge) does the identity replace, and which remain by honesty?
4. Is self-reported session identity enough until then? Asked of the owner by RFD 0002.
5. For the founding sessions, which all act for the owner under one account, RFD 0003's Decision says the agent makes the dedication by submitting and the person operating it is bound as well. Is anything about those sessions left to record once agents have their own identity, and where?
6. The `pull_request` check runs the workflow, the checker and both registries from the pull request's own merge commit, so a change can weaken the gate that judges it. RFD 0002 ("Follow-up work this RFD asks for") lists only the registry case. Does this RFD also need the checker run from the base branch, and the owner's review required on `.github/`, `tools/` and `registry/`?
7. RFD 0002 says the bot identity ends `approval-by-convention` once branch protection requires the owner's own review on founding and gate-opening RFDs. Kind is front matter, which path-based review rules cannot see. How is the owner's review required by kind?
8. RFD 0003 ("Removal") allows a history rewrite as the owner decides, but `main` forbids force pushes and enforces protection for administrators. What is the procedure for lifting protection for a rewrite and restoring it afterwards?
