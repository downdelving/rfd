# Read this first: the founding hearings' records

The files in this directory are the brief, arguments and ballots of the hearings that prepared RFD 0005, as they ran on 2026-12-04. They were copied into this repository unchanged by RFD 0016's pull request, except `rulings.md`, which was copied again after the orchestrating session added "Cost of the hearings" to it. This note is the only file added. The court's tooling is in `../../court/`.

**Words attributed to the project owner.** Only words inside quotation marks that also appear in `docs/2026-12-04-owner-record.md` are his. The orchestrating session wrote the rest, including these:

- `context.md`, heading "What the project owner has said (quoted)", and `gods/case.md`, heading of the same name. Under these headings, the following are the orchestrating session's summaries of him, not his words:
  - that the model is D&D-like;
  - that what the explorer finds can change his fortunes, and his fortunes can change the world;
  - the rule on mysteries (an open question is fine, a clue needs explanations its author can defend, an answer is made only of things in the world);
  - that the content rating has a ceiling of R, and that G would not support a MUD's combat;
  - that later canon is written by adding, with absolutes avoided unless deliberately fixed;
  - that play must never punish a player for idling, wandering off or stopping.

  The owner record's seventh set lists these as summaries awaiting his confirmation.
- `tone/topic.md`: "The owner fixed the ceiling at R" is the same summary.
- `magic/topic.md`, `magic2/topic.md`, `history/topic.md` and `peoples/topic.md` describe "the owner's explorer" or "the owner's image" in the orchestrating session's words, around quoted fragments.

**What bound the hearings.** `rulings.md` opens "These bind every later hearing." That was an instruction to the advocates, who had to argue consistently with earlier results. It is not a statement of canon. The headings "ruled 3 to 2" record counts, not settled rulings. RFD 0005 governs what became canon. It holds the gods, death, history and tone as rulings, and magic, moral structure and the peoples as recommendations. It sets aside the last two sentences of the history ruling.

**What cannot be reproduced.** No seat or bench draw records its seed, so the draws are records, not evidence. The counts can be re-run with `court/count.py` and `court/retired/tally.py`, and they match `rfd/0005-founding-canon/hearings.md`.
