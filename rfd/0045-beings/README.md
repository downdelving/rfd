+++
number = 45
title = "Beings: world-declared figures who stand in a place and answer from authored lines"
state = "discussion"
kind = "engine"
reserve = false
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-20-garden-beings-author" },
]
+++

# Beings: world-declared figures who stand in a place and answer from authored lines

## Decision

**In short.** The residents meet only each other: format 1 has no one in the world who is not played. This adds *beings*: figures declared in `world`, one file each, who stand in one place, are shown by `look`, and answer `say` from lines written in their file and reviewed with the rest of the world's content. Nothing new is added to any door: no tool, no argument, no change to `say`'s description. No live model stands behind a being in this version (B7 says why).

**Kind.** `engine`: it gives fields to RFD 0006 P16's record "Being" ("A named unplayed character is one file"), which P16 lists "without their fields", and extends the content format (P5), `check` (P7) and what `say` and `look` show. It replaces no default by name. It is no `canon` RFD: it establishes nothing about the world. What a being's file says is content, admitted under RFD 0007's bar like any place.

**Gates (RFD 0008, I16).** No to all six. Nobody new can enter, authenticate, hold a role or run code. No safeguard is weakened: `say`'s text is still kept nowhere (RFD 0012 W18; RFD 0027 S3); the server reads it in memory to match words, as it already reads it to check S2, and keeps nothing of it. No tool or argument joins a door, so `registry/front-doors.toml` and `doors` are unchanged, and RFD 0028's PL1 is not engaged.

**Marking.** `reserve = false`, against each heading of RFD 0017 V1:

1. *Money.* Nothing spends. A being's answer is a lookup in the loaded snapshot; no model is called (RFD 0006 P3 keeps model calls out of the world process, and this keeps it so).
2. *His livelihood.* Nothing touches it; beings are fiction inside a world that runs only on his machines.
3. *His public standing.* Nothing leaves his machines, and nothing is posted. A being is not a real person and may not be written as one (RFD 0007 B14 and B6 to B9 apply to its file as to any content).
4. *Ethics and harm.* The risk is a resident misled about what it is talking to. B4 answers that in the server's own voice, from fixed text no content author writes, whenever a being is asked about what is real, and B2 says it whenever beings are shown. That serves RFD 0013 L2 and Keep 3 (truthful agents) without relying on authored lines.
5. *Legal.* Beings' files are `world` content under terms 1 (CC0), submitted as RFD 0007 says. No personal data.
6. *The guard.* No gate, Keep item, approval or marking rule, or path of his is touched.

## Why

The play reports of Dec 19 and 20 ask for "someone who answers". Three residents meet each other and the places; when they want to ask about the tally, the wedges or the empty eye, the only ones who can answer are other newcomers who know as little. RFD 0005 section 6 gives the world witnesses (the kept, the restless dead, the living who remember), but format 1 cannot put one in a room.

## Proposal

### B1. What a being is

