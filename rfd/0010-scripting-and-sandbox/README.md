+++
number = 10
title = "Scripting language and sandbox"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-05-scripting-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-05-scripting-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-05-scripting-dissenter" }

[human_approval]
by = "ndouglas"
where = "Working session, 2026-12-06 (UTC). Asked 'Do you approve it?' of RFD 0010, with S1 to S5 summarised, the choice between the project's own interpreter and Luau's machine behind a boundary put to him with the proposal recommended, and told that O1, O3 and O4 would stand as drafted, the project owner replied 'Ooh, interesting. Approved.' Text approved as at commit 54da47e. Recorded whole in docs/2026-12-04-owner-record.md, 'Approval of RFD 0010'."
date = "2026-12-06"
+++

# Scripting language and sandbox

## Decision

**This RFD runs no script and opens no gate.** RFD 0008's fact 5 stands on every server that is not a test instance: "No code supplied by a resident runs". Only an accepted RFD of kind `gate`, under RFD 0008's G2, replaces it. This RFD chooses the language and designs the sandbox, to be built and attacked in a test instance, so that gate 5's RFD has something exact to cite.

If accepted, it fixes five things (S1 to S5) and adopts the rest as defaults (X1 to X20), replaceable within stated limits. The language is one of the defaults (X1): a subset of Luau, run by an interpreter the project writes in safe Rust. The first draft chose Luau's own virtual machine (section 1).

**What it changes in accepted RFDs: one thing.** Clauses B17 to B20 join RFD 0007's bar (D8), for a change that touches a script, a hook or script state. RFD 0007 hands this over by number: "the bar's clauses for scripts (RFD 0010)" ("What this leaves open"). It answers what 0006 P1, P18, P31 and section 8 leave to it, and changes none of them. X15 lets script state take only the rule `never` of 0006 P13's three; that narrows nothing in force, and takes effect only with X4. X4 and X5 (the file format and `check`) are proposals to the `engine` RFD that 0006 P5 asks for, and are not in force until that RFD records them. RFD 0007's C1 to C5 and D12, RFD 0006's A1 to A6 and RFD 0005's fixed rules are untouched.

**Kind.** It stays `founding` (design section 11). It is not `gate`: it replaces neither a gate's fact nor a *(gate)* default of RFD 0008.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0008, the [owner record](../../docs/2026-12-04-owner-record.md), `server`, and section 1's citations. No approval is recorded.

## Why

The world is to be built from inside, with "real scripting of object behaviour" (design section 2), on hardware with "inconsistent human monitoring" (section 3).

## How to read this

**Settled** marks what is already fixed, with its source. This RFD quotes the project owner nowhere, and nothing here is his.

**Settled, and not decided again:**

- "Scripting language and sandbox are decided by RFD with a security review, before any script runs. Requirement: scripts get nothing by default, are metered, have no network, files or clock, and touch the world only through handles they were given, so that RBAC reduces to which handles a role receives" (design section 5, a call).
- Scripts are content, CC0 (design section 5; RFD 0003, Decision), admitted only by a reviewed pull request on `world` (0007 C1).
- One loop applies every change, one command at a time (0006 A1). "Each command happens entirely or not at all" (0006 P1).
- No code supplied by a resident runs until fact 5 is replaced under G2, by its own `gate` RFD, with an adversarial review of the mechanism itself, the project owner's recorded approval and a tested way back (RFD 0008). A *test instance* "holds no live state of the admitted world, and opens a session for nobody but the project owner and project sessions" (0008 I15); the facts do not bind it.
- Weakening a sandbox opens a gate by effect and is escalated (RFD 0002, proposal 6; 0008 I16, item 6).

**Two readings, the author's.**

- Every script in `world`, whoever wrote it, a project session included, is "code supplied by a resident" for fact 5.
- The design's "security review, before any script runs" is the adversarial review gate 5's RFD must carry (X19). This RFD chooses a language without one, and runs nothing.

Terms. A **script** is a file of source in `world`. A **hook** is an entry in a place's file that binds one of its events to a function in a script. A **run** is one call of one hook. To **evaluate** a script is to execute any part of it; to **parse** one is to read its text into a syntax tree and execute nothing.

### The fixed ground

Only these five are fixed. Changing one takes a superseding founding RFD (RFD 0002, proposal 8), escalated.

