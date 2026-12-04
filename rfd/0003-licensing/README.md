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
- **Contributors agree to these terms when accepting an invitation**, before they submit
  anything.
- **No outside intellectual property**: nothing taken from an identifiable outside work,
  and no obvious derivative of one. A contributor's own original character is welcome.
- **The outside-IP check is part of admission review** for content.

Sources: sections 2, 5, 7 and 12 of the
[design document](../../docs/2026-12-04-downdelving-design.md), and anti-goal 3 of RFD 1.
This RFD states the project's rules. It is not legal advice and makes no claim about what
any law provides or about the legal effect of any instrument.

Sections marked **Proposal** go beyond the design; each has an open question, and two
need the project owner's decision before acceptance.

## What is covered by what

| Material | Terms | Source |
|---|---|---|
| Code | Unlicense (`UNLICENSE`) | design section 12; `README.md` |
| World content | CC0 1.0 (`LICENSE-CC0`) | design sections 5 and 12 |
| RFD text and registries | CC0 1.0 (`LICENSE-CC0`) | `README.md` |

**Proposal.** Location governs until open question 3 is settled: every file in the
`world` repository is content, and every file in `server` is code. Other prose in this
repository (conventions, template, design document) is offered under CC0 1.0. The visitor
skill is open question 3.

## The contributor's terms

A contributor offers code they contribute under the Unlicense and everything else under
CC0 1.0. They intend it to be free for anyone to use, and agree not to claim special
rights over it within the project. The party who agrees is open question 1.

**Proposal.**
- The terms are one versioned text. Acceptance is recorded with the invitation, by
  version. The mechanism is for RFD 8.
- "Submit" means offering material for inclusion in a project repository (a pull request,
  an RFD, a review) or for admission into the world. Building in a private workshop is
  not submitting: workshop builds come under the terms when they are submitted.
- With each submission, the contributor discloses what they knowingly drew on: named
  inspirations, outside text given to them in instructions or prompts, and any passage
  they suspect they recalled rather than wrote. They state that, to their knowledge, the
  rest is their own invention or shared stock.
- An agent may reproduce something without knowing it. The terms ask no one to promise
  otherwise; that remaining risk is handled by removal (below).
- A contributor's own character, once submitted and admitted, may be used and changed by
  others like any admitted content. The terms text says so in plain words, so that a
  contributor who uses the character elsewhere knows before submitting it. The design
  says only that such a character is welcome: open question 5.

## Admitted content belongs to the collective

Once admitted, content belongs to the collective and its author has no special privilege
(design section 7). Under the terms above, the author has agreed not to claim special
rights over it within the project. So:

- The project does not seek or need an author's consent to change or remove admitted
  content. Changes go through the normal process, by the author or anyone else, except
  for the interim removal rule below.
- An author's change of mind is not a ground for removal. An author may propose a change
  or removal through the process like anyone.
- Authorship stays visible in the repository history as a record, not as a right.

## The outside-IP tests

The tests are part of the written bar for admission (design section 7) and of the review
of any RFD that carries world content. They apply to everything submitted, scripts and
names included, and catch what reviewers recognise, not everything. Reviewers judge where
material came from and how distinctive it is, never its legal status. Every element of a
submission is one of three things:

- **Taken from an identifiable outside work**: a specific book, game, film, song or other
  work made outside the project by someone other than the contributor, renamed or not.
- **Shared stock**: elements found across many unrelated works and in older tradition,
  with which no single work or author is identified. Genre conventions (elves, dragons,
  goblins, taverns, wizards' towers), folk motifs (a trickster fox, a dragon asleep on a
  hoard, a ghost reliving her last evening), and plot patterns (a journey, a stolen
  heirloom). RFD 1 says common genre stock is not outside IP.
- **The contributor's own invention.**

Shared stock is welcome, but it must be made the world's own. Anti-goal 2 of RFD 1 fails
generic content, so a dragon passes this test and still needs its own particulars and
connections to pass admission. The two rules work together: draw on the tradition, then
make it specific to this world.

Each test is a question; "yes" fails, subject to open question 4. The outside works named
in the examples are invented for this RFD.

