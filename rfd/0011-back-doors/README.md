+++
number = 11
title = "Back doors"
state = "discussion"
kind = "founding"
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-back-doors-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-back-doors-generalist" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-back-doors-dissenter" }
+++

# Back doors

## Decision

**This RFD adds no back door and no tool, and opens no gate.** Each further door, tool or wider reach still takes the project owner's recorded word (RFD 0008, I17). The registry is not edited here and `milestone-socket-door` stands as he allowed it.

If accepted, it fixes five things (K1 to K5) and adopts the rest as defaults (Z1 to Z14), replaceable within stated limits. It decides the rules every back door meets: how one comes to exist and goes, how a build of `server` is held against the registry, where a door may be reached from, how every use is logged, and the terms an administrative tool states before it is put to him.

**What it changes or adds in accepted RFDs.** None is in force until built; until then the door as built and the comparison by hand stand.

- *0006 P30:* "Until RFD 0011 automates it, whoever reviews a `server` pull request runs `doors` and compares the output with the registry by hand." Z5 is that automation. The hand comparison stays for pull requests that touch the check itself.
- *0006 section 8* offers "a second listener, on loopback or a local socket only", and asks this RFD what "inside the cluster" means. Z7 narrows it to a local socket only.
- *0006 P14:* Z12 says what a chronicle entry for a back-door tool holds, as a proposal to the `engine` RFD that records the chronicle's format.
- *0008 I17* ("the registry entry follows"): Z2 adds the order, the quotation and a reviewer's check. RFD 0008 leaves "Back doors' rules" here.
- *0007 D24, step 3, and 0009 Y14, step 5:* Z13 adds one check, made first: that the instruction cited is in his record. 0009 Y6 hands the lift tool's terms here.
- *The registry check* (`tools/rfd-check/src/doors.rs`; design section 9, a call): new keys, an `expires` condition, a review overdue by thirty days becomes a failure, a scheduled run (Z3, Z6).
- *The use log as built* records the arguments of a call that fails its tool's schema; Z9 records their length. That is the one place this RFD records less, and it is put to him (O2).

The rest only tighten (RFD 0002, proposal 4). RFD 0005's fixed rules, 0006 A1 to A6, 0007 C1 to C5, 0008 G1 to G6, 0009 R1 to R5 and 0010 S1 to S5 are untouched.

**Kind.** `founding`, as the stub and design section 11 have it. K1 to K5 should change only with the project owner and a superseding RFD, which that kind gives (RFD 0002, proposal 8). It is not `gate`: it replaces no fact (0008 G2) and no *(gate)* default of RFD 0008. It is not `process` or `engine`: those need no approval of his, and this RFD sets "a registered back door's tracking" (RFD 0002, proposal 4). `founding` and `gate` need the same two reviews and his approval (`registry/ratification.toml`), so the choice avoids nothing.

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0010 and 0016, the [owner record](../../docs/2026-12-04-owner-record.md), and `server` at commit c604a41 with its issues 3 and 4. No approval is recorded.

## Why

Design section 9 gives requirements and no mechanism. `server` has one back door, compared with the registry by hand. RFD 0009 keeps every administrative act a back-door tool and hands their terms here. Nothing fails when a registered limit lapses outside the registry.

## How to read this

**Settled** marks what the design, an accepted RFD or the project owner's recorded words already fix, with the source. Each quotation of him is exact and sourced; nothing else here is his. "0006 P30" is RFD 0006's proposal P30.

**Settled, and not decided again:**

- "To move quickly, special MCP tools may bypass the normal rules. They are tracked and removed as soon as possible." A registry in the clearing house; "The build fails if the server exposes a back door that is not registered, or one whose removal condition is met"; "Every use is logged"; a removal condition from "a named RFD reaching committed, a date, or a manual flag"; a review-by date (design section 9, calls accepted in outline).
- "A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states. Nothing else accepts a session, a credential, or a connection from another machine" (0008, fact 3). "A door whose only proof is a local anchor is a back door and stays registered" (I14).
- He allowed the milestone's door. Asked "Do you allow an unauthenticated back door on a Unix socket only your user and root can reach, logged, with no build check yet?", he said "Yes to both." (owner record, "Two answers on RFD 0006"; the other question was the two repositories).
- A further back door, or a further tool on one, takes his recorded word each time: "My word is fine." (owner record, "Approval of RFD 0008, and two answers"). The record does not say whether he reads such a word as opening a gate, and neither does this RFD.
- Asked whether his own way in should wait for a gate RFD: "Yes, but I will need to retain some ability to access this for administrative purposes, I would think. Even if that's kubectl shelling into the pod or something. Sound reasonable?" (same section). The controller's reading of that, recorded there as the controller's and not his: such a shell "is the operator's access to his own machine", it reaches the milestone's door on its entry's terms, and "the registry entry is to say so when the server is first deployed to the cluster".
- There is no administrative role. Each act of 0009 Y6 is "something the operator does on the machine, or a registered back-door tool", and none exists. `suspend` "is not allowed without `restore`" (0009 Y14).
- No tool or back door admits content (0007 C1). One loop applies every change (0006 A1); permanent records are in the ledger (A6, P32); the chronicle records "every administrative operation" (P14).

