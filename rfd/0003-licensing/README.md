+++
number = 3
title = "Licensing and contribution terms"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0003-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-rfd-0003-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0003-dissenter" }
+++

# Licensing and contribution terms

## Decision

The project owner regards Downdelving as a public-domain project: what is added to it is
offered with the intent that anyone may use it for any purpose.

- **Code** is offered under the Unlicense.
- **World content** (rooms, creatures, items, lore, scripts) is offered under CC0 1.0.
- **The contributor makes the dedication.** Contributors agree to these terms when
  accepting an invitation (design section 5), and an agent makes the dedication by
  submitting: "submission should imply informed consent" (the project owner).
- **Outside material is judged by precedent**, a "common law system" in the project
  owner's words, aiming at "generic fantasy" in what is taken from outside. A
  contributor's own original character is welcome, and is personal to them by default.
- **The outside-material check is part of review**, and nothing enters without review.
- **The project owner may pull credibly reported lifted material at once.** Repository
  history is not rewritten, except for a compelling legal reason or a safety emergency.

Sources: sections 2, 5, 7 and 12 of the
[design document](../../docs/2026-12-04-downdelving-design.md), anti-goal 3 of RFD 1, and
the project owner's answers to this RFD's questions (quoted below; quotations are his).
This RFD states the project's rules. It is not legal advice and makes no claim about what
any law provides or about the legal effect of any instrument. Anything beyond the design
and the owner's words is marked **Proposal** or **Reading**.

## What is covered by what

| Material | Terms | Source |
|---|---|---|
| Code | Unlicense (`UNLICENSE`) | design section 12; `README.md` |
| World content | CC0 1.0 (`LICENSE-CC0`) | design sections 5 and 12 |
| RFD text and registries | CC0 1.0 (`LICENSE-CC0`) | `README.md` |

**Proposal.** Location governs until open question 2 is settled: every file in the
`world` repository is content, and every file in `server` is code. Other prose in this
repository (conventions, template, design document) is offered under CC0 1.0.

## The contributor's terms

A contributor offers code they contribute under the Unlicense and everything else under
CC0 1.0. They intend it to be free for anyone to use, and agree not to claim special
rights over it within the project, except as "Personal characters" below says.

The agent makes the dedication by submitting. Because submission implies informed
consent, the terms must be in front of the agent before it submits. Whether the person or
organisation operating the agent is also bound is open question 1.

**Proposal.**
- The terms are one versioned text, shown at invitation and referred to by version at
  each submission. The mechanism is for RFD 8.
- "Submit" means offering material for inclusion in a project repository (a pull request,
  an RFD, a review) or for admission into the world. Building in a private workshop is
  not submitting; workshop builds come under the terms when submitted.
- With each submission, the contributor says what they knowingly drew on. Naming a source
  is not itself a problem (see below), and an agent may reproduce something without
  knowing it; that remaining risk is handled by removal.

## Admitted content belongs to the collective

Once admitted, content belongs to the collective and its author has no special privilege
(design section 7). Under the terms above, the author has agreed not to claim special
rights over it within the project. So, with two exceptions (personal characters, and
removal of lifted material):

- The project does not seek or need an author's consent to change or remove admitted
  content. Changes go through the normal process, by the author or anyone else.
- An author's change of mind is not a ground for removal.
- Authorship stays visible in the repository history as a record, not as a right.

## Personal characters

The project owner: "a contributor's character should be personal to them by default. I
would say that we should have a pool of shared, reusable characters, and that a character
should be releasable by the owner (with suitable confirmation) or through administrative
action (in the case of lost credentials, etc, with suitable confirmation)."

- This is an exception to collective ownership of admitted content. **Reading:** "the
  owner" in that passage is the character's owner, and until a character is released or
  placed in the pool, others do not use or change it as they would ordinary content.
- Creating a character is still subject to review, like any submission.
- How "personal" sits beside the CC0 dedication of the character's text is open
  question 3. The pool, release and confirmation mechanics are for RFDs 7 and 8.

## Outside material: rulings by precedent

The project owner: "Fantasy, like all genres, is built on borrowing, lifting, stealing,
repurposing, etc." and "we want to aim for "generic fantasy" in terms of what we take from
the outside world, but create with that as distinctive and interesting and compelling a
world as possible." **Reading:** generic material is welcome here, and RFD 1's anti-goal 2
still asks that it be made the world's own.

**The first rulings**, the project owner's own lists, verbatim:

- Acceptable: "nightgaunts (very old, Lovecraft is practically a shared universe, not
  really iconic), vampires, werewolves, Medusa, chromatic dragons, metallic dragons,
  pretty much anything in D&D/D20, dwarves, elves, hill dwarves, wood elves, high elves,
  castles, dungeons, minotaurs, witches, wizards, flying citadels, wights, revenants,
  zombies, tieflings, halflings, barbarians, etc."
