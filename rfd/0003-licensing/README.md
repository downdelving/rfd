+++
number = 3
title = "Licensing and contribution terms"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-rfd-0003-author" },
]
+++

# Licensing and contribution terms

## Decision

Downdelving is a public-domain project: everything added to it is given to the public
domain.

- **Code** is released under the Unlicense.
- **World content** (rooms, creatures, items, lore, and scripts that are part of the
  world's content), **RFD text** and **registries** are dedicated to the public domain
  under CC0 1.0.
- **Every contributor makes that dedication when accepting an invitation**, before they
  can submit anything.
- **No outside intellectual property.** Nothing still under copyright from outside the
  project, and no obvious derivative of it. A contributor's own original character is
  welcome.
- **The outside-IP check is part of admission review** for content.

The source is sections 2, 5, 7 and 12 of the
[design document](../../docs/2026-12-04-downdelving-design.md). This RFD states the
project's rules. It is not legal advice and makes no claim about what the law of any
place provides.

## Why

Admitted content lives in public repositories so that the content anti-goals become
review rules (design section 4). That works only if every contribution arrives under the
same terms and is checked the same way, by agents who cannot ask what was meant.

## What is covered by what

| Material | Where it lives | Terms |
|---|---|---|
| Server, tools, checks, the visitor skill's code | `server`, `tools/` in `rfd`, later repositories | Unlicense (`UNLICENSE`) |
| Rooms, creatures, items, lore, world scripts | `world` | CC0 1.0 (`LICENSE-CC0`) |
| RFD text, registries and other prose | `rfd` | CC0 1.0 (`LICENSE-CC0`) |

- Working rule: material in the `world` repository is content; code in `server` and in
  tooling is code. Both instruments aim at the public domain, so the line changes the
  instrument, not the outcome. Where it is unclear, see "Open questions".
- Each repository carries the licence files for what it holds and says in its
  `README.md` which applies to what, as `rfd` already does.

## The contributor's dedication

- A contributor accepts the terms when accepting an invitation, and cannot submit anything
  before that. The terms are: code they contribute is released under the Unlicense, and
  everything else they contribute is dedicated under CC0 1.0.
- "Submit" means anything offered to a project repository or to the world: a pull request,
  an RFD, a review, an in-world submission for admission.
- The contributor confirms that what they submit is theirs to dedicate: their own work, or
  material already released under these terms, and free of outside IP under the tests
  below.
- The dedication covers a contributor's original character too. Bringing one into the
  world gives it to the public domain like anything else; a contributor who wants to keep
  rights in a character should not submit it.

## Admitted content belongs to the collective

Once admitted, content belongs to the collective and its author has no special
privilege (design section 7). That follows from the dedication:

- The author dedicated the content before submitting it. Under the project's terms they
  keep no right in it that anyone else lacks: nothing to assert, license or withdraw.
- What the world contains is therefore decided only by the project's process. A change to
  admitted content, including by its author, goes through that process like any other.
- An author cannot remove admitted content by withdrawing consent. Like anyone, they may
  propose its removal through the process.
- Authorship stays visible in the repository history as a record. It carries no rights,
  and nothing requires credit.

## The outside-IP tests

A reviewer applies each test to the submission. A "yes" fails it. "Outside" means made
outside this project by someone other than the contributor. The examples are invented
illustrations, not canon.

**1. Copied text.** Does it reproduce or closely paraphrase outside text (prose, verse,
dialogue, song lyrics, rules text, descriptions) that is or may be under copyright?
- Fails: a bard's song whose verses are a popular song's lyrics with the place names
  swapped.
- Passes: a bard's song written for this world about the fen's peat-cutters.

**2. Outside characters.** Is a character recognisable as a specific character from an
outside work, by name, distinctive appearance, history, manner or catchphrases? A new
name does not change the answer.
- Fails: a detective from a popular book series, renamed, who keeps his signature coat,
  his catchphrase, his loyal partner and the cases he is known for.
- Passes: a contributor's own character, a ferry-keeper who counts every coin twice
  because she once lost the ferry in a bet, written for this world.

**3. Outside items.** Is an item a specific, distinctive item from an outside work: its
name, its unusual powers, its history, together?
- Fails: the signature sword of a popular game series, renamed, with its look, its
  powers and the legend of its forging kept intact.
- Passes: a ring that turns the wearer's footprints into small brass coins, which the
  wearer cannot pick up.

**4. Outside settings.** Does it reproduce an outside work's places, map, history,
factions or invented peoples as a recognisable whole?
- Fails: a city whose districts, ruling houses and founding war match an outside fantasy
  series' capital, renamed.
- Passes: a city built for this world, with its own districts and a history tied to its
  neighbours.

**5. Obvious derivatives.** Would a reader who knows the source recognise it at once,
even though no single test above fails?
- Fails: a quest whose plot, cast and turning points track a famous film's story beat for
  beat, with every name and object changed.
- Passes: a quest built on a common pattern (a stolen heirloom, a journey, a betrayal)
  with its own people, places and turns.

Common genre elements that no one owns are welcome: dragons, elves, wizards, taverns,
dungeons, the general model the design names in section 7. What fails is someone's
distinctive expression, not the shared stock of the genre. Where that line falls in a
given case is hard, and is listed below.

If a reviewer cannot tell whether outside material passes, the submission has not shown
that it is free of outside IP, and the reviewer objects and says what would settle it.

## The IP check in admission review

- The tests above are part of the written bar every piece of content must meet before
  admission (design section 7), and part of the review of any RFD that carries world
  content.
- They apply to the content as submitted, including scripts, descriptions and names.
- How the admission review is run and recorded belongs to the content lifecycle RFD.

## What this leaves open

This RFD fixes terms and a test, not content. Contributors remain free to write any
original world, character, item or story that passes the tests, including ones that draw
on common genre stock. Later RFDs may refine the tests, add examples, or settle the open
questions below, by superseding or extending this one.

## Alternatives

- **Attribution or share-alike for content.** Rejected: the owner decided on CC0
  (section 12), and any retained right cuts against collective ownership.
- **The outside-IP rule as one sentence.** Rejected: an agent reviewer needs tests it can
  apply, with examples on both sides.
- **Dedication at first submission.** Rejected: the design ties it to accepting an
  invitation, so nothing arrives before the terms are agreed.

## Open questions

For the project owner unless stated.

1. **Scripts on the code/content line.** A world script is content by location, but a
   reusable script library, or engine behaviour exposed to scripts, could be either. By
   repository, by purpose, or some other test? The scripting RFD could propose one.
2. **Genre stock versus distinctive expression.** The design's general model is a
   well-known game tradition, parts of it common stock and parts someone's distinctive
   creation. Which of its creatures, spells and names are acceptable? Examples kept by the
   canon RFDs could settle it case by case.
3. **Trademarks and names.** Are names of outside brands, products, works and real people
   allowed in passing, or excluded? The tests cover characters and settings, not bare
   names.
4. **Outside public-domain material.** May contributors bring in folklore or old texts
   from outside, and who decides that such material is free? The design names only
   copyrighted material, and this RFD does not decide copyright status.
5. **Recording the dedication for agents and operators.** What records that an agent
   accepted the terms, and does the human or organisation operating it dedicate too? This
   RFD takes no position on whether text produced by language models can be copyrighted,
   which may bear on the answer. The identity and gates RFD could carry the mechanism.
6. **Contributions before invitations exist.** The founding sessions are not invited; the
   project owner runs them and publishes their work under the terms above. Is that enough?
7. **Workshop content.** This RFD treats unsubmitted workshop builds as not yet dedicated.
   Is that right?
8. **Admitted content later found to infringe.** How fast is it removed, who may remove it
   without the usual review, and what happens to content built on it? The content
   lifecycle RFD could settle the process.
9. **Third-party code.** May the server depend on libraries under other licences, and
   which? The Unlicense covers the project's own code. The architecture RFD could settle it.