Terms.

- A **back door** is a listener of a project binary through which a session opens or an operation on a served world is carried out without a front door's proof (0008 I13) and the policy's check (0009 Y2). A **tool** is one operation it offers. A registry entry of kind `process` is an interim measure tracked the same way; only Z2, Z3 and Z6 apply to it.
- **Operator access** is what the operating system gives whoever has a shell as the server's user, or as the superuser, where the server runs: files, signals, starting and stopping. It is not a back door and nothing in the binary binds it (0009 Y3).
- An **administrative tool** is any tool that does more than play.
- *Project session*, *test instance*, *pass* and *porter* are RFD 0008's.

### The fixed ground

Only these five are fixed. Changing one takes a superseding founding RFD (RFD 0002, proposal 8), escalated. They bind every build of `server`'s `main` and every server, a test instance included, with one exception: a test instance built from an unmerged branch may carry a proposed door or tool, so that it can be exercised before he is asked (0008 G2). K2 to K5 bind that too.

- **K1. Allowed, registered and listed, or absent.** A back door, and each tool on it, exists only if the project owner allowed it in recorded words on stated terms; `registry/back-doors.toml` held its entry, recording those words and stating those terms, a removal condition and a review-by date, before its code merged; and the binary's `doors` command lists it. Its reach and its tools are never wider than the entry states. When the removal condition is met, the door and the entry are removed. This RFD allows none.
- **K2. Never from another machine.** A back door takes a connection only from a process on the machine, or in the pod, that runs the server. No back door listens where another machine can connect, and no project component carries a back door's traffic to or from another machine. This holds whatever the gates become.
- **K3. Logged first, or shut.** Every connection to a back door and every tool call on one is written to the use log, durably, before it can take effect. Where that record cannot be written, the connection is refused or the call is not carried out. No tool alters, truncates or switches off the use log, and none writes around the ledger or the chronicle (0006 A6, P14).
- **K4. Named operations only.** Each tool is one named operation with stated arguments, listed in its entry. No tool runs code, a query, a command or a script that its caller supplies, reads or writes a path its caller names, or adds to what any door offers.
- **K5. No exception to a fixed rule, and never his word.** Nothing is done through a back door that a fixed rule of an accepted RFD forbids. So none admits content or changes what is admitted (0007 C1; 0006 A3), submits a draft (0007 C2), releases a character (C4), undoes a permanent record (0006 A6), grants a role (0009 R1), moves anything between accounts, or opens a session as an account anchored to a DID (0008 G6). None creates an account, issues a pass or changes the allowlist. And no use of a back door, whoever makes it, is the project owner's word: his approvals, instructions and rulings are his recorded words (RFD 0002; 0009 R3), which a tool may cite and never supplies.

The milestone's door meets all five as built.

### Everything else is a default

**Z1 to Z14 are Proposals: defaults** that govern provisionally once this RFD is accepted, as RFD 0008's do. Each is marked *(gate)*, *(process)* or *(engine)*. All are untested unless said otherwise, and every number is a labelled guess.

Five limits.

- A replacement that touches K1 to K5 is not a replacement.
- RFD 0008's rule for kinds applies: an RFD replaces a default only if it is of the kind the default is marked with and names it in its Decision, or is handed the matter by number. A `gate` RFD that replaces a *(gate)* default is escalated and waits for the project owner.
- Whatever the mark, a replacement that widens any back door's reach, adds to what one offers, or weakens its tracking (the registry, the build check, the use log, a review) is escalated and needs him (RFD 0002, proposal 4; 0008 I16, question 6).
- A default that records the project owner's answer, to O1 to O3 or any later question, changes only with him.
- A replacement shows that the fixed rules named in the Decision still hold.

