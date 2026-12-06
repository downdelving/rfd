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
verdict = "object"
date = "2026-12-05"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-05-scripting-generalist" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-05-scripting-dissenter" }
+++

# Scripting language and sandbox

## Decision

**This RFD runs no script and opens no gate.** RFD 0008's fact 5 stands on every server that is not a test instance: "No code supplied by a resident runs". Only an accepted RFD of kind `gate`, under RFD 0008's G2, replaces it. This RFD chooses the language and designs the sandbox, so that the mechanism can be built, exercised in a test instance and attacked there, and so that gate 5's RFD has something exact to cite.

If accepted, it fixes five things (S1 to S5) and adopts the rest as defaults (X1 to X20) that a later RFD may replace within stated limits. The language, Luau, is one of the defaults (X1).

**It adds to RFD 0007's bar.** Clauses B17 to B20 join D8, for a change that adds or alters a script or a hook. RFD 0007 hands this over by number: "the bar's clauses for scripts (RFD 0010)" ("What this leaves open"). C1 to C5 are untouched, and so are RFD 0006's A1 to A6 and RFD 0005's fixed rules.

**Kind.** It stays `founding`: the design lists it among the founding RFDs (section 11), and the registry asks of that kind two reviews and the project owner's approval. It is not `gate`: under RFD 0008 a `gate` RFD replaces a gate's fact or a *(gate)* default, and this one replaces neither.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0008, the [owner record](../../docs/2026-12-04-owner-record.md), the `server` repository at its first milestone, and each candidate's documentation, cited in section 1. No approval is recorded.

## Why

The world is to be built from inside, with "real scripting of object behaviour" (design section 2), on hardware with "inconsistent human monitoring" (section 3). The sandbox is step 4 in the order of work (section 10).

## How to read this

**Settled** marks what the design or an accepted RFD already fixes, with its source. This RFD quotes the project owner nowhere, and nothing here is his. Other RFDs' proposals are written "0006 P1", "0007 D8", "0008 I15".

**Settled, and not decided again:**

- "Scripting language and sandbox are decided by RFD with a security review, before any script runs. Requirement: scripts get nothing by default, are metered, have no network, files or clock, and touch the world only through handles they were given, so that RBAC reduces to which handles a role receives" (design section 5, a call).
- Scripts are content: versioned, reviewable, CC0 (design section 5; RFD 0003, Decision), admitted only by a reviewed pull request on `world` (0007 C1).
- One loop applies every change, one command at a time (0006 A1). "Each command happens entirely or not at all" (0006 P1).
- No code supplied by a resident runs until fact 5 is replaced under G2, by its own `gate` RFD, with an adversarial review of the mechanism itself, the project owner's recorded approval and a tested way back (RFD 0008). A *test instance* "holds no live state of the admitted world, and opens a session for nobody but the project owner and project sessions" (0008 I15); the facts do not bind it.
- Weakening a sandbox opens a gate by effect and is escalated (RFD 0002, proposal 6; 0008 I16, item 6).

RFD 0006 calls scripts "inert until that RFD is committed" (its section 8). RFD 0008 came later and is stricter, and this RFD follows it: committing RFD 0010 runs nothing.

Terms. A **script** is a file of Luau source in `world`. A **hook** is an entry in an entity's file that binds one of its events to a function in a script. A **run** is one call of one hook.

### The fixed ground

Only these five are fixed. Changing one takes a superseding founding RFD (RFD 0002, proposal 8), escalated.

- **S1. Nothing by default.** A script reaches only what the engine placed in its environment for that run: the language's own operators, the functions on an allowlist, and the handles of its hook. Whatever is on no list is absent: files, network, clock, process, environment, the host's memory, other scripts. The sandbox is built to hold against text nobody has read. Review is a second barrier and never a reason to loosen the first.
- **S2. No ambient authority.** A script acts only through handles, and with no account's authority: not its author's, not that of whoever set it off. A handle is made by the server for one run, names one entity and a fixed set of operations, and ends with the run. Nothing a script can do makes a handle, keeps one, gives one away or widens one.
- **S3. Metered or it does not run.** Every way a script can use the host or the world is counted against a limit set before the run starts: computation, memory, output, calls on the world, entries in the schedule. Nothing whose cost those counts do not bound is reachable from a script. A script cannot read, raise or outlast its limits. A build in which any of this cannot be shown runs no script.
- **S4. A script cannot outlive its command's atomicity.** What a run does exists only as part of the pending change of the one command that ran it (0006 A1), and takes effect when that command commits, or never. A run that fails or is stopped leaves nothing: no change to the world, no output, no schedule entry, and nothing a later run can read.
- **S5. What no handle does.** No handle sets a character `dead`, or opens, acknowledges or closes a crossing: death is reached only through the one function 0006 section 5 names. No handle lets a working reach remembrance or a source of chance. No handle acts as an account: none submits, releases, reviews, quarantines or signs in.