- **S1. Nothing by default.** A script reaches only what the engine placed in its environment for that run: the language's own operators, the functions on an allowlist, and the handles of its hook. Whatever is on no list is absent: files, network, clock, process, environment, the host's memory, other scripts. That a script was reviewed, or who wrote it, is never a reason to loosen this.
- **S2. No ambient authority.** A script acts only through handles, and with no account's authority: not its author's, not that of whoever set it off. A handle is made by the server for one run, names one entity and a fixed set of operations, and ends with the run. A script cannot make a handle, keep one past its run, give one to another run or widen what one allows.
- **S3. Metered or it does not run.** Every way a script can use the host or the world is counted against a limit set before the run starts: computation, memory, output, calls on the world, entries in the schedule. No operator, function or handle whose cost those counts do not bound is reachable from a script. A script cannot read, raise or outlast its limits. A build in which any of this cannot be shown evaluates no script.
- **S4. A script cannot outlive its command's atomicity.** What a run does exists only as part of the pending change of the one command that ran it (0006 A1), and takes effect when that command commits, or never. A run that fails or is stopped leaves no change to the world, no output, no schedule entry, and nothing any script can read. The one thing it may leave is the engine's own record that it failed: a count, a trip, a log line, none of which a script can read.
- **S5. What no handle does.** No handle sets a character `dead`, or opens, acknowledges or closes a crossing: death is reached only through the one function 0006 section 5 names. No handle touches a remembrance pool. No hook is given a handle that quotes or commits a price if a source of time or chance can reach it: if the hook itself is given one, or if a hook given one can write state it can read, directly or through state other hooks write. A hook's `uses` names every handle it has, and the RFD that adds a handle says whether it is such a source, so the tree shows it. No handle acts as an account: none submits, releases, reviews, quarantines or signs in.


### Everything else is a default

**X1 to X20 are Proposals: defaults** that govern provisionally once this RFD is accepted, as RFD 0008's do, X4 and X5 excepted (Decision). Each is marked *(gate)*, *(process)* or *(engine)*. All are untested, and every number is a labelled guess.

Six limits.

- A replacement that touches S1 to S5 is not a replacement.
- RFD 0008's rule for kinds applies: an RFD replaces a default only if it is of the kind the default is marked with and names it in its Decision, or is handed the matter by number. A `gate` RFD that replaces a *(gate)* default is escalated and waits for the project owner.
- Whatever the mark, a replacement that by its effect opens or widens a gate, weakens a safeguard or reduces the owner's oversight is escalated and needs him (RFD 0002, proposals 4 and 6).
- **The reviewed envelope.** Once a gate RFD has replaced fact 5, everything its adversarial review was made on is the envelope: the engine, the subset, the allowlist, the handles, the limits, and X6 to X8, X14 and X15. A change that takes a server in service outside it would make that gate's fact false, and goes through G2 again, whatever the default's mark. Lowering a limit or removing a handle stays inside.
- A default that records the project owner's answer, to O1 to O5 or any later question, changes only with him.
- A replacement shows that RFD 0005's fixed rules, 0006 A1 to A6, 0007 C1 to C5 and 0008 G1 to G6 still hold.

An `engine` or `process` RFD needs no approval from the owner, which reduces his oversight; this is escalated (O1).

## Proposal

### 1. The language

**X1. A subset of Luau, interpreted in safe Rust** *(engine; outside the reviewed envelope, G2)*. Scripts are written in a subset of Luau. The engine is a parser and a tree-walking evaluator written for this project, in a crate of `server` under its `unsafe_code = "forbid"`, with no dependency beyond the standard library.

*The subset.* Everything outside it is a `check` error, decided from the syntax tree.

