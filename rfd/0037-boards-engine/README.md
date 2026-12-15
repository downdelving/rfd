+++
number = 37
title = "Board items in 0006 P12 and P14 (engine half of RFDs 0035 and 0036)"
state = "accepted"
kind = "engine"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-boards-rfd-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-15"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-rfd0035-37-generalist-s4r2" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-15"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-15-rfd0035-37-dissenter-s4r2" }

[human_approval]
by = "ndouglas"
where = "His approving review on the head of pull request #113, on the text as at commit d7b1a93 (RFD 0034, R1). Written in the acceptance commit before that review: the pull request merges only with it, because registry/approvals.toml is his under CODEOWNERS and the ruleset dismisses stale approvals. The merge commit gives the review's link and time."
date = "2026-12-15"
+++

# Board items in 0006 P12 and P14

## Decision

**In short, for the project owner:** 0006 P12 lists speech as passing, and P14 says speech is not stored. Board items are speech that is kept (RFD 0035 BF1; RFD 0036 BD5). Two `engine` defaults have to say so by name, since a `gate` or `founding` RFD may not replace them (0008, "One rule for kinds"). Nothing else changes. It is accepted with RFDs 0035 and 0036 by your one review, and has no question of its own.

**Kind.** `engine`. 0006: "An accepted RFD of kind `engine` may replace one by naming the proposal it replaces."

**Marking.** `reserve = true`. 0012 W18: "an RFD that would store or log speech is escalated". It also takes up the matter of RFDs 0012, 0013 E10 and 0035, all marked (0017 T3). So it needs his approval (T2), on RFD 0035's acceptance pull request ("Together only").

**The gates (I16).** 1 to 5: no. 6: yes, in effect. W18 treats keeping no speech as a safeguard, and P12 and P14 are where that rule comes from. The effect is RFD 0036's. This RFD only makes the defaults say it.

**0006's fixed rules still hold** (0006: a replacement shows this). A2 holds: board items are not admitted content (RFD 0035 BF4). A6 holds: nothing here is permanent or in the ledger. A1, A3, A4 and A5 are untouched.

Sources: as RFD 0035's, with 0006 P11, P12, P14, P20 and P23.

## Why

Round 1 of `rfd` #100 found, in both reviews, that reading P12's "speech" as speech in the room only was not honest, since 0012 defines speech as "text a resident types to be shown to other sessions". RFD 0032 then left "0006 P12 and P14, replaced by name in an `engine` RFD" to the boards RFD.

## Proposal

**E-B1. P12, replaced by name** *(engine)*. The table reads as before, except:

- *Durable,* examples: add "board items, their up-votes, and which board notice each account was shown (RFD 0036 BD5)".
- *Passing,* examples: "speech" reads "speech, except board items".

**E-B2. P14, replaced by name** *(engine)*. Its last sentence reads: "Speech, except board items kept in the store as RFD 0036 BD5 says, and ordinary movement are not stored. Board items are not in the chronicle or the ledger."

Both take effect only with RFDs 0035 and 0036, on one acceptance pull request. If he answers RFD 0035's O4 with (b), no votes, E-B1 drops "their up-votes," before acceptance. If RFD 0035 or 0036 is vetoed, this RFD is not accepted.

## What this leaves open

P20 (f)'s copy before a migration is unchanged. Board items are Durable, and P12's restore column for Durable state reads "as at the snapshot". So restoring the store from a pre-migration copy, or later from a P23 snapshot, shows again any item withdrawn after that copy was made. Its author can withdraw it again. RFD 0035 BF3's notice says so, and erasing withdrawn items from the copies is RFD 0035's O2. P23's backups are not built. When they are, the RFD that builds them says what happens to withdrawn items, and RFD 0036 BD4's notice still has to be true.

## Alternatives

- *Reading P12 and P14 so that kept posts are not speech.* Both round-1 reviewers of `rfd` #100 objected to this.
- *Putting this in RFD 0036.* That breaks the rule for kinds.

## Open questions

None.