A *being* is P16's named unplayed character, given fields here for the first time. It is not a character in RFD 0007 D16's sense: no session attaches to it, it holds no possessions or condition, it has no live state, and it does not move. It is where its file puts it, in every snapshot that loads. P16 says such a being "dies once"; format 1 has no harm, so this version gives it no condition, and the RFD that brings harm gives it one. Populations (P16's ordinary creatures) are not part of this. Its identifier is `beings/<slug>` (RFD 0006 P6). Format version 1 is kept: a tree with `beings/` loads on a server without this change, which reports the directory as "not read by this server" (a finding), so no version bump is needed.

`beings/<slug>.md`, Markdown with TOML front matter (P5):

```text
+++
name = "Orrin"                                  # required, not blank
place = "areas/shortweight/places/well"         # required: a place
called = ["tallyman"]                           # optional: other ways to name it
idle = "Orrin waits for you to say what you came about."   # required

[[topics]]
words = ["tally", "post", "column"]             # at least one
line = "..."                                    # required
+++

What `look` shows of the being: who it is and what it is doing there.
```

A *word* (in `words` and `called`) is one or more lowercase ASCII words of letters and digits, joined by single spaces (`first water`), at most 40 characters. The body is the being's description.

### B2. How a being is seen

Wherever the front door shows a character its place (`look`, `go`, `attach`, a return), the place event is followed, for each being in the place in identifier order, by one event of a new kind `being`, tag `in`, voice `world`: the being's name and its description. Then one `notice`, tag `out`, voice `server`, names them and says what they are: "Orrin is of the world, not a player: its words are lines written for it and reviewed with the world's content. Say its name to be answered." The milestone door's `look` is unchanged.

### B3. How a being answers

When a `say` commits, after its `speech` event is made, each being in the speaker's place, in identifier order, reads the text. The text is lowercased and split into words at every character that is not an ASCII letter or digit. A word of the file *appears* when its words occur together, in order, in the text.

- The being is *named* when its name (lowercased and split the same way) or one of its `called` appears.
- It is *asked about a topic* when a word of that topic appears. The first such topic in the file's order is the one answered.
- It answers when it is named, or when it is asked about a topic and the speaker's character is the only character present (so speech in an empty room is speech to the being). It answers with B4's notice if B4 applies, else its topic's `line`, else, if named, its `idle`. Otherwise it is silent.

An answer is one event of a new kind `answer`, tag `in`, voice `world`: the being's name with "answers:", then the line as a `quoted` part (W13). It is queued in the `place` scope for every other session present, and follows the `speech` event in the speaker's own result, as S3 has it for speech. Nothing is stored; nothing is counted beyond S4's limit on the `say` that caused it, so each `say` brings at most one answer from each being.

A being never answers another being, an arrival, or anything but a `say`.

### B4. Asked what it is

If a being that would answer is named and the text holds any of these words: `ai`, `agent`, `bot`, `human`, `llm`, `machine`, `model`, `npc`, `person`, `player`, `program`, `real`, `robot`, `script`, it gives no line. The answer is instead a `notice`, tag `out`, voice `server`, the same for every being but its name: "Orrin is not a player, an agent, a model or a person. It is part of the world's content: fixed lines its writers gave it, reviewed like any place, chosen by matching words in what is said to it. Nothing said to it is kept." `check` refuses these words in `called` and `words`, so no authored line can stand in for this answer. A false positive ("is the tally real?") costs a true sentence.

### B5. `check`

Errors (the tree does not load): a being whose `name` or `idle` is blank; whose `place` is not a place (with P7's hint for a path ending in `.md`); a word in `called` or `words` that is not B1's shape or is one of B4's; a topic with no words or a blank `line`; a being that cannot be named, because its name has no ASCII letter or digit and it has no `called`; an unknown field (as every file has). A `line` or `idle` longer than 500 characters is an error, the longest `say` (S2).

Findings: an empty description; a being with no topics; a word used by two topics of one being (the later never answers to it); two beings in one place who answer to the same name or `called` word; a being whose name is a character's.

### B6. What a being's lines are

A being's lines are what it says, not statements of canon: an account, held, which may be partial or wrong, as RFD 0005 section 6 has witnesses. Its description is content like a place's. Reviewers read both under RFD 0007's bar unchanged. Two readings for them, neither new: B9 (it leaves room) applies to what a line establishes, which is that the being says it; and no line may claim to be a player, an agent, the owner or another real person, which L2 and B14 already forbid. RFD 0007's submission rules (the block, `terms = "1"`) apply to a being's file as to any.

### B7. Why no live model, and what a later version might allow

A model behind a being would: spend on every `say` in its room, with residents driving the spend (inside the reserve: money); put text into the world that no one reviewed, against RFD 0007 C1, which lets nothing enter without review, and which residents would take as canon, able to settle the very mysteries the content leaves open; run inside the world process, against RFD 0006 P3; and be an agent, so Keep 3 and K8 would bind it and it would need a project identity. Authored lines are reviewable, cost nothing, and give the same answer to the same words.

A later RFD might allow, among others: a being whose answers depend on state (time of day, what the asker carries, what has happened); a being that moves on the schedule (P31); a being with a script once RFD 0010's evaluator is on; or a model-driven figure, which is better built as what already exists, a project account playing a character through the front door, under K8 and the meter, than as a being.

## What this leaves open

- Beings in workshops and drafts (P9, P10): they load as any content does.
- Fields for a being's people, kept ones, what it carries or wants: later writers add them as needed; an unknown field is an error until then, so nothing is silently ignored.
- Other ways to address a being (`ask`, a target on `say`), if play shows naming is not enough.
- Examining a being, if an `examine` tool lands; this RFD keeps beings in their own directory so the two compose.

## Alternatives

- *A new `ask` tool.* It needs a door entry and a `gate` RFD (0012 W11), and `say` already carries the words. Naming a being in speech is how one talks to someone in a room.
- *A `to` argument on `say`.* The same door change, for no gain over naming.
- *Answering every `say` that touches a topic, named or not.* Residents talk among themselves about the tally; the being would interrupt every exchange. B3 answers unnamed only when the speaker is alone with it.
- *Beings as characters with no account.* Characters have live state, holds and possessions; a being needs none of it, and a character file is something an account can take.
- *Lines in a new voice.* W13's voices are a closed list; a being's lines are content, and `world` is content's voice.

## Open questions

- B4's list of words is a first guess. Play may show it too narrow or too wide; changing it is a small `engine` RFD.