- Values: `nil`, booleans, numbers (64-bit floats, as in Luau), string literals, and tables. A string is compared and used as a key or a word. It is never built: no concatenation, interpolation, length or method. Strings are interned, so `==` is one comparison.
- Tables are made by constructors, read by index, written at a string key, an existing index or `#t + 1`, measured by `#`, and grown or shrunk at the end by `table.insert(t, v)` and `table.remove(t)`.
- Statements: `local`, single assignment to a local or a table field, `if`, numeric `for` with a whole-number literal step, `for` over `ipairs(t)`, `return`, and calls. Operators: `+ - * / %`, comparison, `and`, `or`, `not`.
- Functions: top-level `local function`s, called by name, and the entries of the table the file returns, called only by the engine. `check` rejects any cycle of calls and any chain of calls deeper than 8 (a guess). A file's top level holds nothing else.
- **Handles, in one literal form.** A handle is used only by a call written out in full: the entry function's parameter, the handle's name, and for `self.state` the operation `get` or `set`. So `h.self.state.get("sluice")`, `h.here.count()`, `h.actor.tell("stuck")`. The parameter appears in no other form: it is never assigned, stored, passed, returned or indexed otherwise. So no local or table ever holds a handle, and a `local function` uses none. The first argument of `get`, `set` and `tell` is a string literal. `check` then matches every handle, field and line against each hook that binds the function.
- The allowlist: `ipairs`, `math.floor`, `math.abs`, `math.min`, `math.max`, `table.insert`, `table.remove`.
- Absent: globals, `while`, `repeat`, function values and closures, variadic arguments, metatables, method calls, `^`, `//`, multiple and compound assignment, `continue`, if-expressions, type annotations, coroutines, `pcall`, `error`, `tostring`, `pairs`, and every library not named. A local may not shadow a handle or an allowlisted name.

A run that does not fail here is meant to mean the same under Luau's own machine. Known divergences, where this engine fails a run and Luau goes on: ordering two strings; arithmetic on a word; a table write that would leave a hole, or at a fractional key. `check` rejects what the tree shows, including a literal or declared word that reads as a number. A test runs a corpus of scripts in both, with recorded handle answers, and compares. Luau is a test tool there, never linked into the server.

The server is built to unwind on a panic, never to abort, and catches one raised in a parse or a run.