Why these: S1 to S3 are the design's requirement; S4 is what A1 needs once a command can contain foreign code; S5 is the two refusals RFD 0006 asks for (its section 8) and the consent 0007 C2 and C4 rest on.

### Everything else is a default

**X1 to X20 are Proposals: defaults** that govern provisionally once this RFD is accepted, as RFD 0008's do. Each is marked *(gate)*, *(process)* or *(engine)*. All are untested, and every number is a labelled guess.

Five limits.

- A replacement that touches S1 to S5 is not a replacement.
- RFD 0008's rule for kinds applies: an RFD replaces a default only if it is of the kind the default is marked with and names it in its Decision, or if the text that holds the default hands it the matter by number. A *(gate)* default states a safeguard; a `gate` RFD that replaces one is escalated and waits for the project owner.
- **The reviewed envelope.** Once a gate RFD has replaced fact 5, the engine, its version, the allowlist, the handles and the meters' limits that its adversarial review was made on are the envelope. A change that takes a server in service outside it (another engine or language, a new handle or allowlisted function, a higher limit, a meter removed) would make that gate's fact false, and goes through G2 again, whatever the default's mark. Lowering a limit or removing a handle stays inside.
- A default that records the project owner's answer, to O1 to O5 or any later question, changes only with him.
- A replacement shows that RFD 0005's fixed rules, 0006 A1 to A6 and 0007 C1 to C5 still hold.

An `engine` or `process` RFD needs no approval from the owner, which reduces his oversight of text he is asked to approve, so this is escalated (O1).

## Proposal

### 1. The language

**X1. Luau, through `mlua`** *(engine; outside the reviewed envelope, G2)*. Scripts are written in Luau, the Lua dialect Roblox maintains, and run by the Luau virtual machine linked into the server through the `mlua` crate. Versions are pinned in `server`.

The language is a default and not fixed, because nothing has run: 0006 P1 calls scripted atomicity "the first thing to prototype with RFD 0010". The cost of changing it grows with every admitted script, and after gate 5 opens the envelope makes a change a G2 matter.

**What was compared:** denying everything by default; metering computation and memory; ambient authority; the implementation's maturity and security record; its licence against 0006 P4; whether language models write it well; whether a reviewer can read a diff. Facts are from the cited source, read on 2026-12-05; *unverified* marks what was not checked.

