+++
number = 5
title = "Founding canon: cosmology, pantheon, magic, peoples"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-04-founding-canon-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-founding-canon-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-04-founding-canon-dissenter" }

[human_approval]
by = "ndouglas"
where = "Working session, 2026-12-04. Asked 'Do you approve RFD 0005 as drafted, with those four defaults?' (the caster pays nothing from her own person, left open for a later rules RFD; the content ceiling is R, with the usual level well below it; a clue needs explanations its author can defend; a god confined to one area needs no RFD of its own), the project owner replied 'Approved!'. Text approved as at commit 3f96101. Recorded in docs/2026-12-04-owner-record.md, 'Approval of RFD 0005'."
date = "2026-12-04"
+++

# Founding canon: cosmology, pantheon, magic, peoples

## Decision

This RFD proposes the world's founding canon. If it is accepted and committed, three things become canon:

1. **Four rulings and three recommendations**, as worded under "Ruling" in sections 1 to 7. The rulings are the gods, death, the shape of history and tone. The recommendations are magic, moral structure and the peoples: each was counted, but none is settled (see below).
2. **Fourteen deliberate absolutes**, listed in section 9, "The fixed ground". These are the only statements here that close anything. One of them, F15, is the author's proposal and not from a hearing.
3. **The author's other proposals**, labelled as such. They are defaults and readings, and they close nothing. As with the labelled proposals in RFDs 0001 to 0004, approval adopts them provisionally unless the project owner strikes one.

All seven come from hearings among Claude models and have no authority of their own. Moral structure and the peoples did not win every head-to-head pairing. Magic was reheard for that reason and does, but by one ballot, on a bench enlarged by two judges who both ranked the winner first; on the original five no position wins every pairing. The project owner has said the magic and moral schemas are not the ones he would have chosen (owner record, eighth set). Open question 6 asks him what he would choose. The record is in [`hearings.md`](hearings.md), which is part of this RFD.

It needs a generalist review, a dissenter review and the project owner's approval (`registry/ratification.toml`, kind `founding`). The project owner's approval is recorded in the front matter.

## Why

Every later writer needs to know what kind of world this is before adding to it. The design says founding canon is written broadly, covering cosmology, pantheon, how magic works and which peoples exist, within a D&D-like general model (section 7), and that the project owner approves it (section 11). RFD 0004 says how canon is phrased and expects founding canon to contain deliberate absolutes.

This canon is coarse on purpose: stock for later writers, not a gazetteer. It names almost no places and no rulers or dates. Under RFD 0004 it becomes canon when this RFD is committed. The design calls for founding canon to be drafted in dialogue with the project owner; the hearings prepared a proposal for that dialogue and do not replace it.

## How this was drafted

Seven properties were each put to a hearing. A script placed five seats far apart in a space of named axes; five advocates each owed an assigned seat a good-faith defence; a bench of judges, each defined only by what they want from a game, ranked the positions; a count picked one position as argued, with no blending. Each ruling bound the hearings after it. [`hearings.md`](hearings.md) gives the procedure, seats, ballots and counts. What a reader should know:

- **All advocates and judges were Claude models**, and the axes and the judges' descriptions were written by the orchestrating session, also a Claude model. A position nobody put on an axis was never argued.
- **Two processes were used.** Six rulings were made under the first: a bench of five and an instant run-off. Every one was 3 to 2 at the final count. The first magic ruling was withdrawn because its winner lost three of four head-to-head pairings. Magic was reheard under a second process: a bench of seven, a shortlist of three, an answer round, and a head-to-head count with no ruling unless one position wins every pairing. A property left undecided goes to the project owner. He agreed to these changes; his words are in the owner record.
- **Robustness.** The gods, death, history and tone each beat every rival head to head under the first process. Magic, reheard, won both its pairings (4 to 3 and 5 to 2), with the caveats given in section 3. **Moral structure and the peoples did not win every pairing.** Under the second process's rule, neither would have been a ruling. All three stand as recommendations.
- **The first bench's structure.** The same three judges (J2, J3 and J5, the three who speak for a long-time resident) formed the 3 to 2 majority in four hearings: the gods, moral structure, the peoples and history. The two who speak for a newcomer's first hour lost all four; they ranked the moral-structure winner last, the history winner fourth and the peoples winner third. One judge's first choice won six of the seven first hearings. So the 3 to 2 results are not independent findings. Four of them are one split in how the bench was drawn, and a bench drawn the other way could plausibly have returned a small named pantheon, a detectable stain and a familiar handful of peoples living mixed. Of the sixteen pairings behind the four robust rulings, eight were 3 to 2, so one changed ballot would remove the property in each. The first hour matters: RFD 0001's first intent is the owner logging in to wander.
- **What the brief told the hearings about the project owner.** The brief presented a number of statements as the project owner's quoted words, and advocates and judges argued from them as his. They covered: generic fantasy made distinctive; a hill dwarf, small and ill-equipped, exploring an abandoned mountain-dwarf kingdom; old resentments between hill and mountain dwarves; that it should feel "real and very personal"; what a good addition shows; what founding canon is for; that these properties express a philosophy; mysteries; an R-rated area and the worry about feeling compelled down a path; the gods; and tone clashing between writers. When this RFD was first written none of these was in the repository. The project owner has since said they may be published, and pull request #22 adds each one to `docs/2026-12-04-owner-record.md` exactly as the brief quoted it (seventh set). The brief also summarised him without quoting: that the ceiling is R, and the rule on mysteries. Those summaries are not his words. This RFD restates them as proposals and asks him to confirm them (open questions 4 and 5).
- The hearing files are outside this repository. Whether to commit them is open question 13.