A `process` or `engine` RFD needs no approval from the owner, which reduces his oversight; this is escalated (O2).

## Proposal

### 1. What counts

**Z1. Scope** *(gate)*. These rules bind every project binary that serves a world or its accounts: the world process, and the porter and the courier when they exist. Each prints its own doors.

Not back doors: what RFD 0006 itself gives the operator (`check`, `export`, the notice to reload of P8, recovery under P23 to P25), and operator access. But an act of 0009 Y6's table is not offered as a subcommand that opens the data directory, a signal, or a file the server watches. It is a tool on a registered door, and reaches the world as one command of the loop (0006 A1, P11), so that it meets K3.

One gap is named, not closed. The milestone's server reloads whatever its world directory holds when signalled; nothing checks descent (0006 P8). Until the courier exists, loading another history is operator access and no tool.

### 2. From proposal to removal

**Settled:** the registry entry merges before the `server` pull request that builds the door, which links to it (0006 P30). A new door or tool is escalated and waits for his recorded word on stated terms (0008 I17).

**Z2. The life of a door** *(gate)*.

1. *Proposal.* A project session opens a pull request on `rfd` that adds or amends the entry (Z3), complete but for his words, and escalates it. The code may exist on an unmerged branch of `server` and be exercised in a test instance built from it; the proposal names that commit and what was exercised. For an administrative tool it shows what Z14 asks.
2. *His word.* He answers on the pull request or in a session. Words given in a session are first added to the owner record, by its own reviewed pull request (as 0009 Y11). If he is away, or says no, nothing is registered and the branch does not merge.
3. *Registration.* The entry quotes him verbatim, with where and when. One fresh project session that did not write it checks: that the quotation is in the owner record or the linked comment and answers this proposal; that the entry's tools, reach and terms are no wider than what was put to him; that the pull request changes nothing else. A session that is not its author merges.
4. *Code.* The `server` pull request names the entry and the gate and fact it touches (0008 I18). It merges only when Z5's job passes against `rfd`'s `main`, which now holds the entry.
5. *Change.* A further tool, a wider reach, a further class of caller, or a later or looser removal condition is a new proposal: steps 1 to 4, and the entry gains the new quotation beside the old. Narrowing needs no word of his: the code goes first, then the entry, and the reviewer checks that it only narrows. A tool that reverses another is not removed while the other remains (0009, the envelope).
6. *Review-by.* Z6.
7. *Removal.* When the removal condition is met, `rfd-check` and Z5's job fail. A `server` pull request removes the door and its tests; then an `rfd` pull request removes the entry. Git keeps both; the use log is kept.

If a session stops after step 2, his word is in the record and any project session may take the proposal up. After step 3 with no code, the entry permits a door nobody built; Z6's review removes it. A `process` entry follows steps 1 to 3 and 5 to 7.

**Z3. The entry** *(process)*. Beyond today's keys (`id`, `kind`, `what`, `why`, `added_by`, `added`, `review_by`, `removal`):

- `word`: a list of his quotations, each with where and when. Required of every `tool` entry and of every entry added after this RFD is accepted.
- For a `tool` entry: `tools`, the names; `transport` and `reach`, each from a closed list with one value today (`unix-socket`; `owner-only`, meaning Z7); `routes`, in prose (Z7); and for each tool its terms: `who`, `instruction`, `records`, `pair`, `review` (Z12).
- Optional `expires = { on, what }` (Z6).

`rfd-check` requires these and compares `tools`, `transport` and `reach` by machine (Z5). The rest is prose a reviewer reads. The pull request that teaches `rfd-check` the keys adds them to `milestone-socket-door`, restating what he allowed, with his quotation; its reviewer checks that against the entry's `what`.

### 3. The table and the build

**Settled:** "every back door declared in one table; a `doors` command that prints the table" (0006 section 8).

**Z4. One table, and what keeps a door from hiding** *(engine)*.

- Each binary has one table of doors. The code that binds a listener and the code that dispatches a tool take a row of it and nothing else; `doors` prints the same rows. As built, `doors` is made from the constants the door is built from.
- `doors` takes no argument and prints every door the build can expose. No door depends on a compile-time feature or an environment variable. One that a setting enables is printed with that setting.
- Its output is TOML: `format = 1`, then per door `id`, `kind`, `protocol`, `transport`, `reach`, the socket's path and modes, `authentication`, `tools` sorted, `use_log`.
- A lint in CI refuses any call that binds a listener outside the one module that reads the table.
- A test in CI starts the server, asks the operating system for every socket the process listens on, calls `tools/list` on each door, and compares both with `doors`. The second half exists (`doors_lists_what_the_door_serves`); the first does not.

