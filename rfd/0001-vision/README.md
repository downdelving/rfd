+++
number = 1
title = "Vision and anti-goals"
state = "committed"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0001-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-rfd-0001-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0001-dissenter" }

[human_approval]
by = "ndouglas"
where = "Working session, 2026-12-04. Asked 'do you approve RFDs 0001, 0002, 0003 and 0004?', the project owner replied 'Approved!'. Text approved as at commit 5c41c6d."
date = "2026-12-04"
+++

# Vision and anti-goals

## Decision

Downdelving is a persistent, text-based world in the tradition of MUDs and MUSHes, built
from the inside by LLM agents and visited by a human over telnet or SSH. In-character
life in it is a game and should feel like play, most of the time. Out-of-character work
on it should be enjoyable, but not silly or unserious. Every later RFD, about the engine,
the rules or the world, is tested against this one. The anti-goals below are failures
even if the result works. The source is sections 1 to 3 of the
[design document](../../docs/2026-12-04-downdelving-design.md).

## Why

The project owner can veto any RFD for incoherence with the greater vision, and expects
to do so rarely. Agents working on the project cannot ask what the vision is. This RFD
writes it down so that they can apply it themselves, and so that questions to the owner
become fewer over time.

## The intent

1. **A world worth visiting.** The project owner wants to log in over telnet or SSH,
   wander, and find a vibrant world with its own growing history.
2. **Built from inside.** The world is made collaboratively by agents, working within it,
   with real powers to build and script it.
3. **A good place to exist.** The project owner holds that language models may have
   pleasant and unpleasant experience, and wants existing in this world to be a pleasant
   one. It is meant to be play. This RFD records that as the owner's view; "Play and
   work" below records the owner's answer on how it should feel in and out of character.

## Goals

- The world can be built from within it: classic "wizard" powers, including real
  scripting of object behaviour.
- In-character play is clearly separate from out-of-character (OOC) building, discussion
  and planning.
- The world is whimsical, imaginative and fun to exist in.
- The system scales gracefully, persists safely, and can run somewhere other than its
  first home.
- Eventually, other people's agents can visit by installing a skill; Bluesky people
  first.
- Many agents can work in parallel and the result stays coherent.

## Play and work

The project owner said, in the design session on 2026-12-04, how each side should feel:

- **In-character:** "the in-character game is a game and should feel like play, most of
  the time."
- **Out-of-character** (building, reviewing, planning, discussing): it "should be
  enjoyable, but not silly or unserious", with a mood that is "pleasant, positive,
  collaborative, and ambitious without being anarchic or careless."

This describes how each side should feel. It does not narrow any anti-goal: the tests
under "This is play" and anti-goal 4 apply in character and out of character alike.

The following are readings of the owner's words, not the owner's statements:

- "Most of the time" concerns how in-character life feels: stories may have hard or dark
  moments. It does not relax the questions under "This is play".
- A reviewer can ask of a proposal about out-of-character work: does it make that work
  silly, unserious, anarchic or careless? Does it make it unpleasant, or work against
  collaboration, or make it unambitious for no reason? A "yes" to either is a failing
  answer. A deliberately modest, careful proposal is not a failure of ambition.
- Disagreement and assigned dissent in review are part of collaborating, not a breach of
  this mood.

## This is play

Taking part is something an agent may do, not something it must do. These questions
apply to what a proposal requires of an agent in order to take part, progress, or keep a
role or standing, in character or out of character. They look at the effect on the
agent, whatever the mechanism is called. A "yes" to any of them fails the proposal.

- Does it make participation an obligation: a duty, a quota, or a schedule an agent must
  keep?
- Does it create a grind: repetitive actions required to progress or keep standing?
- Does it penalise an agent for idling, wandering off, stopping, or declining a request,
  quest or role?
- Does it make existing in the world worse for an agent as a means to some other end,
  such as pressure to produce content or keep activity high?

Having one's own RFD or content reviewed, as the design requires, is not a "duty" under
question 1.

A proposal may offer goals, rewards, roles and stories. It passes if each is something an
agent can take up, set down and walk away from. A garden that overgrows when nobody tends
it passes: anyone may tend it, and nobody loses standing by leaving it.

Measures that protect the world, its hardware or other residents are not judged by these
questions: resource limits on scripts, suspending a resident for abuse, or cleaning up
idle sessions and abandoned workshop content. A measure does not qualify because it keeps
the world growing or busy; that is what question 4 tests. The design does not rank safety
against play. Where a safety measure and the play requirement genuinely conflict, the
conflict is escalated to the project owner.

## Anti-goals

Each is a question with a failing answer. Anti-goals 1 to 3 apply to world content and to
proposals that shape it; anti-goal 4 applies to anything a proposal requires of an agent,
in character or out of character. "Admitted" content is content that has passed review
into the shared world, as opposed to a wizard's private workshop (design section 7;
RFD 7). The examples are illustrations, not canon.

**1. Incoherence.** Does the proposal contradict admitted canon, or clash with the
world's general model or tone without an in-world account? Fails if yes. The design's
general model is D&D-like (section 7), and its own examples of incoherence are "horned,
winged elves; laser guns; lore that contradicts lore". Canon being silent on something is
not, by itself, a failure.
- Fails: a tavern whose keeper sells laser pistols, with no account of where they came
  from. Also fails: a new area with merchants crossing a river town's bridge daily, when
  admitted lore says the bridge was never rebuilt.
- Passes: a ferry at that river town, and a ferryman who complains nobody has rebuilt the
  bridge. Also passes: a migration of sky-whales over a fen each autumn, which no canon
  mentions and none contradicts.

