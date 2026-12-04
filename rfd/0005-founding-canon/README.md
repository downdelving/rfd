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
verdict = "object"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-04-founding-canon-generalist" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-04"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-04-founding-canon-dissenter" }
+++

# Founding canon: cosmology, pantheon, magic, peoples

## Why

Every later writer needs to know what kind of world this is before adding to it: whether there are gods, what death is, how magic works, what good and evil are, who lives here, what lies behind the present, and how it should feel. The design says founding canon is written broadly, covering cosmology, pantheon, how magic works and which peoples exist, within a D&D-like general model (section 7), and that the project owner approves it (section 11). RFD 0004 says how canon is phrased and expects founding canon to contain deliberate absolutes.

This RFD proposes that canon. It is coarse on purpose: stock for later writers to build from, not a gazetteer. It names almost no places, no rulers and no dates.

Nothing here is canon until this RFD has been reviewed by a generalist and a dissenter and the project owner has approved it (`registry/ratification.toml`, kind `founding`). The design calls for founding canon to be drafted in dialogue with the project owner. The procedure below prepared a proposal for that dialogue; it does not replace it, and the pull request is where it continues.

## How this was drafted

Seven properties were each put to a hearing, in this order: the gods, death, magic, moral structure, the peoples, the shape of history, tone and cosmic horror.

- For each property the orchestrating session wrote a few named axes, each with a handful of values. A script then placed five seats at positions far apart in that space, so that no seat was a variation on a favourite.
- Five advocates were each assigned one seat and owed it a good-faith defence over two rounds: an opening, then a rebuttal ending in a "position as amended".
- A standing bench of five judges ranked the five amended positions. Each judge was defined only by what they want from a game (the bench is described in the record at the end) and held no view on the property beforehand.
- An instant run-off count of the five ballots picked one position, as argued. Judges and counters were forbidden to blend positions or write a compromise. Each ruling bound the hearings after it.

What a reader should know about this procedure:

- Every advocate and every judge was a Claude model, and the axes and the judges' descriptions were written by the orchestrating session, also a Claude model. The positions heard were the ones those axes could express. A position nobody thought to put on an axis was never argued.
- The rulings have no authority of their own. They are recommendations, and they become canon only through this RFD's review and the project owner's approval.
- Every ruling was 3 to 2 at the final count. No judge asked for a remand in any hearing.
- Four rulings are robust to the counting rule and three are not. This is reported under each property and in the record. Magic is the weakest: its winner lost three of its four head-to-head pairings.
- The brief given to advocates and judges carried working premises that no committed RFD or document in this repository records: a content ceiling of R, a rule on mysteries, and a recurring picture of a hill dwarf exploring an abandoned mountain-dwarf kingdom. The bench reasoned from them. This RFD does not rely on them as anyone's decision. Where one matters, it is restated below as the author's proposal, to be approved or struck.
- The hearing files (briefs, arguments, ballots and the counting scripts) are not in this repository. The record at the end of this RFD is what the repository holds of them. Whether to commit them is an open question.

## Proposal

### How to read this

Each property below has two parts.

- **Ruling.** The winning position, in the winner's amended words or close to them, phrased as RFD 0004 requires. Statements are "stated as so" unless they say who holds them.
- **Author's proposals.** Answers the bench did not give: tensions between rulings, and the points each hearing left for later work. These are the author's, not the bench's. A reviewer or the project owner may strike any of them without touching the ruling.

RFD 0004 allows an absolute only as a deliberate commitment. The absolutes this RFD keeps are gathered in "The fixed ground" and tagged where they occur, like this: **[F3]**. Every other absolute in the bench's wording has been softened; "Softened wording" lists each change. The bench's exact words are in the record.

### 1. The gods

**Ruling.**

- Every god was once a real mortal whom remembrance kept from finishing dying **[F1]**. They are called the kept.
- There are thousands. Each is bound to what keeps it: its own river, kin or craft.
- A kept one acts only on its own ground, mostly through sworn mortals, and every act spends some of the remembrance that holds it **[F2]**.
- The kept were partisans in life and remain so. As a rule they love their own and take sides.
- Only someone who truly lived can be kept. An invented name feeds nothing **[F1]**.
- Where the world came from is not known. The kept were mortals and did not see it made.

Robustness: this position beat every rival head to head.

**Author's proposals.**

- *Anchors (left by the bench).* Thousands of local gods need something a traveller can recognise. The proposal is shared custom, not a shared pantheon. First, the forms of keeping are recognisable almost anywhere, however the details differ: a name spoken at table, cut over a door, poured for at a stone. Second, strangers can swear together, each by their own kept, each witnessing the other's. Third, the ruling binds a kept one to "river, kin or craft", and a craft travels: a kept one bound to a trade or to a road is known wherever that trade or road goes. Those are the widely known kept. Founding canon names none of them; each is a later canon RFD.
- *Sworn mortals are not wizards.* What a kept one does through a sworn mortal is the kept one's act. It spends remembrance, and it stops at the edge of that kept one's ground **[F2]**. It is not magic in the sense of section 3, which spends the world. How clerics play is for a later RFD.
- *Keeping is custom, not a counter.* Nothing in play should make feeding a name a repeated task a character must perform to keep standing. RFD 0001's anti-goal 4 would fail it.
- *The origin stays open by attribution.* Accounts of the world's making exist and are written as held by whoever tells them. Establishing one as so would be cosmology, and would take a founding RFD.

### 2. Death

**Ruling.**

- The dead walk to the Lowward, a real country that people prepare for. Arriving is finishing. Nobody who dies ever lives again **[F3]**.
- Those who fail to arrive, for want of rites, names or settled debts, are the restless dead. They are common. Any people that has been long on its ground has customs for them, because it has had to.
- A defeated character is beaten, robbed, captured or left for dead.
- True death comes to a played character only past a mortal threshold that the fiction has announced and the player has knowingly crossed **[F4]**.

Robustness: this position beat every rival head to head.

**Author's proposals.**