## Proposal

### How to read this

- **Ruling.** The winning position, in the winner's amended words or close to them. A tag such as **[F3]** marks an absolute kept in section 9. Section 10 lists every place where the text departs from the bench's words. The bench's exact words are in `hearings.md`.
- **Author's proposals.** Answers the bench did not give. They are the author's defaults and readings, phrased to leave room: a later writer may add an exception or a canon RFD may refine one, under RFD 0004, without superseding this RFD. Only section 9 closes anything.

### 1. The gods

**Ruling.**

- Every god was once a real mortal whom remembrance kept from finishing dying **[F1]**. They are called the kept.
- There are thousands. Each is bound to what keeps it: its own river, kin or craft.
- A kept one acts only on its own ground, mostly through sworn mortals, and every act spends some of the remembrance that holds it **[F2]**.
- As a rule they love their own and take sides.
- Only someone who truly lived can be kept. An invented name feeds nothing **[F1]**.
- Where the world came from is not known. The kept were mortals and did not see it made.

Robustness: beat every rival head to head.

**Author's proposals.**

- *Anchors (left by the bench).* Shared custom, not a shared pantheon. The forms of keeping are recognisable almost anywhere: a name spoken at table, cut over a door, poured for at a stone. Strangers can swear together, each by their own kept. And a kept one bound to a trade or a road is known wherever that trade or road goes. Being known somewhere is not the same as being able to act there.
- *What "ground" means.* For a river it is a place. For a kin or a craft the ruling does not say, and this RFD does not decide. **[F2]** fixes only that no kept one acts everywhere and none acts for nothing. Whether a kin-bound kept one acts wherever its kin stand is for the RFD on sworn mortals. Until then, a character away from home may find their kept weak or silent.
- *Spending and tending.* Acts cost the kept one, so the kept act sparingly. What restores them is their keepers' ordinary custom, which goes on whether or not any player takes part. Feeding a name is never a task a character must repeat to keep standing (RFD 0001, anti-goal 4).
- *Not wizards.* What a kept one does through a sworn mortal is the kept one's act and spends remembrance. It is not magic in the sense of section 3.
- *The origin.* Accounts of the world's making are written as held by whoever tells them. Establishing one as so would take a founding RFD.

### 2. Death

**Ruling.**

- The dead walk to the Lowward, a real country that people prepare for. Arriving is finishing. Nobody who dies ever lives again **[F3]**.
- Those who fail to arrive, for want of rites, names or settled debts, are the restless dead. They are common. Any people long on its ground has customs for them.
- A defeated character is beaten, robbed, captured or left for dead.
- True death comes to a played character only past a mortal threshold that the fiction has announced and the player has knowingly crossed **[F4]**.

Robustness: beat every rival head to head.

**Author's proposals.**

- *What holds the dead, without a judge.* The moral ruling says nothing weighs an act. So a debt does not hold the dead because it is deserved. The proposal: what holds a walker is what the walker cannot put down. A restless one never properly sets out, for want of what the living give a walker (rites, so that they are let go; a name, so that they know who is walking) or because of unfinished business they carry as their own. A debt holds the dead when the dead one holds it, and is settled when the dead one accepts that it is: by payment, by forgiveness, or by the rite their own people use to close a tally. On this reading justice is not the test, and an extorted debt may hold as well as an honest one. Customs differ on the details. Nothing here enforces an oath on the living.
- *Defeat where nobody is near (left by the bench).* "Left for dead" needs no captor or rescuer. A character beaten in an empty place comes to later, where they fell or crawled, and poorer. What they lost stays in the world. The restless dead are held by wants of their own and, as a rule, bar, drive off or take; they seldom want a stranger's death.
- *Stopping costs nothing.* A character whose player stops, idles or leaves is later found out of that danger and has lost nothing by stopping. The mechanics are for a later RFD, under that requirement. If that proves open to abuse, it is a conflict between a safeguard and play, and RFD 0001 says it is escalated, not settled here.
- *Announcing a threshold.* In the fiction, in terms the character would understand, and plainly enough that the player cannot miss it. Stepping back is possible until it is crossed. **[F4]** covers played characters; others die as their stories require.
- *The Lowward (left by the bench).* Canon establishes that it is real, that the road goes down, that arriving is finishing and that nobody returns. So no report from it exists: the restless never arrived and the kept never set out. Everything else told of it is written as held.