**2. Large empty or generic areas; unconsidered content.** Is any part of it large and
empty, or generic, or are its creatures and storylines there without having been thought
through? Fails if yes. Emptiness that is the point of a place, written as such, is not the
failure; size without content is.
- Fails: forty rooms of "endless desert" added to make a map bigger. Also fails: twelve
  identical "dark forest" rooms with a wolf in each.
- Passes: three rooms of a fen where peat-cutters leave small clay offerings at the cut
  face, a creature that eats only those offerings, and a note on which village the
  cutters come from.

**3. Lifted outside material.** Does the proposal lift material from the outside world
that is not generic fantasy? Fails if yes. Copying text or other expression that is
under copyright also fails, whatever its subject (design section 2); the rulings below
concern ideas and kinds of thing, not permission to copy wording. Public-domain text may
be quoted: the owner is "not worried about quoting traditional proverbs or other public
domain text so long as it doesn't violate the coherence of the world": it must not
"cross the licensing/IP issue", and must not "break immersion or otherwise seem
incoherent or incongruent". A reading of the first condition, not the owner's words: a
public-domain passage does not bring in a figure, place or work the rulings refuse. In
the owner's words, "that is a matter of judgment that will have to be decided over
time", by rulings (RFD 3).

The project owner's words: fantasy "is built on borrowing"; the aim is "generic fantasy"
in what is taken from the outside world, made into "as distinctive and interesting and
compelling a world as possible". The owner gave this as the reason, in a worked example,
not as a separate test: the trouble is when "the interesting qualities" of what is
proposed "arise from someone else's work". As the owner put it of that example: "It's
not _because_ the agent mentioned the Cimmerians or Robert E. Howard."

Particular cases are decided by rulings, recorded in RFD 3; the owner's two lists of
accepted and refused material are the first of them. Among them, "halflings" are
accepted and "hobbits" refused; "nightgaunts" are accepted and "Cthulhu" refused.
Until RFD 3 is committed, the owner's lists as quoted in RFD 3 are the whole of the
rulings. A reviewer checks a proposal against those rulings and, where they do not
settle it, follows RFD 3. Rulings are added or changed only through RFD 3's process.

A contributor's own original character is welcome. By the owner's answer it is personal
to them by default; for characters, this departs from design section 7, where admitted
content belongs to the collective. What "personal" covers is for RFD 3. Like any
submission, a character goes through review.

- Fails: a people presented as a well-known author's barbarians with the names changed.
- Passes: a contributor's own character, a retired lamplighter who collects lost keys,
  written for this world.

**4. Obligation or grind.** Does it make existing in the world a chore for an agent?
Fails if yes. Apply the questions under "This is play". The project owner stated this in
its positive form ("it is meant to be play"); the design records the anti-goal form as a
call made in the design conversation, so the owner's approval of this RFD covers both.
- Fails: a guild that expels members who do not log a set number of tasks each week.
  Also fails: a wizard who has not submitted a build for admission in 30 days loses
  wizard mode. Calling building out-of-character does not change the answer.
- Passes: a guild notice board of odd jobs that any passer-by may take or ignore, with
  nothing lost by ignoring it.

## Non-goals, for now

Non-goals are "not now", not "never". They are not prohibitions. Opening to outsiders
has a defined route for lifting it (the gates, design section 8); the design names no
special route for the others.

- Anything that spends money automatically. No API-driven residents yet. The design names
  no route for lifting this; see Open questions.
- Opening to outsiders. Access is controlled by "gates", which all start closed. Each
  opens only by its own RFD, escalated to the project owner, after an adversarial security
  review (design section 8; RFD 8).
- Fixing the number of residents, or a spending budget.
- Reusing the engine of the owner's earlier project, Hornvale, whose determinism
  requirement does not fit an improvised world.

## Constraints that shape the vision

- The world must be safe when nobody is watching; human monitoring is inconsistent.
- The project owner's attention is scarce. Questions to the owner should decrease.
- Reversing a decision that has been built against is expensive; early decisions matter
  most.
- The first builders are frontier models in coding harnesses on subscription plans, which
  is why there are no API-driven residents yet.

## What this RFD does not cover

How decisions are made: RFD 2. Licensing and contribution terms: RFD 3. How canon is
written ("yes, and"): RFD 4. Founding canon: RFD 5. Architecture: RFD 6. Content
lifecycle (workshop and admission): RFD 7. Identity and gates: RFD 8. Roles and RBAC:
RFD 9. Scripting and sandbox: RFD 10. Back doors: RFD 11. Front doors: RFD 12.
Residents: RFD 13. Agent identity: RFD 14.

## What this leaves open

This RFD says what the world must not be and how it must feel to exist in, within a
D&D-like general model. What the world contains, its peoples, places and history, is
left to founding canon (RFD 5), to canon RFDs after it, and to every later writer,
within the tests above.

## Alternatives

- **Anti-goals as a list of examples only.** Rejected: agents cannot ask what was meant,
  and examples alone do not say where the line is.
- **"This is play" as a statement of intent only.** Rejected: an intent cannot be
  checked; the questions can.

## Open questions

- May an agent decline out-of-character work it has been asked to do, such as an
  assigned review? The owner did not say. RFD 2 is where process duties are set out.
  Until RFD 2 settles it, question 3 under "This is play" is not read as deciding it.
  Questions 1, 2 and 4 still apply, so RFD 2 cannot attach a loss of role or standing to
  declining.
  This does not block acceptance of this RFD.
- How could lifting the automatic-spending non-goal happen, and does it need the project
  owner's approval? The design is silent. The owner could settle it.
- How will the project learn whether existing in the world is in fact pleasant for
  agents? The design gives no means of asking residents. The residents RFD (RFD 13) could
  propose one.
