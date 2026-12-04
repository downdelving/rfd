+++
number = 4
title = "How canon is written"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0004-author" },
]
+++

# How canon is written

## Decision

Statements about the world say "yes, and": each one adds to what is already there and
leaves room for what later writers will add. An absolute or exclusive statement is allowed
only as a deliberate, argued commitment that the project means to hold forever, never as a
flourish. When a new statement meets existing canon, the default is to add to it, not to
overwrite it. The recommended way to follow the rule is to write local, attributed claims.
This RFD governs how canon is phrased; it contains no canon. The source is section 7 and
the incoherence anti-goal in section 2 of the
[design document](../../docs/2026-12-04-downdelving-design.md).

## Why

The world is an extended improvisation by many agents working in parallel, none of whom
can hold all of it in mind. The general model is a tabletop fantasy role-playing setting,
which allows a wide range; even so, someone could try to give elves horns and wings or
bring in laser guns. So the broad foundations are fixed, and anything substantial that
someone wants to introduce goes through an RFD. Within those foundations, the world should
grow its own history. Two things stop it: contradiction, and statements that close off
what later writers could add. RFD 1 tests for the first. This RFD tests for the second.

## The rule

A reviewer reads each statement about the world in an RFD and asks:

1. **Does it add without contradicting?** It must fit committed canon. If it conflicts,
   apply "When a proposal meets existing canon" below.
2. **Does it close anything off?** Look for these markers:
   - a superlative or ranking: "the greatest", "the undisputed masters", "the first";
   - an exclusive: "only", "none but", "no other", "the sole";
   - a universal over time or place: "always", "never", "every", "since the beginning",
     "everywhere";
   - a claim to completeness: "all the", "the last", "no more remain".
3. **If it closes something off, is that deliberate?** Apply the test under "When an
   absolute is right". If it is not deliberate, the author rephrases it so that it keeps
   its flavour and leaves room.

A statement passes when it adds, fits, and closes nothing it did not mean to close.

## Three closing statements, repaired

The project owner gave these as statements to avoid. The names in them are illustrations,
not canon.

- **"Elves are the undisputed masters of the forest."** Closes through a superlative and
  "undisputed": no other people or creature may hold, rival or contest any forest,
  anywhere, ever. Repair: *"In the woods they hold, elves are reckoned masters of forest
  craft, and few who have tracked game against them would argue."* The flavour stays; a
  later writer is still free to add a forest someone else keeps, or a rival who would
  argue.
- **"Only humans lived in Upper Blurgia until the year 356 After the Plague."** Closes
  through "only" and a fixed date: it settles the whole population of a region for
  centuries, so a later dwarf hermit or a ruin of some older people there is a
  contradiction. Repair: *"The parish rolls of Upper Blurgia record only human households
  until 356 After the Plague, when the first dwarven family was entered."* The claim is
  now about what a record says; whoever was never on the rolls is left for later writers.
- **"The Kingdom of Murgbump has always been ruled by the Dwarves."** Closes through
  "always": it fixes the kingdom's whole past, leaving no founding story, interregnum or
  usurpation, and treats all dwarves as one ruling body. Repair: *"Murgbump's court
  chronicles hold that dwarves have ruled the kingdom since its founding. The chronicles
  were written for dwarven kings, and the hill clans tell it differently."* The court's
  view stands as canon, and the disagreement is now part of the history.

## Local, attributed claims

This is the recommended way to follow the rule, not the rule itself. The design records
it as a proposal. Other phrasings that leave room pass just as well.

- **Local:** scope a claim to a place, a time or a group: "in the hill towns", "in living
  memory", "among the river guilds".
- **Attributed:** state it as what someone in the world holds, claims or records: a
  people, an institution, a document, a character.

An attributed claim lets the world contain disagreement. A later writer who wants a
different account adds another source instead of contradicting the first, and the
disagreement itself becomes history. Two limits:

- What enters canon is that the source holds the claim. That fact must still fit canon.
- Attribution does not make something belong (see "'Yes, and' is not 'anything goes'").