- *What holds the dead, without a judge (tension with moral structure).* The moral ruling says nothing weighs an act and the road is the same for all. So a debt cannot hold the dead because it is deserved. The proposal: what holds a walker is what the walker cannot put down. A kept one is held at the first step by the remembrance of the living. A restless one never properly sets out, for want of what the living give every walker (rites, so that they are let go; a name, so that they know who is walking) or because of unfinished business they still carry as their own, owed by them or to them. A debt is real enough to hold the dead when the dead one holds it. Justice has nothing to do with it. An extorted debt holds as well as an honest one, a great wrong that its doer never carried holds nobody, and kindness speeds no one. A debt is settled when the dead one accepts that it is: by payment, by forgiveness, by the rite their own people use to close a tally. Anyone living can do this, for a murderer as readily as for a saint. This is not a world that enforces oaths: nothing happens to the living who break their word except what other people do about it.
- *Defeat where nobody is near (left by the bench).* "Left for dead" needs no captor and no rescuer. A character beaten in an empty place comes to later, where they fell or where they crawled, and poorer. What strips them is the place: scavengers, cold, their own flight, time. What they lost stays in the world, where it fell or wherever whatever took it went. The restless dead seldom want a stranger's death. They are held by a want of their own, and they bar, drive off or take. This differs from a respawn in that the character did not die, was not moved by any power, and the loss is real and located.
- *Stopping.* A player who stops or wanders off mid-danger has a character who is left for dead and found later. Nothing is lost by stopping that defeat would not have cost anyway (RFD 0001, "This is play").
- *How a threshold is announced.* In the fiction, in terms the character would understand, and also plainly enough that the player cannot miss it. Stepping back before crossing is always possible. No roll, script, builder or other player can carry a character across one. **[F4]** covers played characters. Other inhabitants of the world die as their stories require.
- *How much of the Lowward stays rumour (left by the bench).* Canon establishes four things: the Lowward is real, the road goes down, arriving is finishing, and nobody returns. It follows from **[F3]** that no report from it exists. The restless dead never arrived and the kept never set out. Everything else told of the Lowward (tolls, gates, what the country is like) is written as held by those who tell it. The customs of preparing for it are real customs. Whether the living can find the road is not established.

### 3. Magic

**Ruling.**

- Magic lies in places, materials and made things. Mortals find it, carry it and spend it; they do not produce it **[F5]**.
- Its laws are called the Reckoning. They are written and taught, and a correct working always does the same thing **[F6]**. The law always states its price first **[F6]**.
- Something else pays: the place, the materials, nearby living things. What is drawn is gone **[F7]**.
- A working never draws from a person unless the caster names them **[F8]**.
- Magic is rare because it lies deep and far from settled ground.

Robustness: **fragile, and the weakest of the seven.** The head-to-head results form a cycle. The winner lost three of its four pairings, each 2 to 3 (to seats 2, 3 and 4) and beat only seat 5, which it met in the final round. Seats 4 and 5 each won three pairings. A different counting rule would probably have chosen otherwise. The history ruling was argued on top of this one (the frontier moves deeper because what is drawn is gone), so re-hearing magic would reopen that as well.

**Author's proposals.**

- *Rare, yet cast daily (left by the bench).* "Rare" is said of settled ground, and it is a matter of geography and price. Settled land is thin ground. A wizard at home is a scholar with a full satchel and good reasons to keep it shut: what she carries was hauled out of the deep at risk, and a working done in the market square draws on the square. A town full of wizards is a town full of people carrying finite stores, and it is still a place where a lit lamp is remarked on. Adventurers cast often because they go where magic lies thick and spend it there.
- *What the latecomer finds (left by the bench).* A newcomer arriving late does not find lodes near the door, and never did: the ground near settlement was thin before anyone started. What lies near the door is the work of the reopening (section 6): halls recently cleared and not yet safe, restless dead to be laid, roads to scout, things corrupted or hungry that come up from below. Bound things with small stores come back down the road in trade. Mended roads carry a newcomer toward the frontier faster than the first arrivals could travel. And the history ruling puts older ground beneath every ruin: a hall whose last holders spent it stands on floors that nobody living has opened.
- *The honest cost of **[F7]**.* If the world's magic does not come back, the world has to keep growing at its far edge for there to be new ground. That depends on builders choosing to build there, and RFD 0001 forbids obliging them. If building stops, **[F7]** bites. This is listed as an open question.
- *Stores keep.* A bound thing does not leak while its bearer is away. Idling costs nothing.
- *How much of the Reckoning anyone holds.* Founding canon does not say that any school holds all of it. Peoples may teach it in different notations and to different depths. What is fixed is that no two correct teachings disagree about what a correct working does **[F6]**. The laws are known; where the lodes lie, and what old makers bound and what they paid, is not.
- *Naming a played character.* A working that names an unwilling played character as its price is an attack on that character. It is governed by whatever rules come to govern attacks between players, which this RFD does not set, and it cannot bring true death except as **[F4]** allows.

### 4. Moral structure

**Ruling.**

- Good and evil are judgments people make. No god, spell or stone weighs an act, reads a heart or judges the dead, and the road to the Lowward is the same for all **[F9]**.
- Evil is also the name of a corruption that happens to people, places and hoards. It comes by exposure, not by deed. It shows physical signs and never shows guilt **[F9]**.
- It can be caught, carried, resisted and sometimes cured at a cost. Blame for it is argued.

Robustness: **fragile.** The head-to-head results form a cycle. The winner beat seats 1 and 3 and lost to seats 2 and 5, each 2 to 3. A different counting rule could have chosen otherwise.

**Author's proposals.**

- *The debts of the dead* are answered in section 2: what holds the dead is what they carry, which is a fact about a person and not a verdict on one.
- *Does ordinary fighting expose a character (left by the bench)?* No. Exposure comes from corrupted things: a place, a hoard, a creature. Killing is a deed, and corruption does not come by deed. Fighting something corrupted is exposure in the way nursing the afflicted is. As a default for writers, exposure is by staying, carrying or keeping, not by a brief encounter, and the physical signs that the ruling requires are visible before a character commits to staying. This keeps play from becoming a round of fighting and cleansing, which RFD 0001's anti-goal 4 would fail.
- *What a clue about an old wrong can establish.* What was done, by whom, and what followed can be established like any other particular (section 6). Whether it was right cannot, because there is no such fact to find. People in the world go on arguing, and that argument is the content.
- *Where the kinless stand.* Without a judge, a person with no kin, no kept one and no sworn protector is protected only by what other people choose to do. The bench heard that objection and it stands. It is the kind of trouble the world is meant to have.