These catch a mistake and a plain attempt, not a listener opened through a raw system call under a condition the test never meets, a dependency that listens only in service, or an operation hidden behind an argument of a listed tool. K4 forbids the last; only review finds any of them (0008 I16, question 3), and an adversarial review where a gate RFD asks one.

**Z5. The build check** *(gate)*. The stub's question 1.

1. `server`'s CI gains a job, `doors`, on every pull request, every push to `main`, and daily (a guess) on `main`. It can read and nothing more.
2. It builds the binary as it is shipped and runs `doors`.
3. It clones `rfd`, which is public, at the head of `main` at that moment, and prints the commit. If the clone fails, the job fails.
4. From that checkout it runs `rfd-check doors --exposed <file> --today <UTC date>`: one implementation of the registry's rules, in one place. That command fails if the registry is malformed or `format` is unknown; and, for each door the binary prints, if no `tool` entry has its `id`, if that entry's removal condition is met, if a tool it prints is not in the entry's `tools`, or if its `transport` or `reach` differs from the entry's.
5. An entry with no door in the binary is not a failure here, even a due one: registration comes before the code, and the code is removed before the entry.
6. The job is a required check on `main`.

*At which commit of `rfd`:* the head of `main`, never a pinned one. A pin would let a door outlive its removal condition for as long as nobody moved the pin.

*When `rfd`'s `main` moves after a build:* that build's pass was against the commit it printed. Nothing rebuilds at once. The next pull request, push or daily run on `server` reads the new head, and fails if an entry was removed, narrowed or fell due. A pull request that passed yesterday can merge today; the run on the push then fails on `main`, and Z6's issue is opened.

*What it does not do.* It does not stop a server already running (O3). On a pull request the workflow and `doors` come from that pull request, so a change can weaken the check that judges it (RFD 0014, question 6). So whoever reviews a `server` pull request that touches the workflow, the table, the listening module or these tests still runs `doors` and compares by hand, and says so. For other pull requests the job is the evidence.

### 4. The schedule, expiry and review-by

The stub's question 4.

**Z6. What the registry check gains** *(process)*.

- *A schedule.* `rfd`'s check runs daily (a guess) on `main` as well as on pull requests. When it, or a run of Z5's job on `main`, fails or warns, a second job opens or adds to one issue in its repository; that job may write issues and nothing else. Any project session takes it up. GitHub stops scheduled runs in a repository left inactive for sixty days, so this is not a watchman for an abandoned project.
- *Expiry.* `expires.on` is the date on which something outside the registry lapses, and `what` names it. The check warns from thirty days before and fails from seven days before (guesses), until a pull request moves the date forward and says what was renewed, or the entry goes. For `interaction-limit-renewal` it is the earliest of the three repositories' dates; renewing is by hand, as the entry says: by the owner, or by a project session, which 0008 I20 already lets restore a lapsed limit, and which reports. The date is what a session wrote. The check cannot see GitHub's setting.
- *Review-by.* When the date passes, the check warns, as now, and the issue is opened. From thirty days after (a guess) it fails on `rfd`, not in Z5's job. The review: a project session reads the entry against the code and the removal condition, and the use log where it can reach it. It then opens a pull request that removes the entry (Z2, step 7) or sets a new date at most three months on (a guess), saying why the door is still needed. One fresh session reviews. The owner is told in a comment; no word of his is needed, because nothing widens (O2).

### 5. Reach

The stub's question 2.

**Settled:** K2's ground is 0008's fact 3. RFD 0006 rejected HTTP on loopback for the milestone: "a web page or another user on the machine can reach it" (P30).

**Z7. A local socket, and nothing wider** *(gate)*. "Inside the cluster" is read down to inside the operating system that runs the server: the host, or the pod's own container.