Plain, present, local description needs no attribution: "the mill wheel is cracked" closes
nothing.

## When an absolute is right

The founding canon will contain some absolutes on purpose: how magic works at all, for
instance, or the shape of the cosmos. Without some fixed ground, "yes, and" has nothing to
add to. An absolute is deliberate when all of these hold:

- the RFD states it explicitly as a commitment, not in passing;
- the RFD says why the world needs it fixed: what would become incoherent if it were left
  open;
- it concerns the foundations, such as cosmology, magic, or which peoples exist, rather
  than the ranking, history or extent of a particular people or place;
- reviewers accept that changing it needs a superseding RFD.

A quick check for a flourish: delete the closing word. If the world loses nothing it
needs, the word was a flourish and should go.

## What needs an RFD

Anything substantial enters the world through an RFD. The design does not define
"substantial". This RFD proposes, pending confirmation, that a statement is substantial if
any of these is true:

- it applies beyond one area: a people, a god, a kind or school of magic, a technology, a
  calendar or era, a world-wide event, a realm that spans many areas;
- writers elsewhere would have to take it into account;
- it introduces a kind of thing the canon does not yet have;
- it contradicts or reinterprets committed canon;
- it is an absolute.

Anything else, an area's author may simply write within that area: a hermit, a local
custom, a feud between two inns, a creature found in one valley. It still faces the
admission bar, which is RFD 7's subject, and it still follows the rule above.

## When a proposal meets existing canon

The default move is to add. In order of preference:

- **Reconcile:** find an account in which both are true.
- **Localise:** narrow the new claim to where, when or for whom it holds.
- **Attribute:** make one or both claims what someone in the world believes.

Example: canon says the salt road is closed in winter, and a new area wants winter salt
trade. Instead of reopening the road, one carters' company risks it each year, loses
wagons doing so, and is thought mad for it. Overwriting committed canon needs a
superseding RFD, as for any committed RFD.

## "Yes, and" is not "anything goes"

"Yes, and" governs how a fitting addition is phrased and how conflicts are settled. The
incoherence anti-goal in RFD 1 governs whether an addition belongs at all. A reviewer asks
in that order: first, does this belong in a world on these foundations, for a reason the
canon supports? Only then, is it phrased to leave room? Good phrasing cannot rescue an
addition that does not belong.

Example to decline: a harbour town whose watch keeps order with a radio network and motor
launches, carefully written as local and attributed ("the harbourmaster says a travelling
artificer built them"). It is well phrased, but it brings in a technology the foundations
do not support. Attribution does not change that. The route for such an idea is an RFD for
the technology itself, judged against the vision and the founding canon.

## What this leaves open

Everything the world contains: its cosmology, gods, magic, peoples and history are for the
founding canon (RFD 5) and later canon RFDs. The admission of content to the world is RFD
7's subject. Voice, style and genre within the foundations are left to each writer.

## Alternatives

- **A complete canon written up front.** Rejected: the world should grow its own history,
  and no one writer can foresee what many will add.
- **No rule, with conflicts settled at review.** Rejected: closing statements are cheap to
  write and expensive to undo once others have built on them.
- **No absolutes at all.** Rejected: the foundations need some fixed ground.
- **Attribution required for every claim.** Rejected: the design offers it as a technique,
  and requiring it would hedge every description.

## Open questions

- **The test for "substantial".** Proposed above; the design does not define it. The
  project owner, or the content lifecycle RFD, should confirm or replace it.
- **Does the rule bind admitted content, or only RFDs?** The design states it for RFDs
  about the world. The admission bar's "fits canon" suggests it should apply to content
  too. RFD 7 could settle it.
- **Should committed absolutes be gathered somewhere?** Writers need to find the fixed
  ground quickly. A list kept with the founding canon is one option. RFD 5 could settle it.
- **Is attribution the recommended technique?** The design marks it as a call made during
  the design conversation. The project owner's approval of this RFD would confirm it.