### 5. The peoples

**Ruling.**

- A people is shaped by its ground, its dead and its kept gods. Change those and the people changes: over generations, never within one life **[F10]**.
- There are dozens of peoples, mostly local. No people is established as known everywhere.
- As a rule each keeps its own lands. Mixed settlements are rare and remarked on. Children of two peoples are a rumour, told about somewhere else.
- Some peoples were shaped into predators. They hunt the others by nature and cannot be bargained with. They are never playable **[F11]**. They may be fought on sight, and the peoples who live near them do.
- Who is to blame for their making stays argued.

Robustness: **not robust.** The winner beat seats 2, 3 and 4 head to head and lost to seat 5, 2 to 3. Seat 5 in turn lost to seats 2 and 3, so no position beat every rival and a cycle exists (1 beats 3, 3 beats 5, 5 beats 1). The winner and seat 3 each won three pairings, the most of the five, and the winner beat seat 3 4 to 1.

**Author's proposals.**

- *Kin and people.* The winner spoke of hill dwarves and mountain dwarves as "the same kin made otherwise". This RFD uses **kin** for the wider likeness (dwarf, elf, human, halfling) and **people** for what a ground, its dead and its kept have made (hill dwarves). A character belongs to a people. Where the kins themselves came from is not established.
- *How players of different peoples meet (tension with "apart").* The ruling's own exceptions are fords and markets. The history ruling adds the larger one: the reopening. Mended roads, cleared halls and camps at the frontier are new ground that is no people's home yet, and everyone who goes there is away from their own. Mixed settlements remain rare in the world as a whole and are common exactly where adventurers are. A mixed company on the road is still noticed, and somebody at the hall door minds and says so.
- *A career away from home.* By **[F10]** a character remains what they are for life. Away from home they are a stranger, their kept are weak or silent **[F2]**, and their customs for the dead are not the local ones. Those are costs within the story. They are not penalties on a player for wandering.
- *Telling a predator people from any other (left by the bench).* A people enters canon only by RFD (RFD 0004, "What needs an RFD"), so the predator peoples are a short, known list, and no writer makes one by local say-so. An area that holds one posts it at its edge like any hazard (section 7), and the peoples nearby have their own warnings: barred stairs, marks at the door. A stranger of a people the character does not know is, by default, a person with reasons.
- *What a player's deed could change about one (left by the bench).* Nothing about any predator now alive **[F10]**, **[F11]**. A deed can change where they hunt: a stair closed, a door held. A find can change the argument over who made them, since what was done to their ground is a particular that can be established. And the ruling's own law says that changing a ground changes its people over generations, so a restoration begun now could matter to their descendants, though nobody alive would see it finished.

