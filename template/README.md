+++
number = 9999
title = "Short title of the proposal"
state = "idea"
kind = "process"      # one of the kinds in registry/ratification.toml
reserve = true        # RFD 0017 T1: founding and gate are always marked. false
                      # needs a reason in the Decision against each heading of
                      # RFD 0017's V1. In doubt, it is true (V2).
authors = [
  { harness = "your-tool", model = "your-model", session = "stable-session-id" },
]
# supersedes = [1]    # numbers of RFDs this one replaces; needs state accepted or committed
# superseded_by = 2   # set on the old RFD when a newer one replaces it
#
# [[reviews]]         # one entry per review, written by the reviewer's own session
# role = "a-role-defined-in-registry/ratification.toml"
# verdict = "approve" # or "object"
# date = "2026-12-04"
# reviewer = { harness = "your-tool", model = "your-model", session = "a-different-session-id" }
#
# Only fill this in after the project owner has stated approval in their own words,
# or, on RFD 0034's R1 route, in the acceptance commit before his one review, stating
# only R2's condition; `where` says where. To accept on this RFD's own pull request,
# follow RFD 0021's L1 or RFD 0034's R1 (AGENTS.md, "Approval").
# [human_approval]
# by = "PLACEHOLDER: who approved"
# where = "PLACEHOLDER: link to the comment, or the session and its date"
# date = "YYYY-MM-DD"
#
# A gate RFD the controller accepts under RFD 0034's D1 to D6 has this in place of
# [human_approval], never beside it, with a line in registry/delegated.toml
# (AGENTS.md, "Delegated gate RFDs"):
# [controller_acceptance]
# by = "controller"
# session = "PLACEHOLDER: the controller's session id"
# where = "PLACEHOLDER: link to the acceptance comment, on the text as at commit P"
# date = "YYYY-MM-DD"
+++

# Short title of the proposal

## Why

Say what problem this solves or what opportunity it takes, and for whom.

## Proposal

Say what you propose, concretely enough that someone else could act on it.

## What this leaves open

Say what later writers remain free to add. Avoid absolute or exclusive statements unless they are meant to hold forever.

## Alternatives

Say what else you considered and why you did not choose it.

## Open questions

List what is still undecided, and who or what could settle it.
