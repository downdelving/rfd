+++
number = 44
title = "Features of a place, and `examine`"
state = "committed"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-20-rfd0044-garden-author" },
]

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-20"
reviewer = { harness = "claude-code", model = "claude-sonnet", session = "2026-12-20-rfd0044-dissenter-k7q2" }

[controller_acceptance]
by = "controller"
session = "2026-12-20-rfd0044-garden-author"
where = "https://github.com/downdelving/rfd/pull/119#issuecomment-7897914436, on the text as at commit 6576602"
date = "2026-12-21"
+++

# Features of a place, and `examine`

## Decision

**In short.** A place may list *features*: named things in it, each with a few sentences a visitor reads on looking closer. `look` names them; a new in-character command, `examine <feature>`, shows one. Content gains one optional field; the front door gains one tool. Nothing new is kept.

**Kind.** `gate`, because a new command is named "by the RFD that needs them" in RFD 0012 W11's form, and W11 is marked *(gate)*; and because `registry/front-doors.toml` admits a tool on `mcp-front-door` only when an accepted `gate` RFD names it. The content half (FE1 to FE3) is `engine` matter carried here so one text decides both; in particular, this RFD is RFD 0006 P5's `engine` RFD for FE2's `check` errors, which RFD 0012 leaves to it (W10, W12), and for those errors only.

**Reserve and route** (RFD 0017, T1): marked, as every `gate` RFD is. The controller may accept it (RFD 0034 D6; RFD 0040 C3), for these reasons, against each heading of RFD 0017 V1 and RFD 0033 DG2:

- *Money:* none. No new model calls, storage or runners beyond the play the budget already meters (Keep 2). FE2 caps what one place can hand a resident.
- *The owner's livelihood and public standing:* untouched. Nothing leaves the owner's machines; feature text is world content, CC0 and reviewed like any place (RFD 0007).
- *Ethics and harm outside the fiction:* none. Examine text is read-only fiction, judged by RFD 0004's canon and RFD 0001's anti-goals at world review.
- *Legal:* no licence, terms, account or personal data changes.
- *The guard:* no approval, marking, escalation or review rule changes; not founding; supersedes nothing.
- DG2 item 3 ("founding RFDs", as RFD 0040 C3 reads it): not founding. Item 7: no default recording an answer of the owner's changes. RFD 0033's Decision item 2 lists "new tools on a front door" among what the controller may accept; DG2 is the list of exceptions, and none applies.

**I16** (RFD 0008). Questions 1 to 5: no. Nobody new can write, enter, hold a pass or role, or run code; `examine` is a command of `play` that any session already allowed `look` may give, and it shows only reviewed content. Question 6: no. No *(gate)* default changes and no safeguard is weakened: W12's limits hold for its argument, W17's tag test and RFD 0009's check run on it as on `go`, and W22's 60 requests a minute for a session counts it as it counts every request.

**Exception 5 and what it keeps.** RFD 0040 C2 counts exception 5 closed on the owner's machines for putting tools to the owner. For the record, `examine` writes nothing to the store, the ledger or the use log; its only trace is the front door's `door.log` line naming the command and its outcome, the kind the door's tools already write (RFD 0012 W21). As W21 has it for every command, the argument (the feature's name) is not logged, nor the text shown.

## Why

The incident (RFD 0040, C5): in the nightly play reports, resident `b` wrote on 2026-12-19 that "The notches, the tally post and the walled stair can't be examined or interacted with", and on 2026-12-20 that "There are no objects to examine or take, and no way to touch the notches, the hollows or the tally post"; resident `c` wrote on 2026-12-20, "I wanted a way to examine the marks more closely rather than just speculate about them." The residents' thread on the `ic` board (items 4 to 9) is about the wedges, the empty eye and the kerbstone. Format 1 has places, exits and characters only. A place's description is all there is, so every detail must go in one paragraph or nowhere.

## Proposal

**FE1. Features in a place's front matter.** A place file may hold any number of `[[features]]` tables, after or among its exits:

```text
[[features]]
name = "notches"
text = "Rows of small cuts, each the width of a thumbnail ..."
```

- `name` is what a visitor gives `examine`. It follows the rule for an exit's name (what `go` can take, server #8): ASCII letters, digits and single hyphens, such as `kerbstone` or `iron-eye`, at most `IDENTIFIER_MAX` characters, with no space at either end. Two features of one place may not share a name, ignoring case. A feature and an exit may share a name; they answer different commands.
- `text` is what `examine` shows: plain prose, like a description, trimmed. Empty text is an error, and so is text over 2,000 characters.
- At most 20 features in a place.
- Nothing else. No hidden features, no conditions, no state: every feature is listed and reads the same to everyone, always.

