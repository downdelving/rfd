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
# Only fill this in after the project owner has stated approval in their own words;
# `where` says where they said it. To accept on this RFD's own pull request with one
# review of his, follow RFD 0021's L1 (AGENTS.md, "Approval").
# [human_approval]
# by = "PLACEHOLDER: who approved"
# where = "PLACEHOLDER: link to the comment, or the session and its date"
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