### 3. Magic

This section follows the rehearing. The first ruling's "what is drawn is gone" is withdrawn.

**Ruling.**

- Magic lies in places, materials and made things. Mortals find it, carry it and spend it **[F5]**. It is rare.
- Its laws are written, taught and exact. A correct working always does the same thing **[F6]**. What old peoples bound into their works must be read on site.
- Something else pays: the place, the materials, nearby living things. The price is stated first **[F6]**.
- What is drawn leaves the place for a time. Thin ground refills daily, deep ground over generations.
- Workings never touch remembrance **[F16]**, but kept gods defend their ground.

The winning argument calls the laws the Reckoning; this RFD keeps the name.

Robustness: **a recommendation, not a settled ruling.** It won both pairings on a bench of seven: 4 to 3 against a learned trade costing only effort, and 5 to 2 against magic as a loan. The project owner should read that count with these facts beside it:

- The 4 to 3 follows the bench's split on rules exactly. The four judges who want firm rules (J3, J4, J6, J7) ranked this position first; the three who want room (J1, J2, J5) ranked it below the learned trade. This is the "strict law" seat. The first hearing's ballots had already shown the same split: J3 and J4 put it first, and J1, J2 and J5 put it fourth, last and last.
- Both added judges were given "firm rules", and both ranked it first. The first five judges were placed by a script. The orchestrating session chose the two added judges by hand, not by the script. It gave them two new pleasures and set both to bored by the conventions, the first hour and firm rules, so that each two-valued axis would split 4 to 3. It did not check which axis the first magic hearing had turned on, so both landed on the firm side of the split that decided the rehearing.
- On the original five judges alone, no position wins every pairing: this one loses to the learned trade, 2 to 3.
- One ballot in the majority of four (J3) gives as a reason a rule the final position no longer contains: that a working draws from a person only if the caster names them.
- The refill clause, which removed the main objection to the first ruling, entered in the winner's final amendment. No rival was given a turn to answer it, and the openings and rebuttals the judges read argue the opposite, that finitude is the point.
- All four judges who chose it put the same objection to it: the caster's own cost, below.

**Author's proposals.**

- *What a working costs the wizard herself, and what limits casting (left by the bench).* Four of the seven judges (J3, J4, J6, J7) put this to the winner. The honest answer is that by this law a working takes nothing from her own person. That is the ruling's real cost, and the judges saw it. The limits are supply and consequence. She has what she carries, which was hauled out at risk and is finite, and what the room holds, which on thin ground is a few small workings before it is empty until tomorrow. In a fight she can run a room dry, and she is choosing what near her pays. Others can see what she drew and from whose ground. This is not a full answer. The ruling sets no price on the caster's own person; whether there is one is undecided and is put to the project owner as open question 7. The two losing finalists answered it with fatigue and with a price in the self.
- *Rare, yet cast daily.* The first ruling gave a reason for rarity (magic lies deep and far from settled ground); the final position says only "it is rare". With thin ground refilling daily, that reason is weaker, and two writers could now write a lamp-lit town and a town where a lit lamp is remarked on. As a default: thin ground holds enough for a few small workings a day, the Reckoning takes years to learn and few are taught it, and a working done in a settled place draws on ground and living things that belong to someone. So a village has no lamp for every door. Large workings need deep ground or hauled stock. What keeps magic rare is not settled by the ruling, and is open question 7a.
- *The latecomer.* Thin ground has refilled by morning, so a newcomer's first hour has magic near the door however many came before. Deep ground that earlier players drained stays drained for longer than any of them will play, so those choices leave a mark and there is reason to go further. As a rule, drawn ground returns; a place that never recovers is not closed, and a writer who wants one gives it its own reason.
- *Rooms resetting.* Whether and how fast ground refills in live state is for RFDs 0006 and 0007. Canon asks only that thin ground returns quickly and deep ground slowly.
- *Reading a ruin.* Spent ground and its slow return date a place. That is a clue with a defensible meaning.
- *The kept and their ground.* A working draws on ground, not on remembrance, so it cannot touch a kept one. Drawing on a shrine's ground is a slight the kept one may answer through its sworn. The stated price says whose ground pays.
- *What a tradition teaches, disputes and can be cheated over (left by the bench).* The laws are a grammar, not a dictionary. Peoples did not share their workings, so traditions differ in which workings they hold, how they read old works, and who may draw where. A buyer can be cheated with spent stock sold as charged, or a false reading of a door.
- *Drawing from a person.* The first ruling said a working never draws from a person unless the caster names them. The final position does not say it. As a default, on unposted ground a stated price does not include a person, and until a rule exists a played character is never part of a price without their player's consent, posted ground or not. Anything further is open question 8.