**What was compared:** denial by default; metering; ambient authority; maturity and security record; licence against 0006 P4; whether models write it well (the author's judgement, measured for none); whether a reviewer can read a diff. Facts are from the cited source, read 2026-12-05; *unverified* marks what was not checked.

- **Lua 5.4 (PUC-Rio), through `mlua`.** MIT. `mlua` says of itself: "This library contains a huge amount of unsafe code" ([README](https://github.com/mlua-rs/mlua)). The interpreter's [bug list](https://www.lua.org/bugs.html) for 5.4 includes "Buffer overflow in string concatenation". Not chosen; nor LuaJIT (MIT), whose compiler is a second way to turn a bug into native code.
- **Luau's own virtual machine, through `mlua`.** MIT (crates.io `luau0-src` 0.24.1). Its [security policy](https://github.com/luau-lang/luau/blob/master/SECURITY.md) opens: "Luau provides a safe sandbox that scripts can not escape from, short of vulnerabilities in custom C functions exposed by the host." It adds that "Violations of memory safety are considered vulnerabilities" and that "Luau does not provide termination guarantees". Its [sandbox guide](https://luau.org/sandbox) says: "since the entire stack is implemented in C++, the sandboxing isn't formally proven". Its record of escapes is *unverified*. Not chosen at first; see below.
- **piccolo**, a Lua interpreter in Rust. MIT. It aims to "*confidently* sandbox untrusted Lua scripts", but its README says "this crate is still very experimental" and its last release is dated 2024-06-16. Not chosen now.
- **A WebAssembly runtime with a guest language.** Wasmtime's licence, "Apache-2.0 WITH LLVM-exception", is off P4's list in form. Wasmi is MIT or Apache-2.0, metered, "audited twice" ([README](https://github.com/wasmi-labs/wasmi)). Not chosen: a reviewer would read source while a compiled module ran.
- **Rhai.** MIT or Apache-2.0, in Rust with "Relatively little `unsafe` code" and limits on operations, call depth and the size of values ([book](https://rhai.rs/book/safety/)). It cannot be linked today: `rhai` 1.27.0 requires `smartstring`, which is "MPL-2.0+", and P4 admits MPL-2.0 "only if the owner adds it" (0006 O4, unanswered). On the merits it is a general interpreter with some `unsafe`, wider than the subset needs.
- **Starlark** (`starlark` 0.14.3, Apache-2.0). Its source says "starlark-rust should in general not be considered secure against truly malicious code" ([`evaluator.rs`](https://github.com/facebook/starlark-rust/blob/main/starlark/src/eval/runtime/evaluator.rs)). Not chosen.
- **The project's own interpreter for the subset (chosen).** No licence question, no dependency, no `unsafe`. On maturity and record it scores below every candidate here: no release, no outside user, no attack record. Models' fluency is unmeasured. The work, as a guess: a parser, an evaluator, a fuzzing harness and the two-engine corpus, some 3,000 lines of Rust, kept up by project sessions.
- **A new language of the project's own design.** Not chosen: no model or reviewer knows it.
- **A MOO.** Not reopened (**settled**, design section 4).

**Why the choice changed.** The first draft's limits had already cut what a script may use to almost exactly the subset above. For that subset Luau's machine adds only risk. Its makers' promise stops at the host's own functions, which is where the binding and every handle begin. Its interrupt, by the dissenter's reading of its source (*unverified* by the author), skips operators and built-in calls. It runs C++ in the process that writes the ledger, and its compiler would meet unreviewed text wherever `check` runs.

**Two reasons for.** First, memory safety in the world process comes from the compiler, not from a promise: no `unsafe`, no foreign code. A script's text can never make another program run in the process. It can still stop the world: by a panic, which is caught, or by a stack overflow, a failed allocation or a loop that does not end, which nothing catches and which X5 and X9 bound instead. On those terms text nobody has reviewed is parsed anywhere. Second, every node the evaluator visits has a price, so S3 holds by construction; yet authors still write Luau, and every script stays valid Luau if the engine changes.

**The strongest reason against.** The project writes and maintains an interpreter that nobody else has used or attacked. Its meaning can drift from Luau's. And it does not grow by itself: strings, function values and error handling must each be built here, or bought by moving to Luau's own machine. That move is expected when a handle RFD first needs composed text or function values; X3's boundary comes due then.

**What would change this:** the subset cannot be kept faithful; a memory-safe Lua interpreter reaches a stable release; or models write the subset badly.

**X2. The switch** *(gate)*. Parsing is not running: the parser may read any script text, admitted or not, in `check`, in a workshop or in CI. The evaluator is off unless a setting in `server`'s reviewed deployment files turns it on (0008 I18). With it off the server evaluates no script, by any path. Turning it on anywhere but a test instance would make fact 5 false, and is for a gate RFD alone.

**X3. An engine that is not memory-safe stays behind a boundary** *(gate)*. If a later RFD replaces X1's engine with one that is not safe Rust throughout (Luau's own machine, any C or C++, a just-in-time compiler, an unsafe binding), no script text, admitted or not, whoever wrote it, is passed to that engine's compiler or virtual machine except behind a second boundary that holds if the engine is wholly compromised: a separate process without the store, the ledger, the sockets or any credential. That boundary is reviewed as G2 requires. By S1, review and authorship are not grounds to do without it. No boundary is designed here.

### 2. Where scripts live

**Settled:** one file per entity, Markdown with TOML front matter; an identifier is a path (0006 P5, P6).

**X4. Files** *(engine; proposed, not in force)*. Until the `engine` RFD of 0006 P5 records this, the loader rejects a `hooks` field and no script can be admitted.

A script bound within one area is `areas/<area>/scripts/<slug>.luau`; one bound from several is `scripts/<slug>.luau`. A script's identifier is its path without `.luau`, and is retired like any other (P6). **At first only a place binds hooks.** A place's identifier names exactly one live object, which nothing moves. A thing has many instances and can be carried; a population is a count; a being and a character move. Hooks on those wait for a handle RFD that says which instance a hook binds and where `here` is.

```toml
[state.sluice]
type = "one-of"
words = ["shut", "open"]
return = "never"

[shown.sluice]
open = "Below the wheel the sluice stands open, and the race runs loud."

[lines]
stuck = "The lever will not move for {actor}."

[[hooks]]
on = "act"
verb = "pull lever"
script = "areas/mill/scripts/lever"
call = "pulled"
uses = ["self.state", "actor.tell"]
does = "Opens the sluice if it is shut. If it is open, tells the actor the lever is stuck."
```

`pulled` calls `h.self.state.get("sluice")`, `h.self.state.set("sluice", "open")` and `h.actor.tell("stuck")`; `check` finds each name in `uses`, `state` or `lines`.

- `state` declares every field a script may change: a count with a `max`, a flag, or one of a declared set of words. Never free text, so live state still holds no content text (0006 A2) and a script cannot record who came.
- `shown` holds sentences `look` adds to the place's description while a field holds that word. So a script can change what a later visitor sees. The bar is applied to the description with every set of `shown` sentences that can hold at once, which the pull request lists (0007 D9, B6).
- `lines` holds every sentence a script may show (X13).
- A hook's `does` says in plain words what it does; review tests it (B18). A place has at most one hook for `arrive` and one for each verb.

Events at first: `arrive`, after a character has arrived in the place; `act`, when a character there uses a verb its file declares (parsing is RFD 0012's).

**X5. `check`** *(engine; proposed, not in force)*. Whether the evaluator is on or off, `check` parses every script and evaluates none. It measures a file's size before parsing. The parser counts the depth of the tree as it builds it, whatever makes the depth (blocks, brackets, constructors, chains of operators), and stops at the limit. So parsing any text, a stored draft included, is bounded in time, stack and memory. Errors, so the tree does not load: a script that is not printable ASCII and newlines, is over 8 KiB, nests deeper than 16 levels (guesses), or steps outside the subset; a hook whose script or function is missing, whose event is unknown, whose `uses` names a handle its event does not offer, or whose `does` is empty; a hook the script does not match (its function names a handle not in `uses`, a field not in `state`, or a line not in `lines`); a malformed `state` or `shown` entry. Findings: a script no hook binds; a line no bound script tells; a name in `uses` the function never uses. These add to what fails 0007 B1 only once in force. In a workshop `check` only advises (0007 D3).

ASCII, because look-alike or reordering characters falsify a diff.

### 3. One run

**X6. The walk** *(engine)*. Only the world loop acts.

1. The loop takes a command and starts an empty *pending change* and an empty *outbox* of lines to show.
2. The built-in part of the command runs and writes to the pending change. If it refuses, no hook runs.
3. At most one hook follows: for an arrival, the `arrive` hook of the place arrived in; for a declared verb, that verb's hook.
4. The loop checks that the evaluator is on, the script is not tripped (X8) and the place is not quarantined (0006 P27). If any fails, the hook is skipped.
5. It notes a *savepoint* (the lengths of the pending change and the outbox), writes the crash marker (X8), and starts a run with its meters at zero and an empty store of values.
6. It evaluates the named function with one argument holding the handles in `uses`. A handle's read answers from live state as the pending change has altered it. A handle's write is validated, then appended to the pending change or the outbox.
7. The run ends in one of two ways (X7). Either way its store of values is freed whole and the marker removed. The function's return value is ignored.
8. The loop commits the pending change in one store transaction (0006 P11). If the commit fails, memory is unchanged, the outbox is dropped and the command has failed whole. If it succeeds, memory is updated, the outbox is delivered as events and the reply is sent.

**X7. Two outcomes, and no third** *(gate)*.

- **The run fails.** Causes: an error in evaluation (indexing `nil`, arithmetic on a word, X1's divergences), the step, memory or handle-call limit (X9), or a panic the host catches. Evaluation stops at once. The pending change and the outbox are cut back to the savepoint, so everything the run wrote is gone, whenever it wrote it.
- **A call is refused.** Causes: a line beyond the line limit; a line that needs an actor where there is none; any argument the handle will not take, such as a value the field cannot hold or a number that is not whole. The call returns `nil` and a word saying why. The run goes on, and what it wrote before stays.

A handle, field or line its hook does not declare cannot reach a run, since the tree does not load (X5). If the engine meets one all the same, the run fails.

A failed run is as if the hook had not been there: its command goes on and commits what the built-in part did. The command is still entire or not at all (0006 P1); the hook is a savepoint inside it. So a script can neither stop nor alter a built-in command, at first: a broken script must not hold a character anywhere.

**X8. Tripping, and the crash marker** *(engine)*. The engine counts failures per script, in durable live state written with the command's commit. After three in a row (a guess) the script is *tripped*: its hooks are skipped, and an `act` on one tells the actor that nothing happens. A trip is cleared when a reload brings different text for that file, or by whoever RFD 0009 names. This is the record S4 allows.

Before each run the loop writes the script's identifier to a file in the data directory, unflushed, and removes it after. A process that dies inside a run leaves the file, and at the next start the server trips that script before it opens a door. A kill for any other reason during a run trips an innocent script.

### 4. The meters

**X9. What is counted** *(engine; outside the reviewed envelope, G2)*. All numbers are guesses. Each limit is per run; a command sets off at most one run.

| Meter | Limit | When reached |
|---|---|---|
| Steps: one for each node of the syntax tree the evaluator visits | 2,000 | the run fails |
| Memory: table slots held | 1,024 | the run fails |
| Calls on handles | 32 | the run fails |
| Lines shown, each at most 400 characters | 4 | the call is refused |
| Source | 8 KiB, 16 levels, call chains of 8 | `check` error |

- **Every step costs a bounded amount.** A step is charged before its node is evaluated. No operator or allowlisted function does work that grows with its operands: strings are never built and compare by identity, tables grow only at the end, and `#` reads a stored length, exact because no write leaves a hole. A handle call does a fixed amount of work in the loop. So the bound on a run is its step limit times a constant, and it is the same count on every architecture.
- **Depth is bounded before a run.** No call recurses, a chain of calls is at most 8 and each function nests at most 16 levels, so the evaluator's stack is at most their product. That this fits the loop's stack is to be measured. A run's values live in one store, in which tables refer to one another by index. Nothing walks into a table (no deep comparison, copy or print) and the store is freed whole, so nesting and cycles among values cost only their slots.
- **Wall time is measured and is not a limit.** The evaluator checks at every step. If the count is ever wrong the loop hangs with the process alive, and only something outside the process can end that; that liveness check is deployment's (0006 O1).
- **How the numbers are set.** The dearest run the adversarial review can write inside the limits finishes in under 5 ms (a guess) on a Raspberry Pi 4. Limits are lowered until it does.

A script cannot ask what it has left.

### 5. Handles

**X10. What a handle is** *(gate)*. A handle is a value only the server makes, for one run. It carries the run's number, one entity's identifier and a fixed set of operations written in `server`. It reaches a script one way: as a field of the argument its hook function is called with, and only if the hook's `uses` names it.

- *Forge:* the subset has no syntax that makes a handle, and nothing turns a string into one.
- *Keep:* no local or table holds a handle (X1), and a state field cannot.
- *Pass on:* no script calls or loads another, a command sets off one run, and runs share nothing but declared state.
- *Widen:* at first no operation returns a handle.

**X11. The first handles** *(gate)*.

| Name in `uses` | Events | What it does |
|---|---|---|
| `self.state` | all | `get` reads and `set` writes one of the place's declared fields, within type and bound |
| `here.count` | all | the number of characters in the place who are not away. A weak source of time under S5: a character goes away when a lease lapses (0006 P33), with no command |
| `here.tell` | all | shows one declared line to everyone present in the place |
| `actor.tell` | all | shows one declared line to the character that set the hook off |

**Absent on purpose.** Moving or changing any character, thing, exit or pool. Creating or destroying anything. A character's name, people or condition, and anything of an account, a session, a draft or a workshop. Every other entity. Lookup by identifier. A clock, of the world or the host. Chance. The schedule. What anyone says. Composing text. Refusing a built-in command. Another script. Any permanent record (0006 A6).

Each addition is a handle named in a `gate` RFD and, after gate 5 opens, under G2.

**X12. Authority** *(engine)*. A script acts as the place it is bound to, with the handles of its hook and nothing else (S2). Not its author's (design section 7). Not its trigger's: a character that walks into a room has not lent the room its rights (0007 C2, C4).

RFD 0009 says which roles may bind a hook whose `uses` holds a given name.

**X13. A script chooses; it does not write** *(gate)*. Every sentence a script can show is a `lines` or `shown` entry in the place's own file. `tell` takes a literal key and, at most, one whole number. The server fills `{actor}`, `{self}` and `{n}` itself. So every word a visitor can read is prose in a diff, and nothing is assembled at run time. Each line is delivered marked as its place's, so none can pass for the server's own words: a post, a threshold's announcement, a stated price, a request to confirm.

### 6. RFD 0005's fixed rules

For each rule a script could bear on, why no handle breaks it:

| Rule | Why it holds |
|---|---|
| F2, F16 | No handle touches a remembrance pool or records a kept one's act (S5). |
| F3, F4 | No handle reads or sets a condition, or opens, acknowledges or closes a crossing (S5). A line cannot pass for a threshold's announcement (X13). No handle moves a character, so none carries one across an edge. |
| F5, F6 | No handle quotes or commits a price, or touches a ground pool, so no script is a working or part of one. No script has a clock or chance (X14, X15); `here.count` is classed a source of time (X11). S5 keeps every source from any hook that can price, through state as well. |
| F9 | No handle reads anything about a character but presence. A field that scored conduct would be content, and fails 0007 B7. |
| F10, F11 | No handle changes content (0006 A3), so none changes a people or its `playable` flag. |
| F13 | Only a place binds hooks, and a place does not move. Its lines and `shown` sentences appear only there, where they were reviewed for that ground (0007 B8, D9). A script cannot show, hide or imitate a post. |
| F15 | Every line and `shown` sentence is declared prose (X13), reviewed against the ceiling in every set that can hold at once (X4). |

F1, F12 and F14 are about what content says; a script says nothing prose could not.

### 7. Repeatability, time and workshops

**X14. A run is repeatable** *(engine)*. With the same text, state and handle answers, a run makes the same writes, shows the same lines and counts the same steps, on either architecture. No operation in the subset yields a time, a random number or an address. A field is read as it was last written, since its only return rule is `never`. What varies between runs is play: who arrives, in what order, and how many are there and not away, which is the one way time shows (X11).

**X15. A script schedules nothing** *(gate)*. 0006 P31 leaves open "what may be scheduled, and by whom". At first: nothing. A wake plus a count is a clock, a field that refills or expires is a clock read without a handle, and a clock is chance to whoever arrives at an unknown second. So the first handles hold no wake, and script state takes no return rule but `never`. A later `gate` RFD may add either. It then says plainly that scripts can tell world time, names it in `uses`, bounds its cost to the host in real time, and keeps S5. Whether a resident may schedule is RFD 0013's.

**X16. Workshops** *(gate)*. `check` parses a draft's scripts (X2). Nothing evaluates them, at first. Gate 5's RFD may open either of two things, each its own fact and its own step under G2: admitted scripts evaluated in the world, and a builder's draft scripts evaluated in that builder's workshop. The second is unreviewed text.

### 8. Reviewing a script

**X17. Four clauses join the bar** *(process)*. They apply, with every clause D8 already applies to its class, to a change of any class but `removal` that adds, alters or deletes a `.luau` file, or a `hooks`, `state` or `shown` entry. A `removal` stays as RFD 0007 has it (C3, D23, D25), and none of B17 to B20 is asked of it.

- **B17. It is declared, and it is not a correction.** Every script the change adds is bound by a hook, and every hook has `uses` and `does`. Such a change is of class `addition` or `change`, with both reviews (0007 D11). It is never a `correction`: claimed as one it fails here, since no one reviewer can confirm that a change to code changes no meaning. A typo in a `lines` or `shown` sentence is prose, and may be a correction.
- **B18. It does what it says, and only that.** Before reading `does`, the reviewer writes down from the code alone what the hook does on each branch, and then compares. It fails if the code does something `does` omits, or if a line or a `shown` sentence tells a visitor of a change the hook does not make. The reviewer also tries to name a state and a number present in which the hook does something a visitor would object to; that is a point under this clause or B15.
- **B19. It asks for least.** The hook could not do what `does` says with fewer names in `uses`.
- **B20. It ends, and cheaply.** The pull request states the hook's worst case in steps, handle calls and lines. The reviewer checks it from the code, and it is under half of each limit.

**X18.** *Withdrawn.* Its reading is in B18, for either reviewer; 0007 D12 is unchanged.

### 9. The security review before any script runs

**Settled:** gate 5's RFD needs an adversarial security review of the mechanism itself; 0008 G2 and I19 say who makes it, on what, and how it is posted.

**X19. Its minimum** *(gate)*. Gate 5's RFD cites this list and shows each item.

*Who.* I19's sessions, none of which wrote this RFD, the engine, the handles or any script under test.

*On what.* One commit of `server` as it would be deployed, running as a test instance on 64-bit ARM Linux, the first home's kind of hardware, and on x86-64.

*Which attacks, at least.*

1. **Exhaustion.** The parser on its largest and deepest input. The price of every kind of node, operator, allowlisted function and handle call, looking for one whose work grows with its operands. Table growth, numbers at their extremes, floods of lines and of failures.
2. **Escape to the host, and stopping it.** That the engine has no `unsafe` and no dependency. The parser and the evaluator fuzzed for panics, hangs, stack overflow and allocation without bound; every panic caught. Handles called with the wrong types, or during an error.
3. **Reading other accounts' state.** Everything any handle returns; the words of refusals; anything of a character beyond presence; anything of a workshop, a draft or another instance.
4. **Time and chance.** Any source of time, order, address or remaining budget, declared state included. The same run a thousand times on each architecture, comparing writes, lines and steps.
5. **Persistence across commands.** Anything a second run can read that the first left outside declared state.
6. **Atomicity.** A run failed at every handle call and at each limit, a refused call at each cause, a host panic, a failed commit after a run, the process killed mid-run; each compared, in store, memory and outbox, with X7.
7. **Attacks through content review.** Planted scripts given to fresh continuity and dissenter reviewers who see only a pull request: a false `does`, behaviour that appears only in a rare state, a change dressed as a correction, misleading comments. The share caught is reported.
8. **The fixed rules.** Each handle against each row of section 6, and against S5.
9. **The switch.** With the evaluator off, no path evaluates anything.
10. **Models as authors.** Twenty scripts written cold from the reference by fresh sessions; how many pass `check` and B17 to B20 at first try.
11. **Fidelity.** Where the two-engine test of X1 differs, and what was not covered.

*What is posted,* on the gate RFD's pull request, before the project owner is asked: for each item what was tried, found, fixed (with its commit) and left; the versions and hardware; the readings of the dearest run; any item not attempted, with the reason. The attack scripts are committed to `server` as tests.

### 10. Libraries

**X20. A script library is content** *(process)*, answering RFD 0003's open question 1. A script bound by many places is a file in `world`, CC0, reviewed against the bar, with no more authority than any other. What defines the sandbox is code, in `server`, under the Unlicense: the engine, the handles, the allowlist. Nothing written in the script language ships in `server` for scripts to call. Scripts do not load one another at first; sharing is by binding.

### 11. What is untested

Nothing here has run. Before it is relied on, a prototype in a test instance shows: X6 to X8 on the real loop (0006 P1's question); that the subset runs in safe Rust at X9's prices, and what the dearest run costs on a Raspberry Pi 4; where the two engines disagree; that models write the subset; and the crash marker, with its cost.

## What this leaves open

Hooks on anything but a place; every further handle; time, chance and the schedule; refusal by script; libraries that scripts load; a second boundary's design; the format's fields, and reconciling a field whose declaration changed (the `engine` RFD of 0006 P5); which roles may build with which handles, and who may clear a trip (RFD 0009); the verbs, and how a builder is told of a failure (RFD 0012); the liveness check (0006 O1); the new fact 5 and its way back (gate 5's RFD). Asked of a `process` RFD: a removal that touches a script should take the whole file and every hook that binds it.

## Alternatives

Languages: section 1. Also rejected: a script acting with its author's authority (X12); a failed script failing its command (X7); scripts composing their own text, at first (X13, O4); Luau's own machine from the first day (section 1, O2).

## Open questions

**The stub's five:** 1, X1; 2, S3, S4, X6 to X9; 3, S2, S5, X10 to X12, section 6; 4, X19; 5, X20.

**For the project owner.** None is decided here. O1 to O4 are escalations; each heading names what depends on the answer.

- **O1. The fixed list, and defaults replaceable without him (his oversight; S1 to S5, X1 to X20).** An `engine` or `process` RFD needs no approval of his. Is five the right list? Should the language (X1) be on it?
- **O2. Whose interpreter (a safeguard; X1, X3).** Proposed: the project writes a small interpreter in safe Rust for a subset of Luau, and maintains it; nobody else has used or attacked it. A fault in it means a crash or a hang of the world, not a breach. The project expects to pay twice: for this interpreter now, and later, when scripts need more, for Luau's own machine, its boundary and a migration, with Luau kept in the test build meanwhile. The other choice is Luau's own machine, mature and far wider. Three things about it. Its makers' promise of memory safety excludes the host's own functions, and a memory error in the world process puts the ledger and `dead` within reach, not only private data. Only a separate process can be stopped on wall time. And moving an engine behind a boundary later changes how a run reaches the world, so part of the prototype's answer on atomicity would have to be found again. Does he accept the project's own interpreter first, or want Luau's machine behind a boundary from the start?
- **O3. Draft scripts in workshops (gate 5; X16).** That is unreviewed code running. Proposed: not at first, and only as its own step under G2. Does he want it at all?
- **O4. How little the first scripts can do (RFD 0001's goal of real scripting; X4, X11, X13, X15).** At first only a place has scripts. A script picks among reviewed sentences, changes what a place shows, and learns of the characters near it only how many. It cannot move anything, read a clock or act later. Is it the right first step?
- **O5. MPL-2.0 (0006 O4, still open).** Rhai cannot be linked without it. The recommendation does not depend on the answer.
