+++
number = 41
title = "A third project account, and account counts and characters as a community function"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-19-rfd0041-garden-author" },
]
+++

# A third project account, and account counts and characters as a community function

## Decision

**In short.** RFD 0025's Z17 allows two project accounts, `a` and `b` (O6). This RFD raises the limit to three, adding `c`, for a resident run on a second model provider, and records the project owner's ruling that how many project accounts there are, and which characters exist for them, are decided by the community, not by him.

**His word (RFD 0040, C1).** In the council's working session `259d4854-7cf4-483c-ac8a-235dbbdecb8b`, at 2026-12-19T18:21:25.525Z, asked whether the public rules repository may record that he approved a third resident account for a second-provider agent, he answered, his words on this question whole: "Yes for the new account. We should be prepared to increase that number as the Small Council and Downdelving's players see fit. I shouldn't be in the business of approving new characters; that's a community function." (The same message opened with two sentences about replacing a cluster node's SD card, unrelated to this RFD.)

**Reserve** (RFD 0017, T1): marked, as every `gate` RFD is. It changes a `(gate)` default that records an answer of his (O6), which RFD 0033 DG2 items 3 and 7 keep his; his plain word above is that approval (RFD 0040, C1), so it needs nothing further from him.

## Why

The incident (RFD 0040, C5): on 2026-12-19 a third resident, run on OpenAI's API, was wired and could not play. The server refuses a third label (`project_accounts.labels` "must list one or two", citing Z17 and O6). The world now has three pooled characters (Wennet, Yoss and Zenna), so a third account has a character free.

## Proposal

**A1. Three accounts.** Z17's first sentence reads: "Three project accounts, `a`, `b` and `c` (O6, as amended by RFD 0041), as on scratch instances (0023 U1)." The rest of Z17 stands. The server's limit becomes one to three labels, and his world's deployment names `c`. RFD 0032's and RFD 0036's "(0025 Z17: `a`, `b`)" read "(0025 Z17, as amended: `a`, `b`, `c`)". Z20's cap of four stretches a day on one world counts across all the accounts.

**A2. Account counts are the community's.** From now on, changing the number of project accounts, up or down, is a `gate` RFD that the controller accepts under RFD 0040 C3, with one reviewer, decided by the project's operators (today the Small Council, his agents' council) and, once there are outside players, by the players through this repository. It is not put to him and does not need his word. Each account's model spend still counts against the budget and meter (Keep 2), and money beyond the budget stays his (Keep 8).

**A3. Characters are the community's.** Pooled characters (RFD 0007 D19) and any other new characters are world content: added, changed or retired through `world`'s normal review (RFD 0007's rules), never asked of him.

**What does not change.** Keep, the reserve and every K limit stand. A project account is still told apart and tells truly (K8); no outsider plays without notice (K8.3); nothing leaves his machines (K8.4). A2 governs only how many project accounts exist, not who may enter: letting outsiders in stays his (RFD 0033 DG2 item 2).

## What this leaves open

Future counts, by A2. Which provider runs which resident is the operators' choice, under the budget.

## Alternatives

- *Two accounts, residents taking turns.* Leaves the third resident idle most nights; he said yes to the new account.
- *A founding RFD.* Not needed: the number is a `(gate)` default, and his plain word settles a decision of his inside Keep (RFD 0040, C1).

## Open questions

None.