### 4. Moral structure

**Ruling.**

- Good and evil are judgments people make. No god, spell or stone weighs an act, reads a heart or judges the dead, and the road to the Lowward is the same for all **[F9]**.
- Evil is also the name of a corruption that happens to people, places and hoards, by exposure, not by deed. It shows physical signs and never shows guilt **[F9]**.
- It can be caught, carried, resisted and sometimes cured at a cost. Blame for it is argued.

Robustness: **the winner did not win every pairing.** It beat seats 1 and 3 and lost to seats 2 and 5, each 2 to 3. Both of those hold that the world enforces oaths and debts but not goodness. This stands as a recommendation with that weakness. The project owner has said of the first magic and moral rulings that they are not the schemas he would have chosen but that he finds them interesting; that is recorded in the owner record and is not an approval.

**Author's proposals.**

- *Does ordinary fighting expose a character (left by the bench)?* As a default, no. Exposure comes from corrupted things, by staying, carrying or keeping, and the physical signs are visible before a character commits. This keeps play from becoming a round of fighting and cleansing (RFD 0001, anti-goal 4).
- *First causes.* What first begins a corruption is not established. **[F9]** fixes only that corruption is never a verdict.
- *Old wrongs.* What was done, by whom and what followed can be established like any particular (section 6). Whether it was right cannot.

### 5. The peoples

**Ruling.**

- A people is shaped by its ground, its dead and its kept gods. Change those and the people changes: over generations, never within one life **[F10]**.
- There are dozens of peoples, mostly local. No people is established as known everywhere.
- As a rule each keeps its own lands. Mixed settlements are rare and remarked on. Children of two peoples are told of as rumour, about somewhere else.
- Some peoples were shaped into predators. They hunt the others by nature, and no bargain with them is known to have held. They are never playable **[F11]**. They may be fought on sight, and the peoples who live near them do.
- Who is to blame for their making stays argued.

Robustness: **the winner did not win every pairing.** It beat seats 2, 3 and 4 and lost 2 to 3 to seat 5, whose enemy peoples are afflicted, blameless and in principle curable. No seat beat every rival. This stands as a recommendation with that weakness. Two things bear on **[F10]** and **[F11]**: the one pairing lost was on exactly this point, and the winning advocate's own note says the shaping law threatened to soften the assigned seat, and "never within one life" entered in the rebuttal that answered it.

**Author's proposals.**

- *Kin and people.* **Kin** is the wider likeness (dwarf, elf, human, halfling). A **people** is what a ground, its dead and its kept have made (hill dwarves). A character belongs to a people.
- *How players of different peoples meet.* At fords and markets, which the winning argument names, and above all at the frontier of section 6: mended roads and cleared halls are no people's home yet. **This is in tension with the ruling**, and the project owner should weigh it. The bench chose "apart" over "mixed". If mixing is ordinary where players are, players will mostly meet the losing seat. The author knows no other way for players of different peoples to play together. A mixed company is still noticed, and somebody at the hall door minds.
- *Away from home.* By **[F10]** a character stays what they are. Being a stranger is a cost within the story, not a penalty on a player for wandering.
- *Telling a predator people from any other (left by the bench).* A people enters canon only by RFD, so the predator peoples are a short, known list. An area that holds one posts it (section 7). A stranger of an unknown people is, by default, a person with reasons.
- *What a deed could change (left by the bench).* Where they hunt: a stair closed, a door held. The argument over who made them, since what was done to their ground can be established. And their ground itself, which by the ruling's own law would change their descendants. Whether any living predator has ever been changed is not established.
- *Children of two peoples.* Whether any exist is not established. A played character of two peoples waits for a canon RFD.