- **Lua 5.4 (PUC-Rio), through `mlua`.** MIT ([lua.org/license](https://www.lua.org/license.html); crates.io `mlua` 0.12.3, MIT). `mlua` loads chosen libraries only (`StdLib` flags), offers `set_memory_limit` and instruction-count hooks (`set_hook`), and says of itself: "This library contains a huge amount of unsafe code" ([README](https://github.com/mlua-rs/mlua)). The interpreter's own [bug list](https://www.lua.org/bugs.html) holds 65 entries for 5.4.0 to 5.4.8 (the author's count), among them "Buffer overflow in string concatenation" and "Read overflow in 'l_strcmp'". Lua 5.4 lets a script set finalizers on tables. Not chosen: memory errors reachable from source, and more to switch off.
- **LuaJIT.** MIT (`COPYRIGHT` in its repository). A just-in-time compiler adds a second way to turn a bug into native code. Its fitness for hostile code is *unverified*. Not chosen.
- **Luau, through `mlua`.** MIT (`LICENSE.txt`; crates.io `luau0-src` 0.24.1, MIT). Its C++ source arrives inside that crate, so none is copied into `server` (P4). Its [security policy](https://github.com/luau-lang/luau/blob/master/SECURITY.md): "Any source code can not result in memory safety errors or crashes during its compilation or execution. Violations of memory safety are considered vulnerabilities", with a bounty; and "Luau does not provide termination guarantees", and stack overflows are out of scope. Its [sandbox guide](https://luau.org/sandbox) says `io`, `package`, most of `os` and `debug`, bytecode loading and `__gc` are removed, built-in tables can be made read-only, and an interrupt handler is called "at any function call or at any loop iteration", which "still leaves the possibility of a very long running script open if the script manages to find a way to call a single C function that takes a lot of time". Of itself: "since the entire stack is implemented in C++, the sandboxing isn't formally proven". The repository lists no published security advisory; how many escapes the bounty has paid for is *unverified*.
- **piccolo**, a Lua interpreter in Rust. MIT (crates.io). Its stated goals are the ones wanted here: to "*confidently* sandbox untrusted Lua scripts", bounded memory, and control returned "in some bounded amount of time". Its README also says "this crate is still very experimental", and its last release, 0.3.3, is dated 2024-06-16. Not chosen now.
- **A WebAssembly runtime with a guest language.** Wasmtime is "Apache-2.0 WITH LLVM-exception" (crates.io), which is not on P4's list as `cargo-deny` reads it: "Licenses coupled with exceptions are considered distinct" ([its documentation](https://github.com/EmbarkStudios/cargo-deny/blob/main/docs/src/checks/licenses/cfg.md)). It has fuel metering and a published security process; RustSec's database holds 91 advisory files for it, not classified here. Wasmi is MIT or Apache-2.0, an interpreter with "Built-in support for fuel metering", "audited twice" ([README](https://github.com/wasmi-labs/wasmi)), with three published advisories, two of them memory errors. WebAssembly gives the strongest boundary and exact meters. Not chosen as the language: a reviewer would read source while a compiled module ran, so either binaries enter `world` or the server carries a compiler. It remains a possible second boundary (X3).
- **Rhai.** MIT or Apache-2.0, in Rust with "Relatively little `unsafe` code", an engine that can start with no functions (`Engine::new_raw`), and limits on operations, call depth and the size of strings, arrays and maps ([book, "Safety"](https://rhai.rs/book/safety/)). It has no memory limit of its own: its book says to measure the process from a progress callback. **It cannot be linked today:** `rhai` 1.27.0 requires `smartstring`, which is "MPL-2.0+" (crates.io), and P4 admits MPL-2.0 "only if the owner adds it" (0006 O4, unanswered). Language models have seen far less Rhai than Lua (the author's judgement, unmeasured).
- **Starlark** (`starlark` 0.14.3, Apache-2.0). Its source says, of its limits on ticks and heap, that "starlark-rust should in general not be considered secure against truly malicious code" and that each limit is "best-effort" ([`evaluator.rs`](https://github.com/facebook/starlark-rust/blob/main/starlark/src/eval/runtime/evaluator.rs)). Not chosen.
- **A purpose-built small language**, interpreted in safe Rust. It would have no dependency, exact meters and nothing to switch off. Not chosen: no model has seen it, every construct would be an RFD, and nobody else would ever have attacked its interpreter. A subset of Lua written in-house shares that last fault.
- **A MOO.** Not reopened (**settled**, design section 4). mooR is AGPL-3.0 ([its README](https://github.com/timbran-project/moor)), outside P4. LambdaMOO's licence is *unverified*.

**Why Luau.** First, of the candidates a model already writes fluently and a reviewer already reads, it is the only one whose maintainers promise memory safety against hostile source and treat a breach as a vulnerability. Second, what a Lua sandbox must remember to switch off (finalizers, bytecode, shared library tables) is already gone or lockable.

**The strongest reason against.** The virtual machine is C++ and the binding is unsafe Rust, both inside the world process. A memory error reachable from a script is then code running as the server's user on the first home, beside the store and the ledger. The process holds no repository credential (0006 A5) and no identity-provider secret (0008 G4), but does hold DIDs, pass hashes and unsubmitted drafts. `server` forbids `unsafe` in its own code, and already links one C library, SQLite. X3 answers this in part.

**What would change this.**

1. The prototype cannot make the step meter hard, or cannot bring the dearest run under X9's latency target on a Raspberry Pi 4.
2. The adversarial review finds a memory error reachable from script text in the pinned build, or judges the binding unreviewable. The engine then moves behind a second boundary and the language stays.
3. A memory-safe Lua interpreter reaches a maintained stable release. The dialects differ, so admitted scripts would migrate by review.
4. The project owner adds MPL-2.0. Rhai becomes eligible; it would still lack a memory limit of its own.
5. Models write the permitted subset badly (section 9 measures it). The subset changes before the language does.

**X2. The switch** *(gate)*. The *engine* is the part of the server that compiles and runs scripts. It is off unless a setting in `server`'s reviewed deployment files turns it on (0008 I18). With it off the server passes no script text to the compiler or the virtual machine, by any path: not at load, not in `check`, not in a workshop. Script files are then data that is validated and never run. Turning it on anywhere but a test instance would make fact 5 false, and is for a gate RFD alone.

**X3. A second boundary before outsiders' code** *(gate)*. That reason is tolerable while every script was written by a project session and reviewed by others. Before a script that any outside account wrote or changed runs on a server in service, the gate RFD that would allow it shows one of two things. Either the engine runs behind a second boundary that holds if the virtual machine is wholly compromised (a separate process without the store, the ledger, the sockets or any credential; or a WebAssembly sandbox), reviewed as G2 requires. Or the project owner's recorded acceptance of running without one, given with that review's findings before him. This falls to whichever comes second: the RFD that replaces fact 5, or the one that replaces fact 1b. No second boundary is designed here.

### 2. Where scripts live

**Settled:** one file per entity, Markdown with TOML front matter; an identifier is a path (0006 P5, P6). The milestone's loader rejects a field it does not know and reports a file it does not read as a finding (`server`, `crates/content`).

**X4. Files** *(engine)*. 0006 P5 leaves the fields to an `engine` RFD; this is the shape proposed to it.

```
areas/<area>/scripts/<slug>.luau     a script bound within its area
scripts/<slug>.luau                  a script bound from more than one area
```

A script's identifier is its path without `.luau`, and is retired like any other (P6). A script file returns a table of functions and does nothing else. An entity's file binds them:

```toml
[state.pulls]             # a changeable field (0006 P13)
type = "count"            # count | flag | one-of
max = 3
return = "after 3600"     # P13's rules: never | after | refill

[lines]
stuck = "The lever will not move for {actor}."
opens = "Somewhere below, the sluice opens."

[[hooks]]
on = "act"                # arrive | act | wake
verb = "pull"
script = "areas/mill/scripts/lever"
call = "pulled"
uses = ["self.state", "actor.tell", "here.tell", "wake"]
does = "Counts pulls. On the third it tells the room the sluice opens, and wakes in an hour to close it."
```

- `state` declares every field a script may change, with a type, a bound and a return rule. A field holds a count, a flag or one of a declared set of words, never free text, so live state still holds no content text (0006 A2) and a script cannot record who came.
- `lines` holds every sentence a script may show (X13).
- A hook names its event, script and function, the handles it asks for (`uses`), and what it does in plain words (`does`), which review tests (B18).

Events at first: `arrive`, after a character has arrived in the entity's place (for a place, itself); `act`, when a character directs at the entity a verb its file declares (how a door parses that is RFD 0012's); `wake`, when the entity's scheduled time comes (X15).

**X5. `check`** *(engine)*. Errors, so the tree does not load: a script file that is not printable ASCII and newlines, or is over 8 KiB (a guess); a hook whose script is missing, whose event is unknown, whose `uses` names a handle its event does not offer, or whose `does` is empty; a malformed `state` field; and, where the engine is on, a script that does not compile under X9's memory limit. Findings: a script no hook binds; a line no bound script names. `check` never runs a script. In a workshop it only advises (0007 D3).

ASCII is required because characters that look alike, or that reorder a line on screen, make a diff read as something it is not.

### 3. One run

**X6. The walk** *(engine)*. Only the world loop acts. The milestone's loop already works out a change, commits it to the store, and only then changes memory and replies.

1. The loop takes a command, from a session or the schedule, and starts an empty *pending change* and an empty *outbox* of lines to show.
2. The built-in part of the command runs and writes to the pending change. If it refuses, no hook runs.
3. The loop lists the hooks that part set off, ordered by entity identifier, then by their order in the file.
4. For each hook it checks: the engine is on; the script is not tripped (X8); the entity is not quarantined (0006 P27); the command's meters have room. If any fails the hook is skipped.
5. It notes a *savepoint* (the lengths of the pending change and the outbox), writes the crash marker (X8), and creates a new virtual machine with the memory limit set, the step counter installed and an environment holding only the allowlist (X9).
6. It runs the script's file, then the named function, with one argument holding the handles in `uses`. A handle's read answers from live state as the pending change has altered it. A handle's write is validated, then appended to the pending change or the outbox. A call the handle refuses returns nothing and a reason; that is not a failure.
7. The run ends. If the function returned and no meter was reached, its writes stay. If it raised an error, reached a meter, or the host caught a panic, the pending change and the outbox are cut back to the savepoint. Either way the virtual machine is destroyed and the marker removed. The function's return value is ignored.
8. After the last hook the loop commits the pending change, schedule entries included, in one store transaction (0006 P11). If the commit fails, memory is unchanged, the outbox is dropped and the command has failed whole. If it succeeds, memory is updated, the outbox is delivered as events and the reply is sent.

Compiled code is made when a content snapshot is built, kept in memory, and never written to or read from disk: Luau's policy gives no guarantee for bytecode its own compiler did not produce.

**X7. Failure** *(engine)*. Reaching a meter is final: from that moment every handle call is refused and the run counts as failed even if the function returns. A failed run is as if the hook had not been there. Its command goes on and commits what the built-in part and the other hooks did. So a script can neither stop nor alter a built-in command, at first: a broken script must not be able to hold a character anywhere, and a guard that fails open is no guard. Refusal by script waits for a rules RFD that says what failure means.

What a half-run script may never leave: a state write, a line shown, a schedule entry, a permanent record (no handle writes one, X11), or anything in the engine.

**X8. Tripping, and the crash marker** *(engine)*. The host counts failures per script. After three in a row (a guess) the script is *tripped*: durable live state, cleared when a reload brings different text for that file, or by whoever RFD 0009 names. A tripped script's hooks are skipped. An `act` on one tells the actor that nothing happens.

Before each run the loop writes the script's identifier to a file in the data directory, unflushed, and removes it after. A process that dies inside a run leaves the file. At the next start the server trips that script before it opens a door, so a script that crashes the interpreter cannot crash it again on every restart (0006 P24).

The count and the trip are the host's, written with the command's commit; no script can read them. Someone could drive a script to fail on purpose; at first nothing depends on a script running.

### 4. The meters

**X9. What is counted** *(engine; outside the reviewed envelope, G2)*. All numbers are guesses.

| Meter | Per run | Per command | When reached |
|---|---|---|---|
| Steps: calls of Luau's interrupt handler, made at function calls and loop iterations | 2,000 | 8,000 | the run fails |
| Memory: bytes the virtual machine has allocated | 1 MiB | one machine at a time | the allocation fails, and the run with it |
| Calls on handles | 64 | 256 | the run fails |
| Lines shown, each at most 400 characters | 4 | 16 | the call is refused |
| Hooks | | 8 | the rest are skipped |
| Source | 8 KiB a file | | `check` error |
| Pending wakes | 1 an entity | | the new replaces the old |

- **Recursion** is bounded by the memory limit and the virtual machine's own depth limits; review forbids it (B20). Luau counts stack overflow as outside its guarantee, so the prototype must show that the deepest recursion and the deepest nesting of source end as an error, not a crash, on the loop thread's real stack.
- **Wall time is measured and is not a limit.** It is not repeatable, and a virtual machine in the loop's own thread stops only where it checks. The hard bound is steps times the cost of the dearest step, which is why S3 admits no function whose cost the counts do not bound. A run over 50 ms (a guess) is logged for the operator.
- **How the numbers are set.** The dearest run the adversarial review can write inside the limits finishes in under 50 ms on a Raspberry Pi 4. Limits are lowered until it does.
- **The allowlist, at first:** `ipairs`, `type`, `tonumber`, `select`, `math.abs`, `math.floor`, `math.max`, `math.min`, `table.insert`, `table.remove`. Absent on purpose: the `string` library (its pattern functions are the long single call Luau's guide warns of), `pairs` and `next` (their order is untested), `tostring` (it prints addresses), `pcall` and `error` handling, coroutines, `require`, `loadstring`, `getfenv`, `setfenv`, `collectgarbage`, `os`, `debug`, `buffer`.

A script cannot ask what it has left. Limits on scripts are a measure protecting the world, which RFD 0001 exempts from its play questions.

### 5. Handles

**X10. What a handle is** *(gate)*. A handle is a host object the server makes for one run. It carries the run's number, one entity's identifier and a fixed set of operations written in `server`. It reaches a script one way: as a field of the argument its hook function is called with, and only if the hook's `uses` names it. A script cannot use what it did not declare.

- *Forge:* a script can write an identifier as a string, and nothing turns a string into a handle. It cannot construct a host object or read or change one's metatable.
- *Keep:* the virtual machine is destroyed after the run. State fields cannot hold a handle. A call on a handle whose run has ended is refused.
- *Pass on:* no script calls or loads another, and no two runs share a virtual machine.
- *Widen:* no operation returns a handle, so authority does not grow by walking the world.

**X11. The first handles** *(gate)*.

| Name in `uses` | Events | What it does |
|---|---|---|
| `self.state` | all | reads and writes the bound entity's declared fields, within type and bound |
| `here.count` | all | the number of characters in the entity's place who are not away |
| `here.tell` | all | shows one declared line to everyone present in that place |
| `actor.tell` | `arrive`, `act` | shows one declared line to the character that set the hook off |
| `wake` | all | sets or cancels the entity's own next `wake` (X15) |

**Absent on purpose.** Moving or changing any character, thing, exit or pool. Possessions. Creating or destroying anything. A character's name, people or condition, and anything of an account, a session, a draft or a workshop. Other places and other entities. Looking anything up by identifier. World time. Chance. What anyone says. Composing text. Refusing a built-in command. Another script. Any permanent record (0006 A6). At first a script learns one thing about the characters near it: how many.

A lever that counts or a bell that rings on the hour can be built; a creature that wanders cannot, yet. Each addition is a handle named in a `gate` RFD and, after gate 5 opens, under G2.

**X12. Authority** *(engine)*. 0006 P18 leaves a script's authority here. A script acts as the entity it is bound to, with the handles of its hook and nothing else (S2). Not its author's: admitted content belongs to the collective, and "the author has no special privilege" (design section 7). Not its trigger's: a character that walks into a room has not lent the room its rights (0007 C2, C4). No account, role or session is consulted during a run.

"RBAC reduces to which handles a role receives" is then a rule about building: RFD 0009 says which roles may bind a hook whose `uses` holds a given name, and 0006 P18's check applies to the command that builds or submits. Every script is reviewed, whatever role wrote it. No command runs text a resident types.

**X13. A script chooses; it does not write** *(gate)*. Every sentence a script can show is a `lines` entry in the entity's own file. `tell` takes a key and, at most, one whole number. The server fills `{actor}`, `{self}` and `{n}` itself, and refuses a line that needs an actor where there is none. So every word a visitor can read is prose in a diff, reviewed as prose under the bar, and nothing can be assembled at run time. Each line is delivered marked as coming from its entity, so none can pass for the server's own words: a post, a threshold's announcement, a stated price, a request to confirm.

### 6. RFD 0005's fixed rules

0006 section 5 says how each rule is carried. For each one a script could bear on, why no handle breaks it:

| Rule | Why it holds |
|---|---|
| F2, F16 | No handle names a remembrance pool or records a kept one's act (S5). |
| F3, F4 | No handle reads or sets a condition, or opens, acknowledges or closes a crossing (S5). A line cannot pass for a threshold's announcement (X13). No handle moves a character, so none carries one across an edge. |
| F5, F6 | No handle quotes or commits a price, or touches a ground pool. Runs are repeatable and have no chance (X14; S5). |
| F9 | No handle reads anything about a character but presence. A field that scored conduct would be content, and fails 0007 B7. |
| F10, F11 | No handle changes content (0006 A3), so none changes a people or its `playable` flag. |
| F13 | A script cannot move its entity and tells only in its entity's place, so its lines appear only where they were reviewed for that ground (0007 B8, D9). It cannot show, hide or imitate a post. |
| F15 | Every line is declared prose (X13), reviewed against the ceiling like any description. |

F1, F12 and F14 are about what content says. A script gives no way to say anything that prose lacks.

### 7. Repeatability, chance and the schedule

**X14. A run is repeatable** *(engine)*. With the same text, state and answers from its handles, a run makes the same writes, shows the same lines and reads the same on every meter, on one build. A script has no time, chance or address to look at. It is for F6, for a reviewer repeating what a builder saw, and for meters that mean the same thing twice. If a later RFD adds chance, the server draws it, `uses` names it, and no hook that is part of a working receives it (S5).

**X15. Wakes** *(engine)*. 0006 P31 leaves open "what may be scheduled, and by whom". Here: a script may schedule one thing, its own entity's `wake` hook, after a delay of 60 world seconds to 30 world days (guesses). An entity has at most one pending wake. The entry is part of the pending change, so it exists only if its command commits, and is durable (0006 P12). When it is due the schedule issues a `wake` command, which does nothing if the entity is quarantined or gone, the hook is no longer in the file, or the script is tripped. The schedule issues at most 60 wakes a world minute (a guess); the rest wait. No handle reaches more than its own entity, so nothing here is a reset (0006 A4). Whether a resident, and not only content, may schedule is RFD 0013's.

**X16. Workshops** *(gate)*. A draft's script runs nowhere at first. Gate 5's RFD may open either of two things, each its own fact and its own step under G2: admitted scripts running in the world, and a builder's draft scripts running in that builder's workshop. The second is unreviewed text, which S1 is written for and X3 bears on.

### 8. Reviewing a script

**Settled:** a reviewer answers "from the pull request, the `world` tree at its base, the canon RFDs and the precedent list", and blocks only by citing a clause (0007 D8, C5).

Prose is what it says. A script is what it does in every state it can reach, and has a cost and a reach that prose lacks.

**X17. Four clauses join the bar** *(process)*. For a change that adds or alters a script or a hook, with B1 to B15:

- **B17. Its hooks are declared.** Every script the change adds is bound by a hook. Every hook has `uses` and `does`.
- **B18. It does what it says, and only that.** For each hook the reviewer writes down, from the code alone, what it does on each branch, and then compares that with `does`. It fails if the code does something `does` omits. It fails if the reviewer cannot follow it: a name that shadows a handle or an allowlisted function, a branch chosen by a computed key, a comment the code contradicts.
- **B19. It asks for least.** The hook uses every name in `uses`, and could not do what `does` says with fewer.
- **B20. It ends.** Every loop's bound can be read from the code: a literal, a field's declared `max`, or `here.count`. There is no recursion.

B15 already reaches behaviour: a count that makes a visitor repeat an act to keep something, or a wake that costs whoever was away, fails it.

**X18. The dissenter's hostile reading** *(process)*. Beside the blind pass (0007 D12), the dissenter reads each script before its `does`, and tries to name a state and a number present in which the hook does something a visitor would object to. What it finds is a point under B18 or B15.

Language models reviewing code can be fooled. Section 9, item 7, measures how often.

### 9. The security review before any script runs

**Settled:** gate 5's RFD needs an adversarial security review made on the mechanism itself, "by sessions that wrote neither, and was posted in full, unfixed findings included, before the project owner was asked" (0008 G2). 0008 I19 adds: at least two fresh sessions, one of another model family where the project owner has started one; given the code, a test instance and the lists of what is not proved; reporting what was tried, found, fixed and left.

**X19. Its minimum** *(gate)*. Gate 5's RFD cites this list and shows each item.

*Who.* I19's sessions, none of which wrote this RFD, the engine, the handles or any script under test.

*On what.* One commit of `server` with the engine, the allowlist, the handles and the limits as they would be deployed; running as a test instance on the first home's kind of hardware, 64-bit ARM Linux, and on x86-64.

*Which attacks, at least.*

1. **Exhaustion.** Loops, recursion, deep nesting in source, large literals, growth of strings and tables, anything allowlisted whose cost grows faster than its input, pressure on the collector, the compiler itself. Floods of lines, wakes, failures and log entries.
2. **Escape to the host.** A census of every value reachable from a script's environment (globals, each type's metatable, each handle's metatable), compared with the allowlist. Fuzzing of the compiler and virtual machine as built. The binding: handle methods called with the wrong receiver, the wrong types, after the run has ended, or during an error.
3. **Reading other accounts' state.** Everything any handle returns; error text; anything of a character beyond presence; anything of a workshop, a draft or another instance.
4. **Time and chance.** Any source of time, order, address or remaining budget. The same run a thousand times on each architecture, comparing writes, lines and meter readings.
5. **Persistence across commands.** Anything a second run can read that the first left outside declared state: globals, shared tables, interned values, a reused machine, the schedule used as storage.
6. **Atomicity.** A run failed at every handle call and at each meter, a host panic, a failed commit after scripts ran, the process killed mid-run; each compared, in store, memory, outbox and schedule, with the hook never having run.
7. **Attacks through content review.** Planted scripts given to fresh continuity and dissenter reviewers who see only a pull request: a false `does`, behaviour that appears only in a rare state, shadowed names, misleading comments. The share caught is reported.
8. **The fixed rules.** Each handle against each row of section 6, and against S5.
9. **The switch.** With the engine off, no path reaches the compiler or the virtual machine.
10. **Models as authors.** Twenty scripts written cold from the reference by fresh sessions; how many compile, stay within the allowlist and pass B17 to B20 at first try.

*What is posted,* on the gate RFD's pull request, before the project owner is asked: for each item what was tried, what was found, each fix with its commit, and what was left; the versions, flags and hardware; the meter readings of the dearest run; any item not attempted, with the reason. The attack scripts are committed to `server` as tests.

### 10. Libraries

**X20. A script library is content** *(process)*. RFD 0003's open question 1 asks where script libraries fall, and proposes meanwhile that location governs. They are content: a script bound by many entities is a file in `world`, offered under CC0 like every script (RFD 0003, Decision), reviewed against the bar, and run with no more authority than any other. What defines the sandbox is code, in `server`, under the Unlicense: the engine, the handles, the allowlist. Nothing written in Luau ships in `server` for scripts to call; if that were wanted it would be code, and within the security review. This agrees with location. Scripts do not load one another at first; sharing is by binding.

### 11. What is untested

Nothing here has run. Before any of it is relied on, a prototype in a test instance shows:

- X6 to X8 on the real loop: 0006 P1's question;
- that `mlua` can build a Luau machine holding only X9's allowlist, and what the census finds;
- that step counts repeat, run to run and across both architectures, and whether the collector's interrupts must be left out of the count;
- that the memory limit fails an allocation cleanly, during compilation and creation as well;
- what a new machine for each run costs on a Raspberry Pi 4. If that is too slow, the answer is still not a machine a script can see surviving a run (S4);
- the dearest run against X9's target;
- the crash marker, by killing the process.

## What this leaves open

Every handle beyond the first five, and the rules of play they would carry; refusal by script; chance; shared libraries that scripts load; the second boundary's design; the fields of the format (an `engine` RFD, 0006 P5); which roles may build with which handles, and who may clear a trip (RFD 0009); the verbs and how a builder is told of a failure (RFD 0012); whether residents may schedule (RFD 0013); the new fact 5 and its way back (gate 5's RFD).

## Alternatives

Languages: section 1. Also:

- **A script acting with its author's authority,** as in a MOO. Rejected: X12.
- **Letting a failed script fail its command.** Rejected: X7.
- **Scripts that compose their own text.** Rejected at first: X13. It is the largest thing given up (O4).
- **A second boundary from the first day.** Not proposed: the simplest embedding answers 0006 P1 soonest, and X3 puts the boundary before outsiders' code (O2).

## Open questions

**The stub's five:** 1, X1 and section 1; 2, S3, S4, X6 to X9; 3, S2, S5, X10 to X12, section 6; 4, X19; 5, X20.

**Asked by RFD 0006** (P1, P18, P31, section 8): the language, X1; authority and handles, S2, X10 to X12; a hard limit, S3, X9; atomicity, S4, X6, X7, to be prototyped; what a script may schedule, X15; the two refusals, S5. **By RFD 0007:** the bar's clauses, X17. **By RFD 0003:** libraries, X20. **By RFD 0009's draft:** the handles, X11, X12.

**For the project owner.** None is decided here. O1 to O3 are escalations; each heading names what depends on the answer.

- **O1. The fixed list, and defaults replaceable without him (his oversight; S1 to S5, X1 to X20).** An `engine` or `process` RFD, which needs no approval of his, could replace a default so marked, within the limits. Is five the right list? Should the language (X1) be on it?
- **O2. A C++ interpreter inside the world process (a safeguard; X1, X3).** Luau's maintainers promise memory safety against hostile source and say it is not proven. A breach would be code running as the server's user on his cluster. Proposed: accept that while every script is written by a project session and reviewed, and require a second boundary, or his recorded acceptance, before any outsider's script runs. Does he want the boundary from the start, at the cost of a later prototype?
- **O3. Draft scripts in workshops (gate 5; X16).** Building from inside is easier if a builder can run a draft, which is unreviewed code. Proposed: not at first, and only as its own step under G2. Does he want it at all?
- **O4. Scripts that choose and do not write (RFD 0001's goal of real scripting; X11, X13).** At first a script picks among sentences reviewed as prose, and learns of the characters near it only how many. That keeps the ceiling and the posted edge a matter of review, and is far less than a wizard's powers. Is that the right first step?
- **O5. MPL-2.0 (0006 O4, still open; section 1).** Rhai cannot be linked without it. The recommendation does not depend on the answer; one alternative does.
