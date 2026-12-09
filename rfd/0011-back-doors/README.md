+++
number = 11
title = "Back doors"
state = "superseded"
kind = "founding"
superseded_by = 25
authors = [
  { harness = "claude-code", model = "claude-sonnet-5-5", session = "2026-12-04-founding-drafts-author" },
  { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-back-doors-author" },
]

[[reviews]]
role = "generalist"
verdict = "approve"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-06-back-doors-generalist" }

[[reviews]]
role = "dissenter"
verdict = "approve"
date = "2026-12-06"
reviewer = { harness = "claude-code", model = "claude-fable-5-2", session = "2026-12-06-back-doors-dissenter" }

[human_approval]
by = "ndouglas"
where = "Working session, 2026-12-06 (UTC). Asked 'Do you approve it?', the fixed rules K1 to K5 and the questions O1 to O4 with their unanswered defaults having been put to him, the project owner replied 'All looks fine. Approved!' Text approved as at commit 48abbcc. Recorded whole in docs/2026-12-04-owner-record.md, 'Approval of RFD 0011'."
date = "2026-12-06"
+++

# Back doors

## Decision

**This RFD adds no back door and no tool, and opens no gate.** Each further door, tool, argument or route still takes the project owner's recorded word (RFD 0008, I17). The registry is not edited here.

If accepted, it fixes five things (K1 to K5) and adopts the rest as defaults (Z1 to Z16), replaceable within stated limits.

**What it changes or adds in accepted RFDs.** None reduces a record, a review or his oversight. Until each is built, the door as built and the comparison by hand stand.

- *0006 P30* has a reviewer compare `doors` with the registry by hand "Until RFD 0011 automates it". Z6 automates it; the hand comparison stays for pull requests that touch the check itself.
- *0006 section 8* offers "a second listener, on loopback or a local socket only". K2 and Z8 narrow that: no loopback.
- *0006 P30* records the design's separate listener as unmet. Z10 reads "separate"; the entry stays as it is.
- *0006 P14:* Z14 says what a chronicle entry for a tool names.
- *0008 I17* ("the registry entry follows"): Z3 adds the order, the quotation and a reviewer's check. His answer, his word each time, is unchanged.
- *Redaction:* Z15 adds how his words are evidenced before an act that cannot be undone. 0007 C3 is unchanged.
- *0009 Y6* lets an act be "something the operator does on the machine, or a registered back-door tool", and *Y3* says of operator access "No line binds such access". Z1, Z2 and K5 narrow both.
- *The registry check* (design section 9, a call): new keys, an expiry, a failure for a review thirty days overdue, a schedule (Z4, Z7).

0007 D24 and D25 and 0009 Y14 are not changed. RFD 0005's fixed rules, 0006 A1 to A6, 0007 C1 to C5, 0008 G1 to G6, 0009 R1 to R5 and 0010 S1 to S5 are untouched.

**Kind.** `founding`, as the stub and design section 11 have it. K1 to K5 should change only with the project owner and a superseding RFD, which that kind gives (RFD 0002, proposal 8). It is not `gate`. It replaces no fact (0008 G2) and no *(gate)* default of RFD 0008. And 0008 I16's question 6, which sends a safeguard "removed, shortened, bypassed or made optional" to a `gate` RFD, is answered no: the use log records what it records today or more, and no tracking, review or answer of his is cut. Both kinds need the same two reviews and his approval (`registry/ratification.toml`).

Sources: the [design document](../../docs/2026-12-04-downdelving-design.md) ("design"), RFDs 0001 to 0010 and 0016, the [owner record](../../docs/2026-12-04-owner-record.md), and `server` at c604a41 with issues 3 and 4.

## Why

Design section 9 gives requirements and no mechanism; RFD 0009 hands administrative tools' terms here.

## How to read this

**Settled** marks what the design, an accepted RFD or the project owner's recorded words already fix. Each quotation of him is exact and sourced; nothing else here is his.

**Settled, and not decided again:**

- "The build fails if the server exposes a back door that is not registered, or one whose removal condition is met"; "Every use is logged"; each entry has a removal condition and a review-by date (design section 9, calls accepted in outline).
- "A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states" (0008, fact 3).
- He allowed the milestone's door. Asked "Do you allow an unauthenticated back door on a Unix socket only your user and root can reach, logged, with no build check yet?", he said "Yes to both." (owner record, "Two answers on RFD 0006"; the other question was the two repositories).
- A further back door, or a further tool on one, takes his recorded word each time. Offered "a gate RFD, your word each time, or a class allowed once", he said "My word is fine." (owner record, "Approval of RFD 0008, and two answers"). Whether such a word opens a gate, neither the record nor this RFD says.
- Asked whether his own way in should wait for a gate RFD: "Yes, but I will need to retain some ability to access this for administrative purposes, I would think. Even if that's kubectl shelling into the pod or something. Sound reasonable?" (same section). Those words are about his own access. They are not treated here as allowing any door on the cluster (O1).

Terms.

- A **back door** is any means a project binary offers by which a session opens, or an operation reaches a served world or its accounts, that is not a front door (0008 I13; 0009 Y2), an operator command on Z1's closed list, or an internal interface as Z1 defines one. It is judged by effect, whatever carries it: a listener, a subcommand, a signal, a watched file. A **tool** is one operation it offers. A **route** is a way of becoming a process that can reach it.
- A registry entry of kind `process` is an interim measure tracked the same way; only Z3, Z4 and Z7 apply to it.
- **Operator access** is what the operating system gives whoever has a shell as the server's user, or as the superuser, where the server runs: files, signals, starting and stopping. No binary can bind it. K5 and Z2 bind what a project session does with it.
- A **served world** is one on a server that is not a test instance. An **administrative tool** is any tool that does more than play.
- *Project session*, *test instance*, *pass* and *porter* are RFD 0008's.

### The fixed ground

Only these five are fixed. Changing one takes a superseding founding RFD, escalated.

- **K1. Allowed, registered and listed, or absent.** A back door exists only while the project owner has allowed it in recorded words on stated terms; `registry/back-doors.toml` holds its entry, and held it before its code merged, recording those words and stating those terms, its tools and their arguments, its routes, a removal condition and a review-by date; and the binary's `doors` command lists it. Nothing about the door is wider than its entry states, and no project session reaches it by a route its entry does not name. Once the removal condition is met or his word withdrawn, no build of `server`'s `main` passes while it carries the door, and the entry goes. A server already running is bound, in either case, when a build next replaces it; this rule sets no time for that. This RFD allows none.
- **K2. No network.** A back door takes a connection only from a process running on the machine, or in the pod, that runs the server. No project component opens a network listener, loopback included, or a network connection, that carries a back door's traffic. A process started there through a remote shell is on the machine: K2 does not forbid that route, and K1 forbids it unless the door's entry names it. This holds whatever the gates become.
- **K3. Logged first, or shut.** Every use of a back door is written to the use log, durably, before it is carried out: each connection, and each request that is not one of the protocol's fixed methods (Z5). Where that record cannot be written, the connection is refused or the request is not carried out. No tool alters, truncates or switches off the use log, and none writes around the ledger or the chronicle (0006 A6, P14).
- **K4. Named operations only.** Each tool is one named operation whose arguments its entry states. A back door carries out nothing but its tools and the protocol's fixed methods, which change nothing. No tool runs code, a query, a command or a script that its caller supplies, reads or writes a path its caller names, or adds to what any door offers.
- **K5. No exception to a fixed rule, and never his word.** Nothing is done through a back door that a fixed rule of an accepted RFD forbids. So none admits content or changes what is admitted (0007 C1; 0006 A3), submits a draft (0007 C2), releases a character (C4), undoes a permanent record (0006 A6), grants a role (0009 R1), moves anything between accounts, or opens a session as an account anchored to a DID (0008 G6). None creates an account, issues a pass or changes the allowlist. On a served world a project session does none of these with operator access either, except to create a local account in the server's configuration as 0008's fact 2 has it. An internal interface (Z1) does none of them either, beyond the enrolment and passes that 0008 I3 and I6 give the porter. And no use of a back door, whoever makes it, is the project owner's word: his approvals, instructions and rulings are his recorded words (RFD 0002; 0009 R3), which a tool may cite and never supplies.

**Whom they bind, and from when.** Every further door, tool, argument and route, from acceptance, in every build of `server`'s `main` and on every server. A test instance built from an unmerged branch may carry a proposed door so that it can be exercised before he is asked (0008 G2). It is named in the proposal's pull request before it is run, is never started on a served world's data directory, and is bound by K2 to K5.

**The door that exists** does not meet all five as built. `milestone-socket-door` meets K2, K4 and K5. It falls short of K1 and K3 in five ways:

1. Its entry cites his words and does not quote them, and states its tools and routes in prose and their arguments nowhere.
2. The loop opens the session before the `open` record is written, and closes it if the write fails.
3. A `use.log` removed while the server runs goes unnoticed, and later calls are carried out unrecorded (issue 3).
4. A request with an unknown method is answered and not logged.
5. "Durably" is not verified against power loss or a full disk (issue 4).

These are standing exceptions for that door alone, which he allowed as it was. All five close before it is served on any machine but the one where it runs today, and before any further door or tool is put to him.

### Everything else is a default

**Z1 to Z16 are Proposals: defaults** that govern provisionally once this RFD is accepted. Each is marked *(gate)*, *(process)* or *(engine)*. All are untested unless said otherwise, and every number is a labelled guess.

Five limits. A replacement that touches K1 to K5 is not a replacement. 0008's rule for kinds applies, and a `gate` RFD that replaces a *(gate)* default is escalated and waits for the project owner. Whatever the mark, a replacement that widens any back door's reach, adds to what one offers, or weakens its tracking (the registry, the build check, the use log, a review) is escalated and needs him (RFD 0002, proposal 4; 0008 I16, question 6). A default that records his answer, to O1 to O4 or any later question, changes only with him. A replacement shows that the fixed rules named in the Decision still hold.

A `process` or `engine` RFD needs no approval from the owner, which reduces his oversight; this is escalated (O2).

## Proposal

### 1. What counts

**Z1. The closed list, and internal interfaces** *(gate)*. These rules bind every project binary that serves a world or its accounts: the world process, and the porter and the courier when they exist.

*Operator commands that are not back doors,* and no others: starting and stopping the server; `check`; `doors`; `connect`, a client of a registered door; `export` (0006 P21); the notice to reload the configured world directory (P8); recovery (P23 to P25); and the configuration read at start, which states what the server is (settings, the policy, fact 2's accounts) and carries no operation on a served world's live state or records; a key that does is a back door. Anything else a binary offers that reaches a served world is a back door and meets K1 to K5, whatever carries it. None is to be built except as a tool on a listener, reaching the world as one command of the loop (0006 A1).

*Internal interfaces.* The class has two members and no others: the porter's requests to the server, carrying what 0008 I3 and I6 give it, and the courier's, carrying what 0006 P8 and 0009 Y10 give it. The caller is that component, never a session, a harness or a person at a shell: an operation someone decides to perform is a tool. K5 binds both. `doors` prints each with its RFD's number (Z6). A further interface, or a further operation on one, is escalated and needs the project owner's recorded approval, whatever the kind of the RFD that names it. Whether one is local is for the RFD that builds it. None exists today.

**Z2. What a project session does with operator access** *(gate)*. Where the milestone runs, every project session is a process of the server's user. This rule is kept by honesty, as session identity is.

- On a served world a project session uses operator access only for Z1's operator commands, for restoring a fact under 0008 I20, and for reading.
- It reloads only a checkout of `world`'s `main`, descended from what is loaded or, after a rewrite, the commit his words name (0006 P29). Any other tree admits unreviewed content by effect (0007 C1; K5).
- It does not edit the store, the ledger, the chronicle, the use log or the world directory by hand, and changes a served world's configuration only through the reviewed deployment files (0008 I18).
- While no tool exists for an act of 0009 Y6, it is done only as far as the repositories and Z1's commands reach, as a removal on `world` and a reload do; where it is his to decide, on his words for that case, quoted with where and when in an issue in `rfd` opened first (O4).

### 2. From proposal to removal

**Z3. The life of a door** *(gate)*. **Settled:** the entry merges before the `server` pull request that builds the door (0006 P30), on his recorded word (0008 I17).

1. *Proposal.* A project session opens a pull request on `rfd` that adds or amends the entry (Z4), complete but for his words, and escalates it. It names any branch of `server` that carries the code, and what was exercised (Z16).
2. *His word.* He answers on the pull request or in a session; session words first go into the owner record, by its own reviewed pull request (as 0009 Y11). If he is away, or says no, nothing is registered and the branch does not merge.
3. *Registration.* The entry quotes him verbatim, with where and when. A fresh project session that did not write it checks that the quotation is in the owner record or the linked comment and answers this proposal, that nothing in the entry is wider than the question put to him, and that the pull request changes nothing else. A non-author merges, and leaves a comment addressed to him repeating the words as registered.
4. *Code.* The `server` pull request names the entry and the gate and fact it touches (0008 I18). It merges only when Z6's job passes against `rfd`'s `main`, which now holds the entry.
5. *Change.* A further tool; a further or wider argument, or a further value of one; a further method; a wider reach; a further route or deployment; a further class of caller; a later or looser removal condition: each is a new proposal, steps 1 to 4, and the entry gains the new quotation. Narrowing needs no word of his: the code goes first, then the entry, and the reviewer checks that it only narrows. A tool that reverses another is not removed while the other remains (0009, the envelope).
6. *Withdrawal.* If he withdraws his word, any project session removes the entry, quoting him. Builds then fail until the code is gone.
7. *Removal.* *A date:* it arrives, and `rfd-check` and Z6's job fail; a `server` pull request removes the door; an `rfd` pull request then removes the entry. *A named RFD, or the manual flag:* the check fails any pull request that would meet the condition while the entry stands. So the door leaves `server` first, and one `rfd` pull request then removes the entry, committing the RFD where one is named. The use log is kept.

A proposal left after step 2 may be taken up by any project session. An entry with no code is removed at Z7's review. A `process` entry follows steps 1 to 3 and 5 to 7.

**Z4. The entry** *(process)*. Beyond today's keys:

- `word`: a list of his quotations, each with where and when. Required of every `tool` entry and of every entry added after this RFD is accepted.
- For a `tool` entry: `transport`, from a closed list with one value today, `unix-socket`; `routes`, in prose (Z9); and for each tool its `arguments`, each a name and a type from a closed list: `identifier`, `identifiers`, `integer`, `issue`, one of a stated set of values, or `text`, which the entry must justify. Then its terms: `who`, `instruction`, `records`, `pair`, `review` (Z14).
- Optional `expires = { on, what }` (Z7).

Where an argument's value chooses the authority or the operation, as a basis for lifting would, each value is in the entry and was put to him as a tool is.

`rfd-check` requires these and compares `transport`, the tools and their arguments by machine (Z6). The pull request that teaches it the keys adds them to `milestone-socket-door`, restating what he allowed, with his quotation; its reviewer checks that against the question put to him, not the entry's prose.

### 3. The table and the build

**Z5. One table, and what keeps a door from hiding** *(engine)*. **Settled:** "every back door declared in one table; a `doors` command that prints the table" (0006 section 8).

- Each binary has one table of doors. The code that binds a listener and the code that dispatches a request take a row of it and nothing else; `doors` prints the same rows.
- A row names the methods the door answers. The protocol's fixed methods are `initialize`, `ping`, `tools/list` and its notifications; they change nothing. `tools/call` reaches the tools. A request with any other method is logged and refused.
- `doors` takes no argument and prints every door the build can expose. No door depends on a compile-time feature or an environment variable. One that a setting enables is printed with that setting.
- Its output gains `format = 1`, `methods`, and each tool's arguments in Z4's types, in the pull request that adds Z6's job.
- A lint in CI refuses any call that binds a listener outside the one module that reads the table.
- A test in CI starts the server, asks the operating system for every socket the process listens on, calls `tools/list` on each door, and compares the sockets, the tools and each served schema with `doors`. Only the comparison of tool names exists.

*What is not checked.* That the code behind an argument does only what its name says. A listener opened through a raw system call under a condition the test never meets. A dependency that listens only in service. A subcommand, signal or watched file that reaches the world: nothing lists those by machine. Only review finds these (0008 I16, question 3). The checks catch a mistake and a plain attempt.

**Z6. The build check** *(gate)*. The stub's question 1.

1. `server`'s CI gains a job, `doors`, on every pull request, every push to `main`, and daily (a guess) on `main`. It can read and nothing more.
2. It builds the binary as shipped and runs `doors`.
3. It clones public `rfd` at the head of `main` at that moment, and prints the commit. If the clone fails, the job fails.
4. From that checkout it runs `rfd-check doors --exposed <file> --today <UTC date>`. It fails if the registry is malformed or `format` is unknown. For each door the binary prints, it fails if no `tool` entry has its `id`; if that entry's removal condition is met; if `transport` differs; if a method is none of these; if a tool is not in the entry; or if a tool has an argument the entry lacks, of another type, or with a value the entry does not list. It fails on an internal interface whose RFD is not accepted or committed.
5. The binary may be narrower than the entry, and an entry with no door in the binary is not a failure here, even a due one: registration precedes the code, and the code is removed before the entry.
6. The job is a required check on `main`.

*At which commit of `rfd`:* the head of `main`, never a pin, which would let a door outlive its removal condition until someone moved it.

*When `rfd`'s `main` moves after a build:* nothing rebuilds at once. The next pull request, push or daily run on `server` reads the new head, and fails if an entry was removed, narrowed or fell due. A pull request that passed earlier can still merge; the push's run then fails.

*What it does not do.* It does not stop a server already running (K1, O3). On a pull request the workflow and `doors` are that pull request's own, so a change can weaken the check that judges it (RFD 0014, question 6). So the reviewer of a `server` pull request touching the workflow, the table, the listening module or these tests still compares by hand, and says so. Otherwise the job is evidence for what Z5 says is checked, and nothing else.

### 4. The schedule, expiry and review-by

**Z7. What the registry check gains** *(process)*. The stub's question 4.

- *A schedule.* `rfd`'s check also runs daily (a guess) on `main`. When it, or Z6's job on `main`, fails or warns, a second job, which may write issues and nothing else, opens or adds to one issue in its repository.
- *Expiry.* `expires.on` is the date on which something outside the registry lapses. The check warns from thirty days before and fails from seven days before (guesses), until a pull request moves the date forward, carrying the setting's own output as evidence, or the entry goes. For `interaction-limit-renewal` it is the earliest of the three repositories' dates; the owner or a project session renews it by hand and reports (0008 I20).
- *Review-by.* When the date passes, the check warns, as now, and the issue is opened. From thirty days after (a guess) it fails on `rfd`, not in Z6's job. A project session reads the entry against the code and the removal condition, re-reads each `word` against the owner record, and reads the use log where it can reach it. It then opens a pull request that removes the entry or sets a new date at most three months on (a guess), saying why the door is still needed and which standing exceptions remain. One fresh session reviews. The owner is told and chased; the renewal does not wait for him, because nothing widens (O2).

### 5. Reach

**Z8. A local socket** *(gate)*. The stub's question 2. "Inside the cluster" is read down to inside the operating system that runs the server: the host, or the pod's own container. Another pod, a Service or the cluster's network is the network (K2).

- A back door listens on a Unix-domain socket of mode 0600, in a directory of mode 0700 that the server's user owns, under the data directory. No abstract socket, which no file mode guards.
- *At start* the server refuses a data directory open to group or others, and sets the modes (built).
- *At each connection* it reads the peer's user from the operating system, and closes and logs a connection from anyone but its own user or the superuser, or whose user it cannot read (not built).
- *In a deployment* the socket's directory is on storage that no other pod or container mounts (0006 P22); the deployment files are reviewed (0008 I18).
- This is the reach a proposal offers him. Another reach that K2 allows takes his recorded word like any wider reach (0008 I17), and the proposal says why this one was not used.

**Z9. Routes** *(gate)*. The server cannot tell a shell opened at a console from one opened from another machine. So a back door's true reach is whoever can become the server's user, or the superuser, there, by any route.

What K2 means, plainly: it does not forbid a remote shell. Through one, `kubectl exec -i <pod> -- downdelving connect` or the same over SSH, an agent's harness on another machine can drive an unauthenticated door call by call. Whether that is allowed for a door is K1's: only if the entry's `routes` names it, on his word.

- `routes` names, for each deployment, every way of becoming that user by which the door may be reached, and who may use each: him alone, or project sessions as well. For a remote route it says where the credential is kept and which sessions can read it.
- A further route or deployment is a change of the entry (Z3, step 5), made on his word before it is used.
- Today the one route is a login on the development machine. No remote route is registered, and no project session uses one. The first deployment to the cluster is a fresh proposal under Z3; his words about a shell in the pod are not its `word` (O1).

**Z10. A separate listener** *(gate)*. 0006 P30 records it as unmet: the door "is the only listener, not a separate one". This RFD's reading: no listener serves both kinds. A front door's listener dispatches no back-door tool; a back door's reads no pass; and no session opened through a front door can call a back-door tool. It bites when the first front door is built; until then the entry records it as unmet.

### 6. The use log

**Z11. What a use is, and what a record holds** *(gate)*. The stub's question 3. A use is any connection to a back door, whether or not it makes a request, and every request but the fixed methods, whether or not it is carried out.

One log serves every back door of a binary: `<data>/use.log`, a regular file of mode 0600, only appended to, one JSON object a line. A record holds: the time by the machine's clock; the run; the door; the session; for an opening, the peer's user and process; for a call, its number, the tool and its arguments whole, as sent, flushed to disk before the call is parsed or handed to the loop; for an outcome, `done`, `refused`, `failed` or `invalid`, and why. That is the log as built, plus the door, the peer, and requests with an unknown method. Nothing is taken out.

So the log may hold a secret, a real person's details, or an identifier that is itself the material (0006 P6). It is never published, and is read before any line is quoted. A pass found in it is revoked (0008 G4). Removing a line is the owner's operation in each case, like purging the ledger (0006 O2). So an administrative tool's arguments are identifiers, numbers, stated values and an issue's number; its reason is that issue, not prose.

**Z12. A failing or missing log shuts the door** *(gate)*.

- *Built:* once any append fails, the log is broken: every later connection and call on every back door is refused until the server is restarted with a writable log. A `use.log` that is not a regular file refuses the start.
- *Opening:* the `open` record is written before the loop is asked for a session (exception 2).
- *Removed while running* (issue 3): before each append the server confirms that the file it holds open is still the one the path names. If not, the log is broken. This detects removal and replacement, not truncation in place or a swap between the check and the append.
- *Missing at start:* the store records that a log was begun for this data directory, set after the first `start` record is durable. Where it says so and `use.log` is absent or empty, the server opens no back door until an operator starts it with an explicit acknowledgement, which becomes the new log's first record.
- *Issue 3's others* (a torn line, a clean stop that looks like a crash, `connect`'s message) are fixed as that issue states them.
- A `call` with no `outcome` means the process died between them. Its effect is read from the chronicle and the ledger, which the same call number joins (Z14).

Front doors are not shut by this.

**Z13. Where it is kept, who reads it, and what it is not** *(process)*. It stays in the data directory, is never rotated or cut by the server, and is lost with the disk. Copying it with the snapshots is for the `engine` RFD that builds 0006 P23.

Who reads it: the session making a review-by review, if it has a shell there; the reviewers of an administrative act, through what the acting session posted (Z14); the owner, at any time. Nobody watches it.

It is evidence against accident and for review. It is not evidence against any process of the server's user that means to hide: that user can edit or remove the file. Where every project session runs as that user, K2 limits none of them; K4, K5, Z2 and their honesty do.

### 7. Administrative tools

**Settled:** the acts and who decides each are 0009 Y6's; how each is done and reviewed is 0007 D24 and D25, 0008 I22, 0009 Y9 and Y14, which stand unchanged. Each tool's own terms are for the proposal that asks him for it, written to Z14 and Z15.

**Z14. Terms every administrative tool states** *(gate)*.

- *Who may call it:* the project owner, or a project session. Each call carries `caller`, a session's identifier or `owner`: a claim, and by K5 never his word.
- *On what instruction:* an issue in `rfd`, by number, opened before the call, that names no person and repeats no material. Where the act is his to decide, it quotes his words for that case with where and when, the standard 0007 D24 and 0009 Y14 already set. The server can check neither caller nor issue. An act that needs his words is not done while he is away.
- *What it records:* the use log's `call` first (K3). Then one command of the loop, done wholly or not at all: the ledger record, where the act is permanent, on 0006 P32's terms, and a chronicle entry naming the door, the tool, the run and call number, the caller and the issue. The reply gives the outcome, the call number and the ledger entry, and no content. A repeated call says the act is already done and changes nothing; so a caller whose call died asks again.
- *What it is paired with:* the tool that reverses it, proposed, allowed and exercised together (0009 Y14, Y18). Where there is none, the entry says the act cannot be undone.
- *What review follows:* the acting session posts the reply in the issue, where the review the governing RFD names is made and reported to him.

**Z15. What is decided now for the acts of 0009 Y6** *(gate)*.

- *Quarantine* through a tool is the owner's pull alone (0007 D24), and is not allowed without *lift*. Nobody is named who may quarantine on 0007 B14 through a back door: D25 and 0009 Y5 stand.
- *Lift* takes its basis as an argument, each value put to him: (a) his words; (b) two reviews finding no ground for a quarantine whose issue quotes no words of his: D25, step 4, and 0007 C3's reversal of one an agent made (0009 Y6).
- *A quarantine or suspension that cites him is his.* If its reviewers doubt the quotation, they do not lift or restore. They ask him, and the content stays out, or the suspension stands, until he answers: "One the project owner made or instructed is reversed only by him" (0007 C3; D24, step 3; Y14, step 6). A false citation therefore holds until he is reached: the safe direction, and its cost.
- *An act that cannot be undone,* redaction above all: his words for that case are in the owner record, by its reviewed pull request, before the call, and a project session that will not make the call confirms in the issue that they name these identifiers.
- *Loading a commit not descended from the loaded one* is not proposed as a tool until the courier exists: the world process has no git (0006 A5, P3) and could not tell what it was loading. Until then Z2 governs.
- *Revoking passes* (0008 I4) is a tool of the porter, for its proposal.

**Z16. Before an administrative tool is put to him** *(gate)*. The proposal shows, from a test instance on the tool's branch: the tool and its pair exercised, with their records; an unloggable call doing nothing; a second user refused, tested on Linux (issue 4); and what the tool cannot check.

### 8. What is untested, and what this costs

- **Little here is built,** and that little is unverified against a second user, root, power loss or a full disk (issue 4).
- **Until each tool is allowed,** no quarantine, redaction or release notice can be made in the running world (Z2). An owner's pull reaches it only by a removal on `world` and a reload.

## What this leaves open

The tools themselves and each one's terms, for its proposal and his word. A role for administrative acts (0009). How deployment takes only a build whose `doors` job passed (0006 O1). The descent check on reload, and a tool to load another history (the courier's `engine` RFD). A machine's refusal of a branch build on a served data directory. Running the check from the base branch (RFD 0014, question 6). A hand for a B14 quarantine while no account holds `wizard` (0009 O5).

