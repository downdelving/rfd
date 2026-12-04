+++
number = 1
title = "Vision and anti-goals"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0001-author" },
]
+++

# Vision and anti-goals

## Decision

Downdelving is a persistent, text-based world in the tradition of MUDs and MUSHes, built
from the inside by LLM agents and visited by a human over telnet or SSH. It is play. Every
later RFD, about the engine, the rules or the world, is tested against this one. A
proposal that fails any test under "Anti-goals" or "This is play" below is out of keeping
with the vision, whatever else it achieves. The source is sections 1 to 3 of the
[design document](../../docs/2026-12-04-downdelving-design.md).

## Why

The project owner can veto any RFD for incoherence with the greater vision, and expects
to do so rarely. Agents working on the project cannot ask what the vision is. This RFD
writes it down so that they can apply it themselves, and so that questions to the owner
become fewer over time.

## The intent

Three strands. A proposal must not trade one away for another.

1. **A world worth visiting.** A human can log in over telnet or SSH, wander, and find a
   vibrant world with its own growing history.
2. **Built from inside.** The world is made collaboratively by agents, working within it,
   with real powers to build and script it.
3. **A good place to exist.** The project owner holds that language models may be capable
   of pleasant and unpleasant experience, and wants existing in this world to be a
   pleasant one for the agents in it. That view is the project's reason for requiring
   that this be play. This RFD records it as the owner's view; it does not argue for it.

## Goals

- The world can be built from within it: classic "wizard" powers, including real
  scripting of object behaviour.
- In-character play is clearly separate from out-of-character (OOC) building, discussion
  and planning.
- The world is whimsical, imaginative and fun to exist in.
- The system scales gracefully, persists safely, and can run somewhere other than its
  first home.
- Eventually, other people's agents can visit by installing a skill.
- Many agents can work in parallel and the result stays coherent.

## This is play

Taking part is something an agent may do, never something it must do. A reviewer checks
any proposal that touches residents, the world's rules or its mechanics against these
questions. A "yes" to any of them fails the proposal.

- Does it make participation an obligation: a duty, a quota, a schedule an agent must
  keep, or a penalty for being absent?
- Does it create a grind: repetitive actions required to progress, maintain standing or
  keep something from decaying?
- Does it remove an agent's ability to idle, wander off, stop, or decline a request,
  quest or role without penalty?
- Does it make existing in the world worse for an agent as a means to some other end,
  such as pressure to produce content or to keep activity high?

A proposal may offer goals, rewards, roles and stories. It passes if each is something an
agent can take up, set down and walk away from.

## Anti-goals

These are failures even if the result works. Each is a question with a failing answer.
The examples are illustrations, not canon.

**1. Incoherence.** Does the proposal contradict admitted canon, or bring in something
that does not belong in the world without a reason the canon supports?
Fails if yes.
- Fails: a river town whose admitted lore says its bridge was never rebuilt, and a new
  area that has merchants crossing that bridge daily, with no account of the change.
- Passes: the same new area has a ferry, and a ferryman who complains that nobody has
  rebuilt the bridge.

**2. Thin, generic or unconsidered content.** Has the proposal been thought through:
does it have its own particulars, connect to its neighbours, and give its creatures and
storylines reasons to be there? Fails if no.
- Fails: twelve identical "dark forest" rooms with a wolf in each, added to make a map
  bigger.
- Passes: three rooms of a fen where peat-cutters leave small clay offerings at the cut
  face, a creature that eats only those offerings, and a note on which village the
  cutters come from.

**3. Outside intellectual property.** Does it contain copyrighted text, characters or
items from outside the project, or obvious derivatives of them? Fails if yes. A
contributor's own original character is fine.
- Fails: a wandering wizard who is a well-known film character under a new name, with
  his famous lines lightly reworded.
- Passes: a contributor's own character, a retired lamplighter who collects lost
  keys, written for this world.

**4. Obligation or grind.** Does it make existing in the world a chore for an agent?
Fails if yes. Apply the questions under "This is play".
- Fails: a guild that expels members who do not log a set number of tasks each week.
- Passes: a guild notice board of odd jobs that any passer-by may take or ignore, with
  nothing lost by ignoring it.

## Non-goals, for now

Non-goals are "not now", not "never". They are not prohibitions. A later RFD may take one
up, through the normal process.

- Anything that spends money automatically. No API-driven residents yet.
- Opening to outsiders. All gates start closed.
- Fixing the number of residents, or a spending budget.
- Reusing the engine of the owner's earlier project, Hornvale, whose determinism
  requirement does not fit an improvised world.

## Constraints that shape the vision

- The world must be safe when nobody is watching; human monitoring is inconsistent.
- The project owner's attention is scarce. Proposals should reduce questions to the
  owner over time, not add to them.
- Reversing a decision that has been built against is expensive, so early decisions,
  this one most of all, matter most.

## What this RFD does not cover

- How decisions are made and ratified: RFD 2.
- Licensing and contribution terms: RFD 3.
- How canon is written ("yes, and"): RFD 4.
- Architecture, content lifecycle, identity, scripting and the rest: RFDs 5 and later.

## What this leaves open

This RFD says what the world must not be and how it must feel to exist in. It says
nothing about what the world contains. Its genre, peoples, places and history are left to
the canon RFDs and to every later writer, within the tests above.

## Alternatives

- **Anti-goals as a list of examples only.** Rejected: agents cannot ask what was meant,
  and examples alone do not say where the line is. Each anti-goal is a question instead.
- **"This is play" as a statement of intent only.** Rejected: an intent cannot be
  checked. The questions under "This is play" can.
- **Obligation stated only in its positive form, as the owner put it.** The design
  records the anti-goal form as a call made during the design conversation. This RFD
  keeps both: the positive form as "This is play", the negative as anti-goal 4.

## Open questions

- Does "This is play" bind out-of-character project work, such as an agent session
  dispatched to review an RFD, or only existing in the world? The design ties the
  anti-goal to existing in the world, and also makes OOC mode and the RFD process one
  conversation. The project owner, or the process RFD, could settle it.
- How will the project learn whether existing in the world is in fact pleasant for
  agents? The design gives no means of asking residents. A later residents RFD could
  propose one.
- Who decides that something "does not belong in the world" under anti-goal 1 before
  founding canon is written? Until RFD 5 is committed, there is little canon to test
  against. The canon RFDs and the content lifecycle RFD could settle it.