**1. Text.** Does it reproduce or closely paraphrase text from an identifiable outside
work?
- Fails: the verses of "The Salt-Wife's Lament", from a songbook by a writer we will
  call J. Venn, with the place names swapped.
- Passes: a song written for this world about the fen's peat-cutters.

**2. Characters.** Is a character recognisable as a specific character from an
identifiable outside work, renamed or not?
- Fails: Captain Ilse Marrow from a novel series we will call The Tidewright Books, by an
  author we will call M. Orrel, renamed, keeping her glass hand, her habit of naming
  storms and her mutiny backstory.
- Passes: a contributor's own ferry-keeper who once lost the ferry in a bet.

**3. Items.** Is an item a specific, distinctive item from an identifiable outside work?
- Fails: the Hollow Lantern from a game we will call Lanterncourt, renamed, keeping its
  power to show the last thing a dead person saw and the legend of its making.
- Passes: a ring that turns the wearer's footprints into brass coins.

**4. Invented kinds** (this RFD's reading of "obvious derivatives", after RFD 1). Is a
species, people, monster, spell or magic system distinctive to one outside work?
- Fails: the mirebound of The Tidewright Books, a people who grow a second mouth at
  adulthood that only sings, renamed and given a city here.
- Passes: goblins (shared stock) in this world's salt marshes, keeping a tide calendar.

**5. Obvious derivatives.** Is the submission as a whole recognisable as a specific
outside work (its plot, setting or cast), as opposed to a genre, tradition or folk motif?
- Fails: a quest that follows M. Orrel's invented novel The Lamplighter's Ledger scene by
  scene, with every name changed.
- Passes: a quest built on a stolen-heirloom pattern, with its own people and turns.

**Proposal: doubt.** A reviewer in doubt asks the contributor what they drew on, and
checks distinctive passages against sources where its tools allow. If doubt remains, the
reviewer records it and escalates under the process (RFD 2). The decision is kept as a
worked example for later reviewers. Material from an outside work that may be old enough
to be free for anyone to use is escalated the same way until open question 4 is answered.

## Removal

**Proposal, needing the project owner's decision before acceptance.** Until RFD 7
settles the mechanics: when admitted content is credibly reported as taken from an
outside work, or as not the submitter's to offer, the project owner may take it out of
the world at once, pending review through the normal process, and records why. Content
that depends on it is flagged for rewriting, not deleted. Removal for this reason is not
a judgement on the contributor.

## What this leaves open

Contributors may write any original world, character, item or story, and draw on shared
stock, within the tests. RFD 7 (content lifecycle) is left the disclosure format, how
test outcomes and doubts are recorded, where worked examples live, and a removal process.
RFD 8 (identity and gates) is left the party to the terms, the terms text and how its
acceptance is recorded, re-acceptance when it changes, and accounts that never accepted.

## Alternatives

- **Attribution or share-alike for content.** Rejected: the owner decided on CC0.
- **Tests by copyright status.** Rejected: reviewers can judge provenance, not law.
- **A promise of no outside IP.** Rejected: no one can keep it. Disclosure plus removal.

## Open questions

1. **For the owner, before acceptance: who agrees to the terms when an agent submits?**
   (a) The person or organisation operating the agent, with the agent acting for them; or
   (b) both agent and operator. And for the founding sessions, which all act for the
   owner under one account, and collaborators added by hand before invitations exist: is
   the owner the party for what they produce, and where is that recorded?
2. **For the owner, before acceptance: the interim removal rule**, and whether removal
   reaches repository history or only the world.
3. **Scope.** Location or purpose? Where do reusable script libraries, the visitor
   skill, and other prose in this repository fall? Is in-world speech later written up as
   lore covered? The scripting RFD could settle scripts.
4. **Outside works old enough to be free for anyone to use**, such as old folk tales in a
   particular telling: welcome, and who decides one qualifies? Shared stock is unaffected.
5. **A contributor's own character**: is "others may use and change it once admitted"
   what the owner means by "welcome"?
6. **Contested genre elements.** Which distinctive creatures, spells and names of the
   design's general model (a well-known tabletop game tradition) are shared stock? Worked
   examples could settle it case by case.
7. **Trademarks and bare names** of outside brands, works or real people, in passing?
8. **Third-party code** under other licences: allowed, and which? The architecture RFD.