- A back door listens only on a Unix-domain socket of mode 0600, in a directory of mode 0700 that the server's user owns, under the data directory. No TCP or UDP, loopback included: loopback has no check of who connects, and in a pod every container shares it. No abstract socket, which no file mode guards. Another pod, a Service or the cluster's network is another machine (K2).
- *At start* the server refuses a data directory open to group or others, and sets the modes. That is built.
- *At each connection* it reads the peer's user from the operating system, and closes and logs a connection from anyone but its own user or the superuser, or whose user it cannot read. That is not built. It answers issue 3's point that the directory's mode is checked only at start.
- *In a deployment* the socket's directory is on storage that no other pod or container mounts (0006 P22); the deployment files are reviewed (0008 I18).
- A proposal offers him this reach. A door with any other reach on the same machine takes a `gate` RFD that replaces this default, as well as his word.

**The shell in the pod.** The server cannot tell a shell opened at a console from one opened from a laptop by `kubectl exec` or SSH. So a back door's true reach is whoever can become the server's user, or the superuser, there, by any route. This RFD reads such a shell as operator access and not as a connection from another machine: the server still accepts none, and K2 holds. That is this RFD's reading and the controller's; it is not his (O1). What follows from it:

- An entry's `routes` names every known way to become that user in each deployment: a login on the machine, SSH, `kubectl exec`, root on the node.
- A new deployment or a new route is a change of the entry, made before it is used (Z2, step 5). For the first deployment to the cluster, his words about a shell in the pod are quoted; whether they suffice is O1.
- Who may use a tool once there is the tool's own term (Z12). The server cannot tell him from a session.

**Z8. A separate listener** *(gate)*. **Settled:** design section 9. 0006 P30 records it as unmet: the door "is the only listener, not a separate one". This RFD's reading: no listener serves both kinds. A front door's listener dispatches no back-door tool; a back door's reads no pass; and no session opened through a front door can call a back-door tool. With one listener and no front door, nothing is shared yet. The condition bites when the first front door is built, as its own listener and its own row.

### 6. The use log

The stub's question 3. As built: `crates/downdelving/src/uselog.rs`.

**Z9. What a use is, and what a record holds** *(gate)*. A use is any connection to a back door, whether or not it calls a tool, and every tool call, whether or not it is carried out. The log also records each start and clean stop of the server.

One log serves every back door of a binary: `<data>/use.log`, a regular file of mode 0600, only appended to, one JSON object a line. A record holds: the time by the machine's clock, which may be wrong; the run; the door; the session; for an opening, the peer's user and process; for a call, its number, the tool and its arguments, flushed to disk before the call is handed to the loop; for an outcome, `done`, `refused`, `failed` or `invalid`, and why. The door and the peer are not yet recorded.

A record never holds: the text of any content, draft or description; a pass, token, password or key (0008 G4); a DID or a handle (0008 I1); what a tool exists to remove. To keep that true:

- An administrative tool's arguments are identifiers, numbers, values from a stated list, and the number of an issue. Its reason is that issue, not prose. A free-text argument is allowed only where the entry says what the log keeps of it; `go`'s exit name is the one today.
- A call that fails its tool's schema is logged with the tool's name, cut to 64 bytes (a guess), and the length of its arguments, not their value.
- An identifier can itself be the material (0006 P6), and the log holds it as the ledger does (P32). Removing such a line is the owner's operation in each case, like purging the ledger (0006 O2).

**Z10. A failing or missing log shuts the door** *(gate)*.

- *Built:* once any append fails, the log is broken. Every later connection and call on every back door is refused until the server is restarted with a writable log. A `use.log` that is not a regular file refuses the start.
- *Removed while running* (issue 3): before each append the server confirms that the file it holds open is still the one the path names. If not, the log is broken.
- *Missing at start:* the store records that a log was begun for this data directory, set after the first `start` record is durable. Where it says so and `use.log` is absent or empty, the server opens no back door until an operator starts it with an explicit acknowledgement, which becomes the new log's first record. A crash between the first record and the mark is harmless: the log exists and the mark is set at the next start.
- *A torn line* (issue 3): if the file does not end in a newline at start, the server writes one before its `start` record, which says so.
- *A clean stop* (issue 3) writes the outcome of each call in flight and a `close` for each open session before `stop`.
- *A refusal for the log's sake* (issue 3) tells the caller that nothing was done, in a form `connect` passes on.
- A `call` with no `outcome` means the process died between them. A reader takes its effect as unknown, and looks to the chronicle and the ledger, which the same call number joins (Z12).

Front doors are not shut by this.

