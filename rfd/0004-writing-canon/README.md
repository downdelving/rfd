+++
number = 4
title = "How canon is written"
state = "committed"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0004-author" },
]
[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-rfd-0004-generalist" }
[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0004-dissenter" }
[human_approval]
by = "ndouglas"
where = "Working session, 2026-12-04. Asked 'do you approve RFDs 0001, 0002, 0003 and 0004?', the project owner replied 'Approved!'. Text approved as at commit 392d922."
date = "2026-12-04"
+++

# How canon is written

## Decision

Statements about the world say "yes, and": each adds to what is already there and leaves
room for what later writers will add. An absolute is allowed only as a deliberate
commitment argued in an RFD. A new statement does not overwrite existing canon; changing
canon goes through the process for changing it. This RFD governs how canon is phrased; it
contains no canon. The source is section 7 and the incoherence anti-goal in section 2 of
the [design document](../../docs/2026-12-04-downdelving-design.md). Items marked
**(proposal)** go beyond what the design says and await the project owner's confirmation.

## Why

The world is an extended improvisation by many agents. Its general model is a tabletop
fantasy role-playing setting, which allows a wide range, yet someone could still give
elves horns and wings or bring in laser guns. So the broad foundations are fixed, anything
substantial goes through an RFD, and within that the world grows its own history.
Statements that close off what others could add stop that growth.

## What canon says

Canon is the world statements of committed RFDs and of admitted content. It holds two
kinds of statement, and both are canon:

- **Stated as so**, in the plain voice of an RFD or of admitted content. What it says is
  established in the world.
- **Stated as held, claimed or recorded** by someone in the world. What is established is
  that they hold it, not that it is so.

Attribution is a tool for what should stay open, such as contested, remote or historical
matters, not the only way to write: a world of nothing but rumours fails the incoherence
anti-goal. Later RFDs or admitted content may establish what was only claimed; that is an
addition.

## The rule

A reviewer asks of each statement about the world: **read in its own scope, does it close
off what someone writing elsewhere or later could reasonably add?**

- A definite fact about a particular thing (this bridge, this fen, this record, what this
  people tells) closes nothing beyond that thing.
- A statement closes off when its scope is broad enough to settle what others will write
  about: every member of a people, every forest, a region's whole past, the world.
- Words like "only", "always", "never", "every", "first" and "undisputed" are prompts for
  a second look, not failures.

If a statement closes off, it passes only as a deliberate absolute (below). Otherwise the
author rephrases it to keep its flavour and leave room. RFD 1's passing examples pass
here: "the bridge was never rebuilt" settles one bridge, and sky-whales crossing a fen
"each autumn" settles one migration over one fen.

## Three closing statements, repaired

The project owner's examples of statements to avoid; the names are not canon.

- **"Elves are the undisputed masters of the forest."** Its scope is every elf and every
  forest, for all time: no other people may hold, rival or contest any wood. Repair:
  *"Where elves hold a wood, they are reckoned masters of forest craft."* The flavour
  stays; others may still keep forests, or contest the reckoning.
- **"Only humans lived in Upper Blurgia until the year 356 After the Plague."** Its scope
  is the whole population of a region over centuries: a later hermit or ruin of another
  people there is a contradiction. Repair: *"In Upper Blurgia's own telling, its people
  were all human until 356 After the Plague."* What is established is the telling; who
  else lived there is left open.
- **"The Kingdom of Murgbump has always been ruled by the Dwarves."** Its scope is the
  kingdom's entire past: no founding story, interregnum or usurpation can be added.
  Repair: *"Murgbump is ruled by dwarves, and its court chronicles hold that it always
  has been."* That dwarves rule now is established; the past is what the chronicles hold,
  and a later writer may establish more of it.

## Local, attributed claims

**(proposal)** The recommended way to follow the rule, not the rule itself. Scope a claim
to a place, time or group ("in the hill towns", "in living memory"), or state it as what
someone in the world holds, claims or records. A writer who wants a different account adds
another source instead of contradicting the first, and the disagreement becomes history.
Attribution does not make an addition belong (see below).

## When an absolute is right

The founding canon will contain absolutes on purpose, such as how magic works at all. An
absolute may be about anything, if it is a deliberate commitment. **(proposal)** It is
deliberate when the RFD that makes it:

- states it explicitly as a commitment, not in passing;
- says why the world needs it fixed: what would become incoherent if it were left open;
- says what later writers can no longer add because of it.

A quick check for a flourish: delete the closing word. If the world loses nothing it
needs, the word was a flourish and should go. Founding canon names peoples that exist; the
design says that list is not complete, and nothing here closes it.

## What needs an RFD

Anything substantial enters the world through an RFD. **(proposal)** An addition is
substantial if what it establishes, alone or together with earlier additions, includes
any of:

- a people, deity, kind of magic, technology, calendar or era, or world-wide event not
  already in canon;
- a realm, institution or creature, introduced without an RFD, that appears in or is
  relied on by more than one area (so a creature confined to one area is not).

Splitting a large idea into small local pieces does not avoid the test: reviewers judge
what a series of additions establishes together, and any reviewer may ask for an RFD when
small additions add up to something substantial. This test decides only whether an RFD is
needed: everything that enters the world, a new character included, is still reviewed
before admission (RFD 7). Whether content admitted without an RFD is held to this RFD's
rule is an open question.

## When a proposal meets existing canon

A new proposal adds; it does not overwrite. Only the new claim may be reconciled,
localised or attributed. Recasting an established statement as someone's belief, or
narrowing its scope, changes it. Changing canon set by a committed RFD takes a superseding
RFD. Changing admitted content takes the same review process as any other change to it
(design section 7; RFD 7).

The project owner has said that a contributor's character should be "personal to them by
default"; RFD 3 carries that. **(reading)** That concerns who may use or change the
character, not whether it is reviewed. A character is reviewed like anything else, and
what its description or history asserts about the world is canon held to this RFD's
rules, including the rule against overwriting. What counts as a "character" is for RFD 3
and RFD 7 to define.

**(proposal)** Recommended order for the new claim: reconcile (an account in which both
are true), then localise (narrow it to where, when or for whom it holds), then attribute
(make it what someone in the world believes). Example: canon says the salt road is closed
in winter, and a new area wants winter salt trade. Instead of reopening the road, one
carters' company risks it each year, loses wagons doing so, and is thought mad for it.

## "Yes, and" is not "anything goes"

A reviewer asks two questions, in this order:

1. **Does it belong?** This is RFD 1's incoherence test: does it contradict canon, or
   clash with the world's general model or tone without an in-world account? Canon's
   silence on something is not, by itself, a reason to decline.
2. **Is it phrased to leave room?** This RFD's rule.

Good phrasing cannot rescue an addition that fails the first question. "Yes, and" governs
how writers treat what is already canon; it never obliges a reviewer to admit a proposal,
or later writers to build on it.

Example to decline: a harbour town whose watch keeps order with a radio network and motor
launches, written carefully as local ("in this harbour") and with nothing to say how such
things exist in this world. Its phrasing passes the rule, but it clashes with the general
model without an in-world account, so it fails RFD 1.

## What makes an addition good

The project owner gave a worked example of a proposed people to show how far a proposal
must move from an outside source (RFD 3 carries it in full). He called the final version
"much better" for having "some indication of the tradeoffs these people face, some
cultural depth ..., some details that make them distinct, some potential sources of inner
conflict for a character originating in this area, etc." **(reading)** This RFD takes
these, given about outside material, as general guidance: an open list of qualities for
writers to aim at, not a pass-or-fail test. A modest addition, such as a cracked mill
wheel, need not show them; the bar for admission is RFD 1's and RFD 7's.

## What this leaves open

What the world contains: founding canon (RFD 5) and later canon RFDs. Admission: RFD 7.

## Alternatives

- **A complete canon written up front.** Rejected: the world should grow its own history.
- **Attribution required for every claim.** Rejected: a world of rumours fails coherence.

## Open questions

For the project owner, each a proposal the design does not contain:

- the test for "substantial" (the design does not define it);
- the criteria for a deliberate absolute (the design says only "meant to hold forever");
- the recommended order for resolving conflicts;
- attribution as the recommended technique (the design marks it as a call).

For later RFDs:

- Does the rule bind admitted content, or only RFDs? The design states it for RFDs; the
  admission bar's "fits canon" suggests content too. RFD 7 could settle it.
- Should committed absolutes be gathered in one place, so writers can find the fixed
  ground? RFD 5 could settle it.