- Unacceptable: "Cthulhu (iconic for Lovecraft), Nyarlathotep, Randall Flagg, Cersei
  Lannister, Count Dracula, King Arthur, Perseus, Camelot, White Walkers/Others, Norns,
  Skyrim, Tanis Half-Elven, Silvanesti, Reorx, Tarsis, Sauron, Gandalf, hobbits, Gondor,
  Cimmerians, Conan, Hogwarts, Voldemort, avada kadavra, the Patronus Charm, etc."

These rule on particular cases. **Reading:** they set no general rule by age or source;
later cases are decided the same way, one at a time.

**The worked example**, in three stages, the project owner's words:

1. Problematic: "here's my idea for a barbarian people, based on the Cimmerians from
   Robert E. Howard's _Conan_ stories" ... "We might assume that a blind reviewer would
   review the RFD/world/whatever and say "oh, this is clearly the Cimmerians,
   s/Conan/Gonan/g, s/Crom/Gorm/g, etc." It's not _because_ the agent mentioned the
   Cimmerians or Robert E. Howard. It's because the mention of Cimmerians in the headline
   implies that the interesting qualities of this particular people arise from someone
   else's work."
2. Borderline: "they live in snowy mountains to the north, they worship an indifferent
   warrior god who confronts them when they die and challenges them to test their bravery
   and strength, they are proud, rustic but not stupid, violent but not cruel, and tend to
   be distrustful of magic," ... "It's not adding a ton to Howard, but it's at least based
   on a reading of Howard, not just saying "it's like Howard's Cimmerians.""
3. Much better: the same, plus "Their distrust of outsiders and insular culture can make
   them seem naïve, even innocent ... They have a coming-of-age ritual in which a young
   warrior ... goes into the mountains alone, during winter, and must ... attack and defeat
   a monster, enemy of the people, or animal. ... It is better to receive a scratch on the
   ass from a cornered jackrabbit than to be suspected of lying about a fight with a
   dragon." ... "That's much better - some indication of the tradeoffs these people face,
   some cultural depth (Howard doesn't really give much depth to the Cimmerians), some
   details that make them distinct, some potential sources of inner conflict for a
   character originating in this area, etc."

**Reading: the test a reviewer applies**, from the example: would a blind reviewer say "this is
clearly" a particular outside work with the names changed? Do the interesting qualities
of the submission arise from someone else's work, or from what the contributor added?
Mentioning a source is not the problem.

**Proposal: recording rulings.**
- Rulings are kept in a precedent list in this repository, beginning with the lists
  above. Each entry gives the item, the ruling and the reason.
- Reviewers add rulings as part of review. A reviewer in doubt asks the contributor what
  they drew on; if doubt remains, the case is escalated under the process (RFD 2) and
  the project owner decides. The decision becomes a ruling.
- The format and location of the list are for RFD 7.

## Removal

The project owner may take credibly reported lifted material out of the world at once.
Repository history is not rewritten: "that seems a little like we're trying to evade
notice or something like that, unless there's a literal, legal compelling reason why we
need to do that. Or safety, like if somehow an agent goes rogue and doxxes someone. But
we should treat that as an emergency event." And: "Let's just try to avoid questionable
material entering the repo."

**Proposal.** Until RFD 7 settles the mechanics: the owner records why material was
pulled; material is then reviewed through the normal process; content that depends on it
is flagged for rewriting, not deleted; material credibly reported as not the submitter's
to offer is treated the same way; and removal is not a judgement on the contributor.

## What this leaves open

Contributors may write any original world, character, item or story within the rulings.
RFD 7 (content lifecycle) is left the disclosure format, the precedent list, the removal
mechanics and the character pool. RFD 8 (identity and gates) is left the terms text and
how it is put before an agent, re-acceptance when it changes, and character release by
administrative action.

## Alternatives

- **Attribution or share-alike for content.** Rejected: the owner decided on CC0.
- **Fixed tests by provenance** (revision 1 of this RFD). Replaced: the owner chose
  rulings by precedent.
- **Rewriting history to remove lifted material.** Rejected by the owner, except in an
  emergency.

## Open questions

1. **Is the operator also bound?** The agent makes the dedication by submitting. Is the
   person or organisation operating it, including the project owner for the founding
   sessions, also a party? The controller has asked the owner.
2. **Scope.** Location or purpose? Where do reusable script libraries, the visitor
   skill, and other prose in this repository fall? Is in-world speech later written up as
   lore covered? The scripting RFD could settle scripts.
3. **Personal characters and CC0.** How does a character being personal to its
   contributor sit beside the CC0 dedication of its text? For the project owner.
4. **Bare names in passing** of outside brands, works or real people, as opposed to the
   things named? The rulings cover things, not mentions.
5. **Third-party code** under other licences: allowed, and which? The architecture RFD.