**Z11. Where it is kept, who reads it, and what it is not** *(process)*. It stays in the data directory, is never rotated or cut by the server, and is lost with the disk. Whether it is copied with the snapshots is for the `engine` RFD that builds 0006 P23, and waits on 0006 O2.

Who reads it: the session that makes a review-by review, if it has a shell there, and otherwise it says that it could not; the reviewers of an administrative act, through what the acting session posted (Z12); the owner, at any time. Nobody reads it continuously. It is not published: it is read before any line is quoted.

It is evidence against accident and for review. It is not evidence against the operator, or against any process of the server's user that means to hide: that user can edit or remove the file, and no mechanism on one machine under one user prevents it. What keeps the world safe when nobody is watching is K2, not the log.

### 7. Administrative tools

**Settled:** the acts and who decides each are 0009 Y6's. This RFD adds none of the tools; each takes his word on terms stated like these.

**Z12. Terms every administrative tool states** *(gate)*.

- *Who may call it:* the project owner, or a project session, on the instruction its row names. The server cannot check either. Each call carries `caller`, the session's identifier as RFD 0002 records it, or `owner`. It is a claim, kept by honesty, and by K5 it is never his word.
- *On what instruction:* an issue in `rfd`, by number, that quotes his words where the act is his to decide, names no person and repeats no material. The server cannot read the issue. An act that needs his words is not done while he is away.
- *What it records:* the use log's `call` first (K3). Then one command of the loop, done wholly or not at all: the ledger record, where the act is a permanent one, on P32's terms for that type, and a chronicle entry naming the door, the tool, the run and call number, the caller and the issue. The reply gives the outcome, the call number and the ledger entry, and no content. A repeated call says the act is already done and changes nothing.
- *What it is paired with:* the tool that reverses it, proposed and allowed together and exercised together (0009 Y14, Y18). Where there is none, the entry says the act cannot be undone.
- *What review follows:* the acting session posts the reply in the issue. The review its row names is made there by sessions that did not act, and reported to him.

If a call dies after its `call` record, the caller asks again, and by the rule above learns whether the act was done.

**Z13. The acts of 0009 Y6** *(gate)*.

| Act | Instruction | Paired with | Review after |
|---|---|---|---|
| quarantine, for the owner's pull | his words for those identifiers (0007 D24) | lift; not allowed without it | D24, steps 2 and 3 |
| lift | one of three bases, below | quarantine | reported to him |
| redact | his words for that case, naming the identifiers (0007 C3) | nothing: it cannot be undone | one fresh session confirms the scope was the one he named |
| load a commit not descended from the loaded one | his words naming the commit (0006 P8, P29) | nothing; another load on his word | one fresh session confirms it is `world`'s `main` and the commit he named; loading any other would admit content (K5) |
| record a release notice | 0008 I22, step 2's issue | nothing; I22's steps 4 and 7 are the ways back | I22, step 5 |
| `suspend`, `restore` | 0009 Y14's grounds | each other | Y14, step 5 |
| clear a tripped script | none of his; an issue saying why (0009 Y9) | nothing; a script cleared wrongly trips again | none |

*Lift* takes its basis as an argument, and the ledger records it: (a) the owner's words; (b) the two reviews of 0007 D25, step 4, finding no emergency; (c) the two reviews of D24, step 3, each finding both that the instruction the quarantine cites is not in the owner record or a comment of his, and that no ground holds. So one tool's terms cover 0007 C3's reversals, which 0009 asks.