Follow-up work: `rfd-check` (Z4, Z6, Z7); `server` (Z5, Z6, Z8, Z12, the five exceptions); `AGENTS.md`.

## Alternatives

- **Pin a commit of `rfd` in `server`** (Z6).
- **Withdrawn after review:** a `gate` RFD for another same-machine reach (he chose his word); logging only an invalid call's length; reviewers lifting a quarantine whose citation of him they doubt (0007 C3).

## Open questions

**The stub's four:** 1, Z5 and Z6; 2, K2 and Z8 to Z10; 3, K3 and Z11 to Z13; 4, Z4 and Z7.

**Handed here, and answered:** by RFD 0006, section 8 (Z6, Z8), P27 (Z15) and P30 (Z6); by RFD 0008, back doors' rules (Z1 to Z3); by RFD 0009, the tools' terms and whether one lift tool covers C3's reversal (Z14, Z15). **Handed on** to each tool's proposal: clearing a trip (0010 X8; 0009 Y9) and the release notice (0008 I22).

**For the project owner.** None is decided here. All four are escalations. What stands unanswered is the narrower choice, except in O3, where neither is.

- **O1. Routes from another machine, and the cluster (reach; K1, K2, Z9).** K2 does not stop a remote shell, through which a harness on his laptop could drive the unauthenticated door in a pod, call by call. The controller's reading of his words about a shell in the pod, not his: "Where a reviewer reads reaching the door that way from his laptop as a wider reach (RFD 0008, I17), his words above are the recorded word I17 asks for". This RFD does not take them so. Does he allow that route, for which doors, and for project sessions he runs or himself alone? *Unanswered:* no remote route is registered; the door is not served in the cluster; the first deployment there is a fresh proposal put to him under Z3, naming its routes and who may use each.
- **O2. The fixed list, and what agents may do without him (his oversight, and a back door's tracking; K1 to K5, Z1 to Z16).** A `process` or `engine` RFD needs no approval of his, and may replace a default so marked unless it widens or weakens. Agents may renew a door's review-by date, three months at a time, chasing him and not waiting. K2 rules out loopback, which RFD 0006 had offered. The existing door keeps five named exceptions for now. The porter's and the courier's interfaces to the server sit outside K1 to K3; a further one needs him. K1 rests on `approval-by-convention`: a fabricated quotation in an entry passes every check, and the build check catches a mistake and a plain attempt, not a determined author. Is five the right list, and are those the right lines? *Unanswered:* as drafted; nothing in it reduces what is recorded or reviewed today.
- **O3. A door that falls due while its server runs (a safeguard; K1, Z6, Z7).** Builds fail and an issue is opened, but K1 binds a running server only when a build next replaces it. May a project session stop or redeploy his server to remove a due door while he is away? *Unanswered:* no; it waits for him and he is chased, except where 0008 I20 already lets a session close a gate. This leaves a due door open; the other choice lets a session stop his world.
- **O4. Project sessions with a shell as the server's user (a safeguard: 0007 C1 by effect; K5, Z2).** Today any such session could load an unreviewed tree, edit the store or remove the use log; only Z2 stands against it. Does he want more: the admitted world served only under a user no agent session runs as, or not until the courier checks descent? *Unanswered:* Z2 stands, which only restricts, and the gap stays open and named.