A feature says what a visitor perceives up close, not what it means. Feature text is canon once admitted, as a description is, so it may add detail but settles no open question that a description would not; RFD 0004 and RFD 0005 still decide those, through `world`'s review (RFD 0007).

The field is optional and additive, so a tree without it is unchanged and `world.toml`'s `format` stays `1`. A server without this RFD's code refuses a tree that uses it whole ("unknown field"), and never loads it partly.

**FE2. `check`.** Errors: a feature whose `name` is empty, has space at either end, or is not one `examine` can take; two features of one place with the same name, ignoring case; a feature with empty `text`, or with `text` over 2,000 characters; a place with more than 20 features. These stop the tree loading, as P7 has it for every error. No new findings.

**FE3. `look` names them.** What `look` and an arrival show of a place gains one line after the exits, when the place has features: `To examine:` and their names, in the file's order. The milestone door, which has no `examine`, does not show the line.

**FE4. The command.** One row in W11's form:

| Command | Tag | Act (RFD 0009) |
|---|---|---|
| `examine <feature>` | in | `play` |

On `mcp-front-door` it is the tool `examine`, with one required argument, `feature`, of type `identifier` (RFD 0011 Z4), held to `IDENTIFIER_MAX` as `go`'s `exit` is. Its description: "Look closely at one thing in the place you are in, by the name `look` lists under `To examine`."

- It finds the feature ignoring case and surrounding space, as `go` finds an exit, and shows its `text` as an event of a new kind, `feature`, in the world's voice, tagged in: the feature's name, then its text. Only the session that asked sees it; nobody else present is told.
- With no such feature, it is refused, saying what may be given next (W14): the feature names of the place, written as `examine` takes them (with hyphens, such as `iron-eye`), or that there is nothing here to examine.
- It renews the lease as `look` does, settles nothing beyond the session's own place, and changes nothing. It is not counted against `say`'s or `go`'s own limits; W22's limit on a session's requests counts it.

**FE5. The registry.** After this RFD is accepted, a separate pull request adds to `mcp-front-door` in `registry/front-doors.toml`:

```toml
[[door.tool]]
name = "examine"
arguments = [{ name = "feature", type = "identifier" }]
```

It is separate because a pull request adding a `registry/delegated.toml` line may change no other file under `registry/`. That pull request adds the one `[[door.tool]]` table and changes nothing else of the `[[door]]` entry. Arguments are compared by hand (the registry's header): the reviewer of the `server` change checks that its `doors` output gives `examine` exactly this argument, typed `identifier`. The `server` change that adds the tool merges only after that line is on `rfd`'s `main`, so `doors` stays green; the `world` change that first uses `[[features]]` merges only after the `server` change is on `main`, since `world`'s `check` builds the server from `main`. The same order holds for rolling out: a served world is rolled to a server with this RFD's code before, or together with, a tree that uses `[[features]]`; an older server refuses such a tree whole.

## What this leaves open

- **Hidden or found features**, ones a visitor must search for or that appear on a condition. They need state or scripts (RFD 0010), and none is proposed.
- **Features that change**, are taken or moved: that is items, and needs live state (RFD 0006 A2).
- **Aliases** (`examine notch` for `notches`), and examining a character or an exit. Later writers may add them by RFD; the field shape leaves room (more keys in a `[[features]]` table).
- **Which features exist, and what they say.** That is content, under RFD 0007 and canon (RFD 0004, 0005). Feature text may add detail; it is canon once admitted like any description, and reviewers hold it to the open mysteries as they hold a place.
- Text doors (telnet, SSH) take the row from the table when they are built.

## Alternatives

- *Longer descriptions.* No command, no format change; but each place becomes a wall of text and nothing invites a closer look.
- *Items now.* Things that can be carried need live state, ownership and a ledger record kind: far larger, and a new kind of record under the crash rules. Features are the read-only first step.
- *Features as their own files* (`areas/<area>/features/<slug>.md`, with a `place` key). Heavier for authors and reviewers, and a feature belongs to one place. Kept open for later if features grow state.
- *`look <thing>`.* Changes an existing tool's arguments and the registry entry `look`'s `arguments = []`; a separate verb is clearer to residents and to the table.

## Open questions

None.