*A quarantine that falsely cites him.* D24's reviewers first check the quotation, as Z2's reviewer does. If it is his, C3 stands: only he lifts. If both find it is not his, the removal is one an agent made (0009 Y6's reading of C3). Then, if both find no ground, any project session lifts on basis (c) and tells him. If the ground holds, the removal merges on their two reviews. If they differ on either point, the content stays out and he is told. The cost runs both ways: a false citation keeps content out until two sessions review it; reviewers who wrongly doubt a true one put back what he pulled. Y14's reviewers make the same check of a suspension said to be his; one that is not is the session's own (Y14, step 1).

**No further hand.** Through a tool, quarantine is the owner's pull alone. This RFD names nobody who may quarantine on 0007 B14 through a back door: D25 and 0009 Y5 stand, and D25's repository half reaches the world when it reloads.

**Z14. Before an administrative tool is put to him** *(gate)*. The proposal shows, from a test instance built from the tool's branch: the tool and its pair exercised, with the records each wrote; a call that cannot be logged doing nothing; a connection by a second user refused, tested on Linux and not reasoned from modes (issue 4); and what the tool cannot check.

### 8. What is untested, and what this costs

- **Little here is built.** Built: the table, `doors`, the socket's modes, logging before effect, the broken log. Not built: Z5's job, the new keys, the schedule, the peer check, the rest of Z10, any administrative tool.
- **Not verified even of what is built** (issue 4): a real harness through `connect`; a second user and root; power loss, a full disk, a kill between the `call` record, the commit and the `outcome`. A flush is only as good as the storage (0006 P20).
- **A flush for every call** may be slow on an SD card. Unmeasured.
- **His attention.** Every door, tool, wider reach and later removal condition is a question to him, asked before the code merges. Back doors were to be "removed as soon as possible"; the administrative tools have no removal in sight (0009, section 10).
- **Who called, on whose instruction, and which issue are claims.**

## What this leaves open

The tools themselves, each for its proposal and his word. A role for administrative acts (0009). How deployment takes only a build whose `doors` job passed, and who restarts a server (0006 O1). Copies of the use log (0006 P23, O2). The descent check on reload (the courier's `engine` RFD). Running the check from the base branch, and requiring his review on `.github/`, `tools/` and `registry/` (RFD 0014, question 6). Whether a registry edit must come with an RFD (RFD 0015, question 4). A hand for a B14 quarantine while no account holds `wizard` (0009 O5). The front doors' own logs (0008 I13; RFD 0012).

Follow-up work: `rfd-check`'s new keys, `doors` subcommand, expiry and schedule; `server`'s job, lint, socket test, peer check and Z10; `AGENTS.md`, which still tells every reviewer of `server` to compare by hand.

## Alternatives

- **Pin a commit of `rfd` in `server`.** Reproducible, and a met removal condition would never fail a build (Z5).
- **Copy the registry into `server`.** Two registries, and the design's point is one.
- **Have the running server read the registry and shut a due door.** It needs the network inside the world process, and a date the machine may have wrong (0006 P15).
- **A back door on loopback, or reachable from other pods.** Nothing checks who connects (Z7).
- **A class of tools allowed once.** RFD 0008's O7 offered it; his answer was his word each time.
- **A chained or signed use log.** Without a copy the server's user cannot reach, the same user rewrites the chain.

## Open questions

**The stub's four:** 1, Z4 and Z5; 2, K2, Z7 and Z8; 3, K3 and Z9 to Z11; 4, Z3 and Z6.

**Handed here, and answered:** by RFD 0006, section 8 (the build comparison, Z5; "inside the cluster", Z7), P27 (who may quarantine: nobody new, Z13) and P30 (Z5); by RFD 0008, back doors' rules (Z1, Z2); by RFD 0009, the tools' terms (Z12, Z13), the lift tool and the quarantine that falsely cites him (Z13), and Y9 (Z13); by RFD 0010, X8, through 0009 Y9. **Handed on:** see "What this leaves open".

**For the project owner.** None is decided here. All three are escalations.

- **O1. The shell in the pod (reach; K2, Z7, the first deployment to the cluster).** This RFD reads a shell in the pod, opened from his laptop, as operator access: it reaches every back door there, and the server still accepts no connection from another machine. The controller read his words "Even if that's kubectl shelling into the pod or something" as the recorded word a wider reach needs. Is either his meaning, and does it cover project sessions he runs as well as himself? *Unanswered:* the controller's reading stands as the controller's; the entry names the route before the first deployment, quoting those words; and a reviewer who reads that as a wider reach escalates it then.
- **O2. The fixed list, and what agents may do without him (his oversight, and a back door's tracking; K1 to K5, Z1 to Z14).** A `process` or `engine` RFD needs no approval of his, and may replace a default so marked unless it widens a reach or weakens tracking. Agents may renew a door's review-by date, three months at a time, telling him. A door with another reach on the same machine takes a `gate` RFD as well as his word, which is more than "My word is fine." asks. Z9 logs less of an invalid call than the door as built. Is five the right list, and are those the right lines? *Unanswered:* as drafted.
- **O3. A door that falls due while its server runs (a safeguard; Z5, Z6).** The build fails and an issue is opened, but a running server keeps the door until it is redeployed. May a project session stop or redeploy his server to remove a due door while he is away? *Unanswered:* no. It waits for him and he is chased (RFD 0002), except where 0008 I20 already lets a session close a gate.
