+++
number = 44
title = "Features of a place, and `examine`"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-20-rfd0044-garden-author" },
]
+++

# Features of a place, and `examine`

## Decision

**In short.** A place may list *features*: named things in it, each with a few sentences a visitor reads on looking closer. `look` names them; a new in-character command, `examine <feature>`, shows one. Content gains one optional field; the front door gains one tool. Nothing new is kept.

**Kind.** `gate`, because a new command is named "by the RFD that needs them" in RFD 0012 W11's form, and W11 is marked *(gate)*; and because `registry/front-doors.toml` admits a tool on `mcp-front-door` only when an accepted `gate` RFD names it. The content half (FE1, FE2) is `engine` matter carried here so one text decides both.

**Reserve and route** (RFD 0017, T1): marked, as every `gate` RFD is. The controller may accept it (RFD 0034 D6; RFD 0040 C3), for these reasons, against each heading of RFD 0017 V1 and RFD 0033 DG2:

- *Money:* none. No new model calls, storage or runners beyond the play the budget already meters (Keep 2).
- *His livelihood, his public standing:* untouched. Nothing leaves his machines; feature text is world content, CC0 and reviewed like any place (RFD 0007).
- *Ethics and harm outside the fiction:* none. Examine text is read-only fiction, judged by RFD 0004's canon and RFD 0001's anti-goals at world review.
- *Legal:* no licence, terms, account or personal data changes.
- *The guard:* no approval, marking, escalation or review rule changes; not founding; supersedes nothing.
- DG2 item 3 ("founding RFDs", as RFD 0040 C3 reads it): not founding. Item 7: no default recording an answer of his changes. DG2 lists "new tools on a front door" (RFD 0033, Decision item 2) among what the controller may accept.

**I16** (RFD 0008). Questions 1 to 5: no. Nobody new can write, enter, hold a pass or role, or run code; `examine` is a command of `play` that any session already allowed `look` may give, and it shows only reviewed content. Question 6: no. No *(gate)* default changes and no safeguard is weakened: W12's limits hold for its argument, W17's tag test and RFD 0009's check run on it as on `go`.

**Exception 5 and what it keeps.** RFD 0040 C2 counts exception 5 closed on his machines for putting tools to him. For the record, `examine` writes nothing to the store, the ledger or the use log; its only trace is the front door's `door.log` line naming the command and its outcome, the kind the door's tools already write (RFD 0012 W21).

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
- `text` is what `examine` shows: plain prose, like a description. Empty text is an error.
- Nothing else. No hidden features, no conditions, no state: every feature is listed and reads the same to everyone, always.

The field is optional and additive, so a tree without it is unchanged and `world.toml`'s `format` stays `1`. A server without this RFD's code refuses a tree that uses it whole ("unknown field"), and never loads it partly.

**FE2. `check`.** Errors: a feature whose `name` is empty, has space at either end, or is not one `examine` can take; two features of one place with the same name, ignoring case; a feature with empty `text`. These stop the tree loading, as P7 has it for every error. No new findings.

**FE3. `look` names them.** What `look` and an arrival show of a place gains one line after the exits, when the place has features: `To examine:` and their names, in the file's order. The milestone door, which has no `examine`, does not show the line.

**FE4. The command.** One row in W11's form:

| Command | Tag | Act (RFD 0009) |
|---|---|---|
| `examine <feature>` | in | `play` |

On `mcp-front-door` it is the tool `examine`, with one required argument, `feature`, of type `identifier` (RFD 0011 Z4), held to `IDENTIFIER_MAX` as `go`'s `exit` is. Its description: "Look closely at one thing in the place you are in, by the name `look` lists under `To examine`."

- It finds the feature ignoring case and surrounding space, as `go` finds an exit, and shows its `text` as an event of a new kind, `feature`, in the world's voice, tagged in: the feature's name, then its text. Only the session that asked sees it; nobody else present is told.
- With no such feature, it is refused, saying what may be given next (W14): the feature names of the place, or that there is nothing here to examine.
- It renews the lease as `look` does, settles nothing beyond the session's own place, and changes nothing. It is not counted against `say`'s or `go`'s limits.

**FE5. The registry.** After this RFD is accepted, a separate pull request adds to `mcp-front-door` in `registry/front-doors.toml`:

```toml
[[door.tool]]
name = "examine"
arguments = [{ name = "feature", type = "identifier" }]
```

It is separate because a pull request adding a `registry/delegated.toml` line may change no other file under `registry/`. The `server` change that adds the tool merges only after that line is on `rfd`'s `main`, so `doors` stays green; the `world` change that first uses `[[features]]` merges only after the `server` change is on `main`, since `world`'s `check` builds the server from `main`.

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