**A starting list (author's proposal).** A handful, openly incomplete; nothing here closes it. These six are in canon when this RFD is committed, and a writer may build with them from these sketches, adding local detail by ordinary review.

- **Hill dwarves.** Dwarves the hills made: low doors, a long memory for debts, kept ones who were shepherds and well-diggers.
- **Mountain dwarves.** The same kin made otherwise, by deep stone and the dead they keep in it. The two are kin with old resentments. Each has its own account of how those began, and canon does not choose.
- **Humans.** Several peoples, each of its own ground.
- **Wood elves.** Elves that one old forest made. Other elven peoples are left to later writers.
- **Halflings.** A small-statured kin of the lowland river flats, in more than one people.
- **The Thirl.** A predator people **[F11]**, from the winning argument. They live in deeps that were drawn empty generations ago. Their ground gave nothing, so it made them into things that take: stores, warmth, flesh. The winning argument says a Thirl is not evil but hungry the way a pike is hungry. Whether those deeps are refilling, and whether the Thirl have speech, customs or dead of their own, is not established (open question 9).

### 6. The shape of history

**Ruling.**

- The past is a heap with no pattern **[F12]**. Pasts lie piled on one another, some better than now and some worse, none golden **[F12]**.
- Beyond a few generations, what the peoples hold about the past is story, and their stories disagree.
- Each ruin fell for its own reason, in its own time, and a delver should expect older ground beneath it.
- The age is going upward: roads mended, halls resettled, frontiers pushed out.

Robustness: beat every rival head to head, with three first choices of five; three of its four pairings were 3 to 2. The winning argument leaned on the first magic ruling's permanent depletion for more than the two sentences below: it was its answer to what recovery costs.

**Two sentences of the ruling were set aside.** The winning position ended: "Recovery is measured in settlement, never in magic. Reopening spends what it finds, so the frontier always moves deeper." Both were argued on the first magic ruling. The second no longer fits, since drawn ground now refills. No bench has reheard them, and they are not proposed as canon.

**Author's proposals.**

- *In their place.* Recovery in this age is counted in roads, halls and people. Reopening spends what lies near at hand, and deep ground is slow to return, so the frontier tends to move outward and down. This is the author's wording and no bench heard it.
- *The kept as witnesses.* A kept one was one mortal with one life's view, and a partisan. It knows its own ground and little beyond. And the deep past is the part whose kept have gone unfed.
- *The restless dead as witnesses (left by the bench).* A restless one is held by one unfinished thing. As a rule it knows its post, its debt and its last days, and little since. It wants something, it can lie, and it can be wrong. Its testimony adds an account to the heap. Laying it to rest removes the witness.
- *What a find can settle for good (left by the bench).* Particulars. This floor lies under that one. This door was barred from inside. This tally stops mid-column. RFD 0004 already says a definite fact about a particular thing closes nothing beyond it. Anyone whose story denies an established particular has been shown wrong. A find does not settle why, or the wide story, or blame.
- *For writers.* A broad claim about the deep past is written as held by whoever tells it. Each ruin has a true cause, made of things that exist in the world, which its author can state when asked. Neighbouring ruins may share one.
- *Records.* Founding canon establishes no common calendar or chronicle. Old records are particular things, each one hand's account. A calendar or era takes an RFD.

### 7. Tone and cosmic horror

**Ruling.**

- The usual tone is wonder: strange, generous, asking first for curiosity.
- Areas may differ widely, but only behind a posted edge that names the tone, how near the content ceiling the area goes, and the way around. Unposted ground is always default ground **[F13]**.
- Things beyond understanding exist only in the deepest, farthest places and are not the truth of the whole **[F14]**. Most lives never meet them.
- The world usually sits well below its content ceiling. Content at the ceiling is rare, signposted and avoidable **[F13]**.

Robustness: beat every rival head to head.

**Author's proposals.**

- *A rule on mysteries.* An open question is welcome. A clue needs explanations its author can defend. An answer is made only of things that exist in the world. The brief gave this to the hearings as a summary of the project owner's view; one sentence of his on the subject is in the owner record. He is asked to confirm it (open question 5).
- *"Beyond understanding" and that rule.* The phrase describes where mortals stand, not where the author stands. A writer placing such a thing can say, out of character and to a reviewer, what it does and what each clue about it means, and it breaks none of the fixed ground. What stays unanswered is what it is and why. As guidance for writers and reviewers: "the deep did it" is not a cause for a ruin, and each such thing is substantial under RFD 0004 and enters by RFD.
- *How the deep stays strange (left by the bench).* Most of the deep is ordinary deep: ruins, deep ground, restless dead, predators, older floors. Where the reopening comes near a thing beyond understanding, it goes round.
- *What the player who goes furthest earns (left by the bench).* Particulars nobody else has, finds to carry out, ground others can follow into, and the standing of having been there. Not the answer to the whole.
- *What a post is.* Both in the fiction (a cairn, a warning) and plain to the player. Default ground may hold danger, predators and death, told briefly. What needs a post is a change in tone or in how much is shown. Whether a given area needs one is judged at admission (RFD 0007).

### 8. The lighter properties

No hearing was held on these. All of this section is the author's proposal.

**The ceiling of power.** This is the default the later rules RFD starts from, not a fact about the world, and that RFD may move it. A character grows by what they know, carry and are owed, and by who remembers them. As a default, a character at their strongest is a match for a hall, not a country, and a prepared band of ordinary folk stays dangerous to them. A newcomer with the right find can matter in the same room as a veteran. Being kept after a true death is something others do for the dead. Growth must not become a grind (RFD 0001, anti-goal 4).

**Register.** Comedy is welcome, and the funniest things in the world should be its own people. Humour that depends on the outside world breaks it: references, catchphrases, parody of named works. A writer may leave a scene silent. Idiom is plain present-day English; mock-archaic speech is not required. A word fails when it brings the outside world in with it. A people may have a register of its own.

**The content ceiling.** Proposed: R **[F15]**, in the sense film ratings use the letter. Violence with its consequences, cruelty, horror, coarse language and adult themes may appear, told and not dwelt on. The owner record holds his words that "morality mostly becomes interesting somewhere in that R-rated area". That the ceiling is R was the brief's summary, so it is put here as a proposal for him to confirm, with a list of what lies outside it (see F15). The usual level is well below the ceiling: a fight is won or lost, not lingered over.

**Declining a path.** A player or writer should be able to see a path coming and turn aside.

- *The posted edge* **[F13]** tells a player the tone, the level and the way around before they enter. As guidance for writers and reviewers: what ordinary play needs should not lie only behind one.
- *The announced threshold* **[F4]**: stepping back is open until it is crossed.
- *The price stated first* **[F6]**: declining to work it costs nothing.
- *Walking away.* A player may stop at any point and loses nothing by it (section 2).
- *For writers.* Posting falls on whoever wants to go darker. No writer is asked to write at the ceiling, and an addition beside a posted area may be default ground.

### 9. The fixed ground

RFD 0004 asks that an absolute be stated as a commitment, with why the world needs it fixed and what later writers can no longer add. These are the absolutes this RFD keeps, and the only statements in it that close anything. F7 and F8 are withdrawn with the first magic ruling; the numbers are not reused. Changing any entry takes a superseding founding RFD.

**F1. The gods are kept mortals.** Every god was once a real mortal, held by remembrance. Only someone who truly lived can be kept.
*Why fixed:* it is the mechanism of the divine, and the death and peoples rulings stand on it.
*Closes:* a creator god; a god worshipped into being from nothing; a god that is an abstraction or a force. Powers that are not gods are not closed.

**F2. No kept one acts everywhere, and none acts for nothing.** A kept one acts only on its own ground, and every act spends remembrance. What counts as ground for a kin or a craft is not fixed here.
*Why fixed:* otherwise some god sees and judges everywhere, and one writer's free miracle binds every later scene.
*Closes:* an all-seeing or all-reaching god; divine acts that cost nothing.

**F3. Nobody who dies ever lives again.** Arriving in the Lowward is finishing.
*Why fixed:* it makes death the one thing that cannot be bought back. Left open, any ruin's dead are waiting for a rite.
*Closes:* resurrection, raising, and return in a new life, stated as so. The kept and the restless dead are not alive and are not closed. Peoples may believe otherwise.

**F4. True death comes to a played character only past an announced mortal threshold, knowingly crossed.**
*Why fixed:* death is permanent, so it must be chosen.
*Closes:* any area, creature, trap, working or player that kills a played character who has not crossed one.

**F5. Magic lies in the world, not in persons.** Nobody is born with it and nobody produces it.
*Why fixed:* it makes magic findable by anyone and keeps it apart from what the kept do.
*Closes:* inborn gifts, magical bloodlines, power generated by the caster.

**F6. A correct working always does the same thing, and its price is stated first.**
*Why fixed:* many writers can then write magic without contradicting one another, and a trace of old magic is a clue with a defensible meaning.
*Closes:* wild magic; a working that behaves differently for different casters; contradictory laws that are both true; a price learned only afterwards. What an old made thing holds is not closed: it must be read.

**F7.** *Withdrawn.* ("What is drawn is gone.")

**F8.** *Withdrawn.* ("A working draws from a person only if the caster names them.")

**F9. Nothing weighs an act, reads a heart or judges the dead, and corruption is never a verdict.** The road is the same for all. Corruption is not earned by wickedness and its signs never show guilt.
*Why fixed:* every quarrel stays a quarrel between people. One reliable detector would end all of them.
*Closes:* detecting good, evil, guilt or honesty by any art; an afterlife that rewards or punishes; a divine verdict stated as fact; corruption as proof of wickedness. Arts that establish physical particulars are not closed.

**F10. A people changes only over generations, never within one life.**
*Why fixed:* it makes a people more than an upbringing.
*Closes:* a person remade into another people by fostering, cure, rite or magic; a people transformed in a season.

**F11. Predator peoples are never playable, and may be fought on sight.**
*Why fixed:* the world needs something that may be fought without a quarrel behind it, and a played predator would undo that.
*Closes:* a predator-people character for a player. The exceptional individual and the bargain that holds are not closed; none is known. F10 still applies: such an individual would be one who acts against its shaping, not one remade into another people.

**F12. No pattern, single fall or golden age stands behind the past.**
*Why fixed:* a world-wide event becomes the cheapest answer to every ruin.
*Closes:* a cataclysm that explains most ruins; a known cycle of ages; an age better than this one in every respect. Local better days and regional catastrophes are not closed.

**F13. Unposted ground is default ground.** A departure exists only behind a posted edge that names the tone, how near the ceiling the area goes, and the way around. Ceiling content is always avoidable.
*Why fixed:* the rule has to fail safe. A writer who forgets a post has written a default room badly, not an ambush.
*Closes:* an unposted area that leaves the default tone or level; ceiling content with no way around it.

**F14. Things beyond understanding lie only in the deepest, farthest places and are not the truth of the whole.**
*Why fixed:* if the incomprehensible were the foundation, every local story would be a footnote to it.
*Closes:* a revelation that the world rests on something unknowable; such a thing in settled ground, or offered as the cause of ordinary events.

**F15. The content ceiling is R.** *(Author's proposal, not a ruling.)* Outside it, even behind a posted edge: sexual content beyond implication; any sexual content involving children; sexual violence shown on the page; detailed dwelling on torture.
*Why fixed:* writers, players and operators need to know the outer limit before taking part.
*Closes:* content beyond the ceiling anywhere.

**F16. Workings never touch remembrance.**
*Why fixed:* it keeps magic and the kept apart. Without it a wizard could starve, feed or bind a god, and section 1 would rest on section 3.
*Closes:* a working that draws on, or acts directly on, a kept one or the remembrance that holds it. Workings on the memory of the living, and on things that carry a name (a stone, a lintel), are not closed here.

### 10. Where the wording departs from the bench's

Softened absolutes:

| The bench's words | As proposed |
|---|---|
| "They love their own and take sides." | "As a rule they love their own and take sides." |
| "Where the world came from is unknown, even to the gods." | "... is not known. The kept were mortals and did not see it made." |
| "every people has customs for them" | "Any people long on its ground has customs for them." |
| "none known to everyone" | "No people is established as known everywhere." |
| "Each keeps its own lands" | "As a rule each keeps its own lands." |
| "mixed children a rumour" | "Children of two peoples are told of as rumour." |
| "cannot be bargained with" | "no bargain with them is known to have held" |
| "Beyond a few generations there are only stories" | "... what the peoples hold about the past is story" |
| "older ground lies beneath it" | "a delver should expect older ground beneath it" |

Other changes of scope or sense:

| The bench's words | As proposed | Why |
|---|---|---|
| "True death comes only past a mortal threshold" | "... comes to a played character only past ..." | The threshold is a protection for players; other inhabitants die as their stories require. |
| "Evil is a corruption" | "Evil is also the name of a corruption" | The first sentence of the same ruling uses the word for a judgment. |
| "The world sits well below R" | "usually sits well below its content ceiling" | The ceiling is proposed separately (F15); "usually" is in the hearing's own question. |
| "every act spends the remembrance" | "spends some of the remembrance" | One act does not unmake a kept one. |
| "by exposure, not by deed" | kept in the ruling; not fixed in F9 | F9's argument supports only that corruption is never a verdict. |
| History's last two sentences | not proposed | Set aside with the first magic ruling (section 6). |
| "mortals find, carry and spend it" | tagged F5 | The seat's value is that mortals do not produce magic. |

### 11. Where this departs from the general model

The design fixes a D&D-like general model. A reader who knows that model will not find these here. Each is argued above; they are gathered so the project owner can see the sum.

- **Raising the dead**, or rebirth (F3).
- **Creator gods, and a pantheon known everywhere.** Gods are local dead mortals (F1), and none reaches everywhere (F2). How far a cleric's power travels is undecided.
- **Inborn magic**: the sorcerer and the magical bloodline (F5). Tieflings are on the accepted list in RFD 0003; here they could be a people, but not one born with magic.
- **Wild magic**, and a working whose price is learned afterwards (F6).
- **A cost the caster pays from herself** is undecided, not absent. The ruling has the place pay and sets no price on her; whether there is one is open question 7.
- **Detecting good, evil or lies, and a judged afterlife** (F9).
- **A people evil by nature.** There are predator peoples instead, never playable (F11).
- **A familiar handful of peoples living mixed everywhere**, and half-elves and the like as ordinary (section 5).
- **A world-wide cataclysm or lost golden age** (F12), and a common calendar.
- **Very high power for one character**, as a default only (section 8).

## What this leaves open

Almost everything particular. Founding canon names no place, ruler, date or kept one, and six peoples out of dozens. What is closed is in section 9. Where this RFD is silent, RFD 0004 applies, and silence is not a prohibition.

The route each addition takes, under RFD 0004's test:

- **A new people** needs an RFD.
- **A kept one.** RFD 0004 lists "a people, deity ... not already in canon". **Reading, for the project owner's confirmation:** this RFD puts the kept into canon as a kind, thousands strong. A kept one confined to one area is then an instance of something already in canon, and is admitted by ordinary review, like a creature confined to one area. A kept one that more than one area relies on, or one widely known, needs an RFD. If he reads RFD 0004 the other way, every local kept one needs an RFD.
- **A kind of magic, a calendar or era, a thing beyond understanding** needs an RFD. A particular working or bound thing within the laws of section 3 does not.
- **Places, ruins, customs, local corruption, posted areas** go by ordinary review (RFD 0007).

So a writer can build a first region from this RFD: one of the six peoples, its local kept, its dead and its ruins. Game rules (how defeat, casting, exposure and growth are counted) are left to later RFDs.

## Alternatives

The strongest losing position for each property. `hearings.md` gives the judges' reasons.

- **The gods.** Six named gods, each the shared mind of one people, working open miracles. Lost 2 to 3: an openly judging god is a referee.
- **Death.** The remembered wake at a hearth by dawn, and raising is a known art. Lost 2 to 3: read as a respawn, and it fails the solitary delver.
- **Magic.** A learned trade under one hidden law, costing only effort. Lost 3 to 4: a cost of fatigue asks nothing, and a law only authors can see. Magic as a loan lost 2 to 5.
- **Moral structure.** A cosmic stain read by a rare silver. Lost the final count 2 to 3: an alignment meter by another name. The two oath-and-debt positions each beat the winner head to head.
- **The peoples.** The same shaping, with a familiar handful living mixed. Lost 2 to 3: the stock setting. The position with curable, afflicted enemies beat the winner head to head.
- **History.** One event known everywhere by name, and decline since. Lost: the named event becomes the answer to every empty hall.
- **Tone.** A wry default close to the ceiling, with nothing unknowable. Lost 2 to 3: a default near the ceiling ambushes the newcomer.

On form: a single author writing canon directly was not chosen, because one model writes the world it already favours. Blending positions was forbidden by the hearings. Splitting is open question 1.

## Open questions

The stub's three, answered as proposals:

1. **Does it split?** Not now. The rulings bound one another and the author's answers cross them. Detail goes into later canon RFDs.
2. **Where are the absolutes gathered?** In section 9. A later RFD that commits one gives it a section of the same name and form. Whether a registry file should index them is for a process RFD.
3. **What outside material needs ruling on first?** None blocks this RFD. It uses dwarves, hill dwarves, elves, wood elves and halflings, all on RFD 0003's accepted list, and generic furniture. One confirmation is asked: that "mountain dwarves" fall under the accepted stock, since the list names hill dwarves only. The dissenter's review notes that magic as a store lying in the land, spent by casting, resembles the central mechanic of established works. The project owner has answered that in session, and it is in the owner record: a mechanic similar to established works is fine "if we do not directly appropriate language, terminology, etc". The author has checked section 3 against that: its terms (working, thin and deep ground, drawing, refilling, the Reckoning) are plain words or the advocates' inventions, and the author knows of no outside work they are taken from. Reviewers are asked to check, and the same for the Lowward, the kept and the Thirl.

For the project owner. The first four most need his attention:

4. **The content ceiling of R** and the list of what lies outside it (F15).
5. **The rule on mysteries** (section 7), and the brief's other unquoted summaries of him listed in the owner record.
6. **Magic, moral structure and the peoples.** These are recommendations, not settled rulings, and F5, F6, F9, F10, F11 and F16 are fixed on them. He has said the magic and moral schemas are not the ones he would have chosen. So the plain question, before anything is fixed: **what would he choose for each of the three?** Failing an answer, whether each stands as counted, is reheard, or is decided by him. With the peoples goes the tension between "apart" and where players meet.
7. **What a working costs the wizard herself** (section 3). Undecided. The ruling leaves her own person untouched, and all four judges who chose it asked about that. Nothing in this RFD bars a later answer.
   7a. **What keeps magic rare**, now that thin ground refills daily (section 3).
8. Whether a working may ever draw from a person, and how attacks between players are governed. Until a rule exists, a played character is never part of a price without their player's consent.
9. What the Thirl are: whether a predator people has speech, customs and dead, and so whether they are persons.
10. The reading that a local kept one needs no RFD ("What this leaves open").

For reviewers and later RFDs:

11. What counts as a kept one's ground for a kin or a craft (the RFD on sworn mortals).
12. Whether corruption has anything like a will; whether the living can find the road to the Lowward; whether the dead can be laid with a lie.
13. Whether to commit the hearing files. If so, after pull request #22 merges, since they carry the statements it records.
14. Whether a reviewer may decline content behind a posted edge (part of RFD 0001's open question).