**A starting list (author's proposal).** A handful, openly incomplete. RFD 0004 says founding canon names peoples that exist and closes nothing. Each entry is a sketch; each needs its own canon RFD, written to the standard RFD 0003's worked example sets, before play leans on it. The kins named are on the accepted list in RFD 0003 or fall under its acceptance of the general model's stock; see "Open questions" for the one confirmation asked.

- **Hill dwarves.** Dwarves the hills made: low doors, a long memory for debts, kept ones who were shepherds and well-diggers.
- **Mountain dwarves.** The same kin made otherwise, by deep stone and the dead they keep in it. Hill and mountain dwarves are kin with old resentments. Each has its own account of how the resentments began, the accounts disagree, and canon does not choose between them.
- **Humans.** Several peoples, each of its own ground. No one of them is "the" human people, and human lands are not the common ground of the world.
- **Wood elves.** Elves that one old forest made. Other elven peoples are left to later writers.
- **Halflings.** A small-statured kin of the lowland river flats, in more than one people.
- **The Thirl.** A predator people **[F11]**, from the winning argument. They live in deeps that old workings drew empty. Their ground gives nothing, so it made them into things that take: stores, warmth, flesh. A Thirl is not evil. It is hungry the way a pike is hungry, and it will hunt.

### 6. The shape of history

**Ruling.**

- The past is a heap with no pattern **[F12]**. Pasts lie piled on one another, some better than now and some worse, none golden **[F12]**.
- Beyond a few generations, what the peoples hold about the past is story, and their stories disagree.
- Each ruin fell for its own reason, in its own time, and a delver should expect older ground beneath it.
- The age is going upward: roads mended, halls resettled, frontiers pushed out.
- Recovery is measured in settlement, never in magic **[F7]**. Reopening spends what it finds, so the frontier moves deeper as it goes.

Robustness: this position beat every rival head to head, and won the count outright with three first choices.

**Author's proposals.**

- *Why the kept are not reliable witnesses (tension with the gods).* Some reasons follow from the rulings and the winning arguments. A kept one was one mortal with one life's view, and a partisan. It knows its own ground and little beyond it. Every act spends remembrance **[F2]**, and the author reads that as making the kept sparing even with speech. And the deep past is, almost by definition, the part whose kept have gone unfed: a forgotten age is one whose gods have starved. One more reason is the author's own: what holds a kept one is what its keepers remember, and keepers embroider. A kept one long held knows itself partly through its keepers' telling and cannot always tell the two apart. Its account of the past is as good as its people's story, and for the same reasons.
- *Why the restless dead are not reliable witnesses (left by the bench).* A restless one is held by one unfinished thing, and that is most of what it has. It knows its post, its debt and its last days. It knows nothing after its dying. It wants something, it can lie, and it can be wrong. It was an ordinary person, who understood their own age about as well as an ordinary person understands this one: a sentry does not know why a kingdom fell. Its testimony adds an account to the heap and does not end the argument. Laying it to rest, which is the decent thing to do, also removes the witness.
- *What a find can settle for good (left by the bench).* RFD 0004 already draws the line: a definite fact about a particular thing closes nothing beyond that thing. A find settles particulars. This floor lies under that one. This door was barred from inside. This tally stops mid-column. This name was cut out with a chisel. A particular, once found, is established, and anyone whose story denies it has been shown to be wrong. That is how someone living loses an argument about the past. A find does not settle why, or the wide story, and it never settles blame **[F9]**.
- *Writing the deep past.* A broad claim about the deep past (who held a region, why an age ended) is written as held by whoever tells it. A particular may be stated as so. Each ruin has a true cause, made of things that exist in the world, which its author can state when asked, whether or not anyone in the world ever pieces it together. Neighbouring ruins may share a cause. No cause is general **[F12]**.
- *Records.* Founding canon establishes no common calendar, chronicle or count of years. Old written records exist as particular things, a tablet or a ledger, and each is one hand's account. A calendar or era is substantial under RFD 0004 and takes an RFD. One agreed across the whole world would contradict the ruling.

### 7. Tone and cosmic horror

**Ruling.**

- The usual tone is wonder: strange, generous, asking first for curiosity.
- Areas may differ widely, but only behind a posted edge that names the tone, how near the content ceiling the area goes, and the way around. Unposted ground is always default ground **[F13]**.
- Things beyond understanding exist only in the deepest, farthest places and are not the truth of the whole **[F14]**. Most lives never meet them.
- The world usually sits well below its content ceiling. Content at the ceiling is rare, signposted and avoidable **[F13]**.

Robustness: this position beat every rival head to head.

**Author's proposals.**

- *"Beyond understanding" and the rule on mysteries (tension).* The author proposes this rule on mysteries: an open question is welcome; a clue needs explanations its author can defend; and an answer is made only of things that exist in the world. "Beyond understanding" describes where mortals in the world stand, never where the author stands. A writer who places such a thing must be able to say, out of character and to a reviewer, what it does, what each clue about it would mean, and which commitments it leaves untouched. It breaks none of the fixed ground: it works no free miracle, undoes no death, and reads no heart. What stays beyond understanding is what it is and why, and canon promises no answer. Two limits follow. Such a thing is never offered as the explanation of something else: "the deep did it" is not a cause for a ruin. And each one is substantial under RFD 0004 and enters by RFD, so they stay few.
- *How the deep stays strange as the age pushes toward it (left by the bench).* Most of the deep is ordinary deep: ruins, lodes, restless dead, predators, older floors. The frontier moves through that. Where the reopening comes near a thing beyond understanding, it goes round. Reaching one is not understanding one, and settlement gains nothing from it. A hall that chooses to stand beside one is a posted area and is remarked on.
- *What the player who goes furthest earns (left by the bench).* Stated in advance, like any price: particulars nobody else has, finds that are theirs to carry out, ground that others can follow them into, and the standing that comes of having been there. Not the answer to the whole, because there is none to give **[F14]**. The dangers arrive posted **[F13]** and the mortal ones announced **[F4]**.
- *Giving a quiet horror its weight.* The default asks that cruelty be implied or briefly told. A terrible thing lands through particulars (a frieze with every face chiselled out, one by one), not through detail of suffering.

### 8. The lighter properties

No hearing was held on these. All of this section is the author's proposal.

**The ceiling of power for one character.** A character grows by what they know, what they carry, what they are owed and who remembers them. They do not become a different order of being. The rulings already point this way: magic is carried and finite, so power can be spent, lost or traded; the kept are the dead, so no living character is a god; and death is not undone. At their strongest, a character is a match for a hall, not for a country. They can decide a fight, hold a door, and with companions and preparation clear a ruin. They cannot alone defeat a settlement, a people, or a kept one on its own ground, and a prepared band of ordinary folk stays dangerous to anyone. A newcomer with the right find can matter in the same room as a veteran. A character changes the world by what they find and what gets settled behind them. Being kept after a true death is possible in principle for anyone who truly lived. It is something others do for the dead, not something a player achieves. Numbers and rules are for later RFDs, which must also keep growth from becoming a grind (RFD 0001, anti-goal 4).

**Register.** Comedy is welcome. A world whose first note is wonder has room for the absurd, the petty and the merry, and the funniest things in it should be its own people. Humour that depends on the outside world breaks it: references, catchphrases, parody of named works (which RFD 0003 would refuse in any case), a narrator winking at the reader. Not every scene wants a joke, and a writer may leave one silent. For idiom: plain present-day English, in narration and in speech. Mock-archaic speech is not required and not encouraged. A word fails when it brings the outside world in with it: slang that dates to a decade, or the vocabulary of machines and offices. The test is whether a reader thinks of our world before this one. A people may have a register of its own. Out-of-character speech follows RFD 0001's "Play and work", not this paragraph.

**The content ceiling.** The ceiling is R **[F15]**, in the sense film ratings use the letter: violence with its consequences, cruelty, horror, coarse language and adult themes may appear, told and not dwelt on. This is the author's proposal for the project owner to approve. It is not a recorded decision. The tone ruling puts the usual level well below the ceiling: violence and cruelty are usually implied or told in a line, and a fight is won or lost, not lingered over. Proposed as outside the ceiling, even behind a posted edge: sexual content beyond implication; any sexual content involving children; sexual violence shown on the page; and detailed dwelling on torture. The public repository and RFD 0003's warning to operators are further reasons for restraint.

**Declining a path.** A player or writer who does not wish to go down a path must be able to see it coming and to turn aside at no cost beyond the path itself.

- *The posted edge* **[F13]**. Before entering any area that departs from the default, a player is told its tone, how near the ceiling it goes and the way around. Declining costs only what lies behind the edge. Nothing needed for ordinary play lies only behind one.
- *The announced threshold* **[F4]**. True death is possible only past it, and stepping back is always open.
- *The price stated first* **[F6]**. A working's cost is known before it is paid, and declining to work it costs nothing.
- *Walking away.* A player may stop at any point. The character is left where they are, or left for dead, with no further penalty (RFD 0001, "This is play").
- *For writers.* The burden of posting falls on whoever wants to go darker, never on the neighbour. No writer is asked to write at the ceiling. An addition beside a posted area may be default ground and need not match it. Whether a reviewer may decline to read content behind a posted edge belongs to RFD 0001's open question on declining assigned work.

### 9. The fixed ground

RFD 0004 asks that an absolute be stated explicitly as a commitment, with why the world needs it fixed and what later writers can no longer add. These are the absolutes this RFD keeps. F1 to F14 come from the rulings; F15 is the author's. Changing any of them takes a superseding founding RFD.

**F1. The gods are kept mortals.** Every god was once a real mortal, held by remembrance. Only someone who truly lived can be kept.
*Why fixed:* it is the mechanism of the divine, and the death and peoples rulings stand on it. It is also what makes names, genealogies and defaced inscriptions matter.
*Closes:* a creator god; a god worshipped into being from nothing; a god that is an abstraction or a force; a god who was never a mortal. Powers that are not gods are not closed.

**F2. A kept one acts only on its own ground, and every act spends remembrance.**
*Why fixed:* without it some god sees and judges everywhere, and lying, bargaining and betrayal stop being mortal business. With many writers, one free miracle would bind every later scene.
*Closes:* an all-seeing or all-reaching god; divine acts that cost nothing; a god acting at large beyond what keeps it.

**F3. Nobody who dies ever lives again.** Arriving in the Lowward is finishing.
*Why fixed:* it makes death the one thing that cannot be bought back, and so gives weight to everything short of it. If it were open, any ruin's dead would be waiting for a rite.
*Closes:* resurrection, raising, and return in a new life, stated as so. The kept and the restless dead are not alive and are not closed. Peoples may believe otherwise.

**F4. True death comes to a played character only past an announced mortal threshold, knowingly crossed.**
*Why fixed:* death is permanent **[F3]**, so it must be chosen. Otherwise a character is lost to a roll, a script or someone else's whim.
*Closes:* any area, creature, trap, working or player that kills a played character who has not crossed an announced threshold; unannounced lethal ground.

**F5. Magic lies in the world, not in persons.** Nobody is born with it and nobody produces it.
*Why fixed:* it is what makes magic findable by anyone, and it keeps the two economies apart: the kept spend remembrance, wizards spend the world.
*Closes:* inborn gifts, magical bloodlines, power generated by the caster, magic granted to a person as their own.

**F6. A correct working always does the same thing, and the law states its price first.**
*Why fixed:* many writers can then write magic without contradicting one another, a trace of old magic is a clue with a defensible meaning, and no cost is a surprise.
*Closes:* wild or moody magic; a working that behaves differently for different casters; traditions whose contradictory laws are both true; hidden or after-the-fact prices.

**F7. What is drawn is gone.** The world's magic does not come back, and recovery is never measured in magic.
*Why fixed:* the frontier of section 6 depends on it, and so does the reading of a spent place as a record of what was spent there.
*Closes:* magic that regenerates; places that recover what was drawn; an age in which magic returns or increases.

**F8. A working draws from a person only if the caster names them.**
*Why fixed:* it puts the moral weight of magic inside a knowing choice, and keeps bystanders and other players from being spent by accident.
*Closes:* workings that take from people incidentally, unknowingly or at random.

**F9. Nothing weighs an act, reads a heart or judges the dead.** The road is the same for all. Corruption comes by exposure, not by deed, and its signs never show guilt.
*Why fixed:* every quarrel in the world stays a quarrel between people. One reliable detector would end all of them, and every later writer would have to agree with its readings.
*Closes:* detecting good, evil, guilt or honesty by any art; an afterlife that rewards or punishes; a divine verdict stated as fact; corruption earned by wickedness or usable as proof of it. Arts that establish physical particulars are not closed.

**F10. A people changes only over generations, never within one life.**
*Why fixed:* it is what makes a people more than an upbringing, and it is why a predator at the door tonight cannot be talked out of what it is.
*Closes:* an individual remade into another people by fostering, cure, rite or magic; a people transformed in a season.

**F11. Predator peoples hunt by nature, cannot be bargained with and are never playable.**
*Why fixed:* the world needs something that may honestly be fought without a quarrel behind it, and a playable or biddable predator would turn each such fight into a question of whether this one was different.
*Closes:* a predator-people character for a player; the tame, redeemed or treaty-keeping individual; a bargain that ends the hunting. Arguing over who made them is not closed, nor is changing their ground over generations.

**F12. No pattern, single fall or golden age stands behind the past.**
*Why fixed:* a world-wide event becomes the cheapest answer to every ruin, and every writer then bends toward it.
*Closes:* a cataclysm that explains most ruins; a known cycle of ages; an age better than this one in every respect. A place may have known better days, and a region may have had its own catastrophe.

**F13. Unposted ground is default ground.** A departure exists only behind a posted edge that names the tone, how near the ceiling the area goes, and the way around. Ceiling content is always avoidable.
*Why fixed:* the rule has to fail safe. A writer who forgets a post has then written a default room badly, not an ambush.
*Closes:* an unposted area that leaves the default tone or level; a post that is only a mood line; ceiling content with no way around it.

**F14. Things beyond understanding lie only in the deepest, farthest places and are not the truth of the whole.**
*Why fixed:* if the incomprehensible were the foundation, every local story would become a footnote to it, and curiosity would be a mistake.
*Closes:* a revelation that the world rests on something unknowable; such a thing in settled ground; such a thing offered as the cause of ordinary events.

**F15. The content ceiling is R.** *(Author's proposal, not a ruling.)*
*Why fixed:* writers, players and operators need to know the outer limit before they take part, and a posted edge has to be measured against something.
*Closes:* content beyond the ceiling anywhere, posted or not.

### 10. Softened wording

Where the bench's words carried an absolute that this RFD does not keep, the canon text above differs from them as follows.

| The bench's words | As proposed | Why not kept |
|---|---|---|
| "They love their own and take sides." | "As a rule they love their own and take sides." | A later writer may want a kept one estranged from its keepers. |
| "Where the world came from is unknown, even to the gods." | "Where the world came from is not known. The kept were mortals and did not see it made." | The second sentence follows from F1. The first is left as present fact, not as a bar on ever establishing it. |
| "every people has customs for them" | "Any people that has been long on its ground has customs for them" | Leaves room for a new or uprooted people that has none yet. |
| "none known to everyone" | "No people is established as known everywhere." | States what canon has established, and lets a people become widely known later. |
| "Each keeps its own lands" | "As a rule each keeps its own lands." | Landless and travelling peoples stay possible. |
| "Beyond a few generations there are only stories" | "Beyond a few generations, what the peoples hold about the past is story" | Particulars can be established by finds (section 6). |
| "Each ruin fell for its own reason, in its own time, and older ground lies beneath it." | "... and a delver should expect older ground beneath it." Neighbours may share a cause. | A rule for writers about generality, not a fact about every ruin. |
| "the frontier always moves deeper" | "the frontier moves deeper as it goes" | "Always" added nothing the world needs. |
| "may be fought on sight" | "may be fought on sight, and the peoples who live near them do" | A permission, with who acts on it. |

## What this leaves open

Almost everything particular. Founding canon names no place, river, hall, ruler, date or kept one, and six peoples out of dozens.

Later writers remain free to add, among much else: any number of kept ones, with their lives, grounds and quarrels; the widely known kept of roads and trades; peoples, each with its ground, its dead and its gods; customs for the dead, and what each people tells of the Lowward; workings, bound things and the notations in which the Reckoning is taught; kinds of corruption, their signs and their cures; ruins, each with its own reason and its older floors; regional calendars and chronicles; posted areas in any tone up to the ceiling; things at the far edges; and how hill and mountain dwarves came to resent each other, in as many accounts as there are tellers.

What is closed is listed in "The fixed ground" and nowhere else. Where this RFD is silent, RFD 0004's rule applies, and silence is not a prohibition.

Game rules (how defeat, casting, exposure and growth are counted) are left to later RFDs, within the commitments here.

## Alternatives

For each property, the strongest losing position and why it lost, from the judges' written opinions. The seat numbers refer to the record below.

- **The gods.** Seat 1: six named gods, each the waking shared mind of one people, working open and frequent miracles. It took two first choices and lost the final count 2 to 3. A judge who ranked it below the winner objected that an openly judging god is a referee. Both judges who ranked it first asked how one writer's miracle would not bind every later trial and oath.
- **Death.** Seat 1: anyone who falls while remembered wakes by dawn at a hearth of their own people, and raising is a known art. It took two first choices for giving one law that needs no judgment about warnings. It lost 2 to 3: other judges read the automatic return as a respawn repeated at every fall, and its own supporters asked what it offers the solitary delver whom nobody yet remembers.
- **Magic.** Seat 5: all magic is lent by the dead, the kept or older powers, on stated terms. It took two first choices and lost the final count 2 to 3, on the grounds that every casting needs a voiced lender and that a newcomer must bargain before making a light. Seat 4 (a learned trade, laws held in pieces, costing only effort) beat the winner head to head and was struck in the third round with one first choice; judges who ranked it low said a cost of fatigue asks nothing of anyone, and the judge who ranked it first still asked what is true beneath its contradicting traditions.
- **Moral structure.** Seat 3: good and evil are cosmic facts, with a stain earned by acts or caught from fouled places and a rare silver that reads it. It took two first choices and lost 2 to 3. Opposing judges called it an alignment meter by another name, and both judges who ranked it first asked which kills would stain. Seats 2 and 5, in which the world enforces oaths and debts but not goodness, each beat the winner head to head without reaching the final round.
- **The peoples.** Seat 2: the same shaping, but a familiar handful of peoples known to all and living mixed together. It took two first choices and lost 2 to 3. One opposing judge called it the stock setting with a better footnote, and a judge who ranked it first still asked why peoples sharing one ground under one god would not, by the position's own rule, be shaped alike. Seat 5 (differences inborn; enemies afflicted, blameless and in principle curable) beat the winner head to head with no first choices.
- **The shape of history.** Seat 3: unpatterned strata, but one event known everywhere by one name, and a slow decline since. It was first on one ballot and second or third on three, and it beat every seat but the winner head to head. It lost because judges expected the named event to become the answer to every empty hall, and a century of play inside a decline to wear thin.
- **Tone.** Seat 1: a wry default, no cosmic horror, content close to the ceiling. It took two first choices and lost 2 to 3. Judges who preferred the winner held that a default near the ceiling ambushes the newcomer and that one dry register would repeat in every hall. A judge who ranked it first still asked how a wry voice across hundreds of writers avoids becoming a quip over every corpse.

On the form of this RFD:

- **One author writing founding canon directly.** Not chosen: a single model asked for a world writes the world it already favours. The hearings were a way to have unfavoured positions argued in earnest. The cost is the fragility reported above.
- **Blending the best of several positions.** Not done, by rule of the hearings. A blend is a position nobody argued and nobody ranked.
- **Keeping every absolute the bench wrote.** Not done: RFD 0004 requires each to be argued, and several were flourishes.
- **Splitting into one RFD per property.** See open question 1.

## Open questions

The stub's three questions, answered as proposals:

1. **Does it split?** Proposed: not now. Each ruling bound the hearings after it, and the tension answers cross properties (the debts of the dead join death to moral structure; the latecomer's answer joins magic to history). Approved piecemeal, they would dangle. Detail then goes into canon RFDs, one per people, per widely known kept one, and so on. If the project owner wishes to hold one property back, magic is the candidate, and holding it also holds F7 and the frontier in section 6.
2. **Where are the deliberate absolutes gathered?** Proposed: in section 9 of this RFD, "The fixed ground", which is the list. A later RFD that commits a new absolute gives it its own section of that name, in the same three-part form. Whether a registry file should index them all is a question for a process RFD.
3. **What outside material needs ruling on first?** Proposed: none blocks this RFD. It uses dwarves, hill dwarves, elves, wood elves and halflings, all on the accepted list in RFD 0003, and generic furniture (wizards, restless dead, an underworld reached by a road). One confirmation is asked of the project owner: that "mountain dwarves" fall under his acceptance of the general model's stock, since the list names hill dwarves but not mountain dwarves. The invented names (the Lowward, the Reckoning, the kept, the Thirl) were made up by advocates under an instruction to borrow nothing; the author knows of no outside source for them, and reviewers are asked to check.

For the project owner:

4. The content ceiling of R **[F15]** and the list of what lies outside it.
5. The proposed rule on mysteries (section 7).
6. Whether the fragile rulings stand as counted, are re-heard, or are decided by him directly: magic first, then moral structure, then the peoples.
7. Each of the author's proposals in sections 1 to 8. They are separable from the rulings.

For reviewers and later RFDs:

8. **F7 and a growing world.** If nothing drawn comes back, new ground must keep being written at the frontier, and nobody may be obliged to write it. What happens to the commitment if building slows? The architecture and content-lifecycle RFDs (6 and 7) decide whether a drained room is drained for good in live state.
9. **Children of two peoples.** The ruling makes them a rumour. May a player's character be one, and does it matter whether the two peoples share a kin? A canon RFD could settle it.
10. **Corruption as presence.** One judge asked what keeps corruption from being mere weather. The ruling's examples (a hoard that will not be left) suggest it pulls. Whether it has anything like a will is not established.
11. **Can the living find the road to the Lowward?** Not established. If anywhere, at the far edges.
12. **Whether the dead can be laid with a lie.** Section 2 says a debt is settled when the dead one accepts that it is. Whether a false settlement holds is left to writers and customs.
13. **Attacks between players**, including a working that names a played character. Not set here.
14. **Whether a reviewer may decline content behind a posted edge.** Part of RFD 0001's open question.
15. **Whether to commit the hearing files** to this repository, so the record below can be checked against its sources.

## Record of the hearings

**The bench.** Five judges, the same in every hearing, each defined by four choices: what they come to a game for; whether they love or are bored by the conventions of the general model; whether they speak for the first hour or the hundredth day; and whether they want firm rules or room.

| Judge | Comes for | Conventions | Speaks for | Rules |
|---|---|---|---|---|
| J1 | finding things out | loves them | the first hour | room |
| J2 | other characters | bored by them | the hundredth day | room |
| J3 | building for others | bored by them | the hundredth day | firm |
| J4 | danger, loot, getting stronger | loves them | the first hour | firm |
| J5 | what is over the next hill | loves them | the hundredth day | room |

**Reading the record.** Seats are numbered as drawn. A ballot lists seats from most to least preferred. The count is an instant run-off: each round the seat with the fewest ballots is struck (ties broken by fewest first choices, then by highest seat number) until one seat holds more than half. "Head to head" gives, for each pair, how many of the five judges ranked one above the other. The winner's amended position is quoted in full.

### The gods

| Seat | Drawn values (origin, action, number, regard) | Position as amended, in brief |
|---|---|---|
| 1 | people-mind, open, pantheon, caring | Six gods, each the shared mind of one people; open miracles, in proportion to members gathered |
| **2** | ancestors, bounded, countless, caring | **Winner** |
| 3 | belief, bounded, one, indifferent | One will-less power made of belief, acting only by rite, carrier and cost |
| 4 | unproven, silent, pantheon, indifferent | Five named gods whose existence canon never confirms; all acts are mortal |
| 5 | creators, silent, countless, alien | Countless makers gone silent; met only as unexplained aftermath |

Ballots: J1 1,2,3,5,4. J2 2,1,5,4,3. J3 3,2,1,4,5. J4 1,3,2,4,5. J5 2,5,1,3,4.
Count: round 1, seat 1 two, seat 2 two, seat 3 one. Seats 5, 4 and 3 struck in turn. Final: seat 2 over seat 1, 3 to 2.
Head to head: seat 2 beat 1 (3-2), 3 (3-2), 4 (5-0), 5 (5-0). Beats every rival.

> Every god was once a real mortal whom remembrance kept from finishing dying. There are thousands, each bound to its own river, kin or craft. They act only on their own ground, mostly through sworn mortals, and every act spends the remembrance that holds them. They love their own and take sides. Only someone who truly lived can be kept, so invented names feed nothing. Where the world came from is unknown, even to the gods.

### Death

| Seat | Drawn values (after, undoing, restless, defeat) | Position as amended, in brief |
|---|---|---|
| 1 | return, service, rare, law | The remembered wake at a hearth by dawn; raising is a known art; the finished return in new lives |
| 2 | ending, never, rare, final | Death ends the person; no undoing; marked danger, real and final death |
| 3 | lingering, narrow, common, law | The dead linger and thin; undone only soon after, for a true memory given up |
| **4** | place, never, common, struck-down | **Winner** |
| 5 | unknown, narrow, none, final | Nobody knows what finishing is; the dead do not walk; death at signalled thresholds |

Ballots: J1 4,2,5,1,3. J2 3,4,2,1,5. J3 1,5,2,4,3. J4 1,4,3,2,5. J5 4,3,2,1,5.
Count: round 1, seat 1 two, seat 3 one, seat 4 two. Seats 5, 2 and 3 struck in turn. Final: seat 4 over seat 1, 3 to 2.
Head to head: seat 4 beat 1 (3-2), 2 (4-1), 3 (4-1), 5 (4-1). Beats every rival.

> The dead walk to the Lowward, a real country people prepare for; arriving is finishing, and nobody who dies ever lives again. Those who fail to arrive, for want of rites, names or settled debts, are the restless dead: common, and every people has customs for them. A defeated character is beaten, robbed, captured or left for dead. True death comes only past a mortal threshold the fiction has announced and the player has knowingly crossed.

### Magic

| Seat | Drawn values (source, prevalence, law, cost) | Position as amended, in brief |
|---|---|---|
| **1** | world, rare, strict, others | **Winner** |
| 2 | gift, everyday, wild, effort | An inborn knack, common in daily life, no reliable law, costing only effort |
| 3 | craft, hidden, wild, others | A learnable craft with no reliable laws; places pay and recover; workers keep quiet |
| 4 | craft, rare, obscure, effort | A learned trade; real laws held in pieces by contradicting traditions; costs effort only |
| 5 | lent, hidden, obscure, self | Every working a loan from the dead, the kept or older powers, repaid from oneself |

Ballots: J1 4,3,2,1,5. J2 5,4,2,3,1. J3 1,5,3,4,2. J4 1,4,2,3,5. J5 5,3,2,4,1.
Count: round 1, seat 1 two, seat 4 one, seat 5 two. Seats 3, 2 and 4 struck in turn. Final: seat 1 over seat 5, 3 to 2.
Head to head: seat 1 beat 5 (3-2) and lost to 2, 3 and 4 (each 2-3). Wins by pairing: seat 1 one, seat 2 one, seat 3 two, seat 4 three, seat 5 three. No seat beats every rival. A cycle; the ruling depends on the counting rule.

> Magic lies in places, materials and made things; mortals only find, carry and spend it. Its laws, the Reckoning, are written and taught, and a correct working always does the same thing. Something else pays: the place, the materials, nearby living things; what is drawn is gone. Magic is rare because it lies deep and far from settled ground. A working never draws from a person unless the caster names them; the law always states its price first.

### Moral structure

| Seat | Drawn values (ground, detection, judged, villainy) | Position as amended, in brief |
|---|---|---|
| 1 | cosmic, detectable, unjudged, reasons | Good and evil are real and a rare instrument reads them; nothing with a mind is simply evil |
| 2 | law, hidden, judged, monsters | The world enforces oaths and debts; the road lengthens with what is unpaid; mindless takers arise from abandoned debt |
| 3 | cosmic, detectable, judged, taint | A stain earned or caught, read by a rare silver; the dead weighed by it |
| **4** | judgment, hidden, unjudged, taint | **Winner** |
| 5 | law, hidden, unjudged, reasons | The world enforces spoken oaths only; the dead are not judged; nothing with a mind is simply evil |

Ballots: J1 3,1,2,5,4. J2 4,5,2,3,1. J3 5,2,4,1,3. J4 3,2,1,5,4. J5 4,3,2,1,5.
Count: round 1, seat 3 two, seat 4 two, seat 5 one. Seats 2, 1 and 5 struck in turn. Final: seat 4 over seat 3, 3 to 2.
Head to head: seat 4 beat 1 (3-2) and 3 (3-2) and lost to 2 (2-3) and 5 (2-3). Wins by pairing: seat 1 one, seat 2 three, seat 3 three, seat 4 two, seat 5 one. No seat beats every rival. A cycle; the ruling depends on the counting rule.

> Good and evil are judgments people make; no god, spell or stone weighs an act, reads a heart or judges the dead, and the road to the Lowward is the same for all. Evil is a corruption that happens to people, places and hoards by exposure, not by deed. It shows physical signs, never guilt. It can be caught, carried, resisted and sometimes cured at a cost, and blame for it is argued.

### The peoples

| Seat | Drawn values (difference, enmity, number, mixing) | Position as amended, in brief |
|---|---|---|
| **1** | shaped, born, many, apart | **Winner** |
| 2 | shaped, born, few, mixed | Shaped, with predators, but a familiar handful known to all and living together |
| 3 | cultural, history, many, mixed | Bodies differ, minds do not; no born enemy; dozens of peoples in shared towns |
| 4 | cultural, history, human, apart | Custom is taught; no born enemy; humans fill most of the world |
| 5 | innate, stricken, few, mixed | A familiar handful differing from birth; enemies by a blameless, liftable affliction |

Ballots: J1 2,5,1,4,3. J2 3,5,1,4,2. J3 1,3,4,2,5. J4 2,5,1,4,3. J5 1,3,2,5,4.
Count: round 1, seat 1 two, seat 2 two, seat 3 one. Seats 5, 4 and 3 struck in turn. Final: seat 1 over seat 2, 3 to 2.
Head to head: seat 1 beat 2 (3-2), 3 (4-1) and 4 (5-0) and lost to 5 (2-3). Seat 5 lost to 2 (1-4) and 3 (2-3). Wins by pairing: seat 1 three, seat 2 two, seat 3 three, seat 4 none, seat 5 two. No seat beats every rival.

> Peoples are shaped by ground, dead and kept gods; change those and, over generations, never within one life, the people changes. There are dozens, mostly local, none known to everyone. Each keeps its own lands; mixed settlements are rare and remarked on, mixed children a rumour. Some peoples were shaped into predators: they hunt the others by nature, cannot be bargained with, are never playable, and may be fought on sight. Who is to blame for their making stays argued.

### The shape of history

| Seat | Drawn values (shape, record, unity, direction) | Position as amended, in brief |
|---|---|---|
| **1** | layers, legend, many, recovering | **Winner** |
| 2 | cycles, chronicled, one, failing | A known wheel of chronicled ages; one dated fall behind most ruins; decline |
| 3 | layers, legend, one, failing | Unpatterned strata; one event known everywhere by name; decline |
| 4 | young, chronicled, many, holding | A young world of some six hundred recorded years; few, recent ruins |
| 5 | decline, legend, one, holding | A greater age ended by one event; since then nothing mends and nothing fails |

Ballots: J1 3,5,2,1,4. J2 1,3,4,5,2. J3 1,4,2,3,5. J4 2,5,3,1,4. J5 1,3,5,2,4.
Count: round 1, seat 1 three, seat 2 one, seat 3 one. Seat 1 wins outright, 3 of 5.
Head to head: seat 1 beat 2 (3-2), 3 (3-2), 4 (5-0), 5 (3-2). Beats every rival.

> The past is a heap with no pattern. Pasts lie piled on one another, some better than now and some worse, none golden. Beyond a few generations there are only stories, and peoples disagree. Each ruin fell for its own reason, in its own time, and older ground lies beneath it. The age is going upward: roads mended, halls resettled, frontiers pushed out. Recovery is measured in settlement, never in magic. Reopening spends what it finds, so the frontier always moves deeper.

### Tone and cosmic horror

| Seat | Drawn values (tone, variance, horror, level) | Position as amended, in brief |
|---|---|---|
| 1 | wry, regional, absent, plain | A wry default; any tone behind a declared edge; nothing unknowable; close to the ceiling |
| 2 | grim, uniform, edges, plain | Grim everywhere, close to the ceiling; the incomprehensible only at the far edges |
| **3** | wonder, regional, edges, restrained | **Winner** |
| 4 | grim, regional, absent, restrained | A grim default; any tone behind a stated edge; nothing unknowable; well below the ceiling |
| 5 | earnest, uniform, central, restrained | Earnest adventure in one register; something no mortal understands beneath everything |

Ballots: J1 4,3,1,2,5. J2 1,3,4,5,2. J3 1,4,2,3,5. J4 5,3,1,4,2. J5 3,1,4,5,2.
Count: round 1, seat 1 two, seats 3, 4 and 5 one each, seat 2 none. Seat 2 struck. Round 2, a three-way tie for last among seats 3, 4 and 5, broken by seat number: seat 5 struck. Round 3, seat 1 two, seat 3 two, seat 4 one; seat 4 struck. Final: seat 3 over seat 1, 3 to 2.
Head to head: seat 3 beat 1 (3-2), 2 (4-1), 4 (3-2), 5 (4-1). Beats every rival, so the tie-break did not decide the outcome.

> The usual tone is wonder: strange, generous, asking first for curiosity. Areas may differ widely, but only behind a posted edge that names the tone, how near the ceiling it goes, and the way around; unposted ground is always default. Things beyond understanding exist only in the deepest, farthest places, are not the truth of the whole, and most lives never meet them. The world sits well below R; ceiling content is rare, signposted and avoidable.
