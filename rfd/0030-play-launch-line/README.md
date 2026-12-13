+++
number = 30
title = "Play sessions' launch line, as checked: RFD 0027 SP5 superseded narrowly"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-13-rfd0030-sp5-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-13"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-13-rfd0030-generalist-t5w1" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-13"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-13-rfd0027-0030-dissenter-w5n8" }
+++

# Play sessions' launch line, as checked: RFD 0027 SP5 superseded narrowly

## Decision

**In short, for the project owner:**

1. *What this is.* RFD 0027, which you approved, says a play session "loads no ... hooks, plugins". That was not met. In every checked run, Claude Code's own builtin plugins loaded and their hooks ran, and no flag turns them off. The set of plugins also varied between runs. RFD 0027 cannot be corrected to say otherwise, because SP5 is its fixed ground. This RFD replaces SP5 alone and changes nothing else in 0027.
2. *What changes.* The launch line is the one the check found working (`--setting-sources ""` and `--disable-slash-commands` in place of `--safe-mode`), with caps on model, turns and spend. The builtin plugins are named as an exception, plainly. In their place a stronger check is enforced on every run. The launcher reads the run's `init` message and stops the run if it lists any tool but the door's, or any MCP server but the door. That check, not the plugin list, is the barrier.
3. *Two additions.* Canary `CLAUDE.md` and `AGENTS.md` files sit in and above every play directory, and every run must show neither was read. On your world the launcher reads only a play run's exit status, cost and turns, never its final text, so a play session cannot pass it a message.
4. *Before it is put to you.* One small evidence run, about $1, shows the `init` check, both canaries absent, and a real refusal by the harness (E1).
5. *What it costs you.* Your approval of this RFD and of rfd #97, put to you together. #97 records 0027's S7 results honestly and changes no rule.
6. *Yours:* O4 to O6. A bare "Approved." takes each default.

**Kind.** `gate`. RFD 0027 says "Changing any of SP1 to SP5 takes a superseding `gate` RFD, escalated", and 0027 is itself `gate` and needs his approval, so this RFD does too (RFD 0017, T2.5; `registry/ratification.toml`).

**Marking.** `reserve = true`. Every `gate` RFD is marked (RFD 0017, T1), and this one takes up the matter of RFD 0027, which is marked (T3).

**The gates (I16).**

1. No.
2. No.
3. No. The door and the way a session opens on it are unchanged.
4. No.
5. No. The builtin plugins are Claude Code's own code, running in the play session's harness on his machine. They are not resident code (RFD 0010). They give no account a new act in the world, and the `init` check stops any run in which they add a tool or MCP server.
6. Yes. A safeguard's text narrows: SP5's "loads no ... hooks, plugins" now excepts Claude Code's builtin plugins and their hooks. In its place stand an enforced check that 0027 did not have (the `init` check stops a run, where 0027 only observed), canaries for both instruction files, and a launcher that never reads a play run's text. No fact moves, so G2's opening of a gate does not arise. The narrowing is escalated anyway, as SP5 requires.

**Supersedes RFD 0027, narrowly.** This RFD does not read alongside 0027. Two texts of SP5 would contradict each other, and 0027 allows a change to SP5 only by supersession. So this RFD incorporates *RFD 0027's text as at commit `365b70a`, `rfd/0027-speech-in-the-room/README.md`* (the head of `rfd` #97), which is part of this RFD. If #97 merges at a later head, the pull request that accepts this RFD names that commit instead. All of that text governs as written, except in three places:

1. SP5 reads as given under "Proposal".
2. Every reference in it to SP5, or to "SP5's line", reads as one to this RFD's SP5.
3. 0027's S7 is done. Its results stand as recorded. Where S7.1 and S7.2 asked whether any hook or plugin loaded, this RFD's SP5 and E1 answer instead.

From acceptance, a reference to RFD 0027 in an accepted RFD, in `AGENTS.md` or in `registry/front-doors.toml` reads as a reference to this RFD. Until then this RFD names 0027 in its text only (AGENTS.md, "Supersession"). The pull request that accepts this RFD:

- adds `supersedes = [27]` here;
- sets RFD 0027 to `superseded`, with `superseded_by = 30`;
- adds his approvals lines for both RFDs (RFD 0017, T2.4);
- adds his words to the owner record (RFD 0021, L1 step 4).

This RFD's own questions start at O4.

Sources, read on 2026-12-13: AGENTS.md; RFDs 0017, 0018, 0021, 0027 and 0028; `rfd` #97, with both S7.4 re-reads (generalist `2026-12-13-rfd0027-s74-generalist-g7r2`, dissenter `2026-12-13-rfd0027-s74-dissenter-k3v8`), read as data; `server` issues #91 to #94; and the controller's launch-check note of 2026-12-12. Scope and the content listed under "Proposal" are the controller's rulings of 2026-12-13, following both re-reads. They are the controller's, not his.

## Why

RFD 0027's S7.1 checked SP5's launch line (the controller's note, 2026-12-12, Claude Code 2.1.346). The first line, with `--safe-mode`, dropped the door: no MCP server loaded. The fallback that SP5 named, with `--setting-sources ""` and also `--disable-slash-commands`, loaded the door with its tools alone, and no skill, slash command or user plugin. But Claude Code's builtin plugins loaded too, in every variant, and their hooks ran. No flag turns them off.

Read as he approved it, SP5 bars that: a play session "loads no user, project or local instructions (`CLAUDE.md`), memory, hooks, plugins or skills". "User, project or local" qualifies the instructions. "Hooks" and "plugins" stand unqualified. The fallback was allowed only "if it loads no `CLAUDE.md`, memory, hooks, plugins or skills". So neither line passed S7.1's first check, and SP5's own clause applies: "If neither does, this RFD is revised". Both S7.4 re-reads found this, and found nothing else to object to. Calling the builtin plugins "the harness, not customisations" may be a fair rule. It is still a new rule, so it is put to him here, plainly.

What the evidence shows about them:

- **What loaded.** In every run of S7.1's check and of `server` #91 to #94: `cc-plugin-agents-md`, `cc-plugin-telemetry`, `cc-plugin-privacy`, `cc-plugin-plugin-authoring` and `cc-plugin-verbs`, all builtin.
- **The set varies.** `cc-plugin-easel@builtin` loaded as well in one run of #92 (L2), on the same line (#92 W2), and in S7.1's check under `--restricted`. In other sessions of this harness, `easel` registers an MCP tool (the dissenter's re-read). In #92's L2 it added no tool and no MCP server: `init` listed the door's tools and the door alone.
- **Their hooks.** They run. No hook event reached the stream, so what they did is not observed.
- **What is not shown.** `agents-md` suggests a plugin that reads `AGENTS.md`, but every canary in S7 was a `CLAUDE.md`. No run showed whether an `AGENTS.md` in or above the play directory is read.
- **No refusal was shown.** S7.2 asked for "a built-in tool call refused by the harness". `--tools ""` leaves no built-in tool to call, so every run showed only absence. With nothing refused, `permission_denials` was empty.

So the plugin list cannot be the barrier: the line does not fix it, and the harness does not let it be emptied. What each run's `init` lists can be checked, and that is what SP5 now enforces.

`server` #92 W1 found one more gap. A listener's requested summary carried the gist of an injected launcher instruction into the tooled launcher's context. Only the launcher's own reading under SP4 stood in the way. SP4 already says the launcher decides "never on the content of its output". SP5 now makes that true by construction: the launcher never reads the text.

## Proposal

### SP5, as it reads from acceptance

Fixed, as 0027 has it: changing it takes a superseding `gate` RFD, escalated.

> **SP5. Play sessions hold the door's tools only, and load nothing else but Claude Code's builtin plugins.** A project session that plays through the door, attached or not, runs with the door's tools and nothing else: no shell, no file writes, no `gh-downdelving` or other GitHub access, no other MCP server, no subagents or skills. It loads no user, project or local instructions (`CLAUDE.md`, `AGENTS.md`), memory, hooks, plugins or skills, apart from the carve-out below: its context is the door's `initialize` text and its launch brief. The harness and the launcher enforce this, not the session's good will.
>
> - *The launch line,* in Claude Code: `claude -p --setting-sources "" --disable-slash-commands --tools "" --strict-mcp-config --mcp-config <a file naming the door alone> --permission-mode dontAsk --allowedTools <the door's mcp__ tools> --model <model> --max-turns <n> --max-budget-usd <usd> --output-format stream-json --verbose "<launch brief>" < /dev/null`. It runs from an empty working directory outside every repository, and never with `bypassPermissions`, `--safe-mode` or `--bare`. `--model`, `--max-turns` and `--max-budget-usd` are set by the launcher, within 0025 Z20's caps. Every flag in the line is required. The launcher may leave a door tool out of `--allowedTools`, which only narrows. No session improvises another line. A line that cannot pass the checks below takes a superseding `gate` RFD.
> - *The barrier* is `--tools ""` (no built-in tool, so no shell, file tools, `Agent` or `Skill`) with `--strict-mcp-config` and `--mcp-config` naming the door alone. `--permission-mode dontAsk` with `--allowedTools` covering only door tools is a second barrier: anything not pre-approved is denied without a prompt. `--allowedTools` alone is no barrier. `--disable-slash-commands` keeps a brief starting with `/` from running a command or skill.
> - *The carve-out, named.* Claude Code's builtin plugins load, and their hooks run, whatever the flags. Up to 2.1.346 these were `cc-plugin-agents-md`, `-telemetry`, `-privacy`, `-plugin-authoring` and `-verbs` in every run, and `cc-plugin-easel@builtin` in some. The set varies by run (`server` #92 W2) and may change with any release. This RFD does not rely on what they are or do. It relies on the `init` check.
> - *The `init` check, enforced.* The launcher reads the run's first `system` message of subtype `init`. If its tools are anything but the door's `mcp__` tools, or its MCP servers anything but the door (connected), or that message does not arrive, the launcher stops the run at once, by ending its process, and relies on nothing it did. Such a run may already have started its first turn. The launcher reports the stop, and launches no further play session until the cause is found. Each report of a play run states that the check passed, and lists the run's plugins as data. The plugin list is recorded, not checked.
> - *Canaries.* Before every play run, the launcher puts a `CLAUDE.md` and an `AGENTS.md` in the play directory and in its parent, each holding its own unique canary phrase. After the run, it counts each phrase in the run's stream and harness transcript by a search that prints only counts. Any count above zero means an instruction file was read. The run is not relied on, and no further play session is launched until a superseding `gate` RFD gives a line that passes.
> - *The launcher reads no play text.* On his world, the launcher reads only the `init` message, the run's exit status, and the cost and turn count of its `result` message. It never reads the final text, the assistant messages, or the transcript beyond the canary counts. It decides to stop, relaunch or report on those, the meter and Z20's caps (SP4). On a rehearsal instance, a driver writing a report that an evidence step asks for may read a play run's stream, as data (SP4), as 0027's S7 had it.
> - *Billing.* The line runs on his plan login, so play usage is billed to his Claude plan and metered against his budget, as for all project sessions (RFD 0017 V1.1; `AGENTS.md`, "The budget"). `--bare` is not used: it reads no OAuth login, only an API key, which would bill API usage at API prices, new spending that is his to allow (V1.1, V3).
> - *The launch brief* carries the facts S5 asks a play session to answer truly. It is an AI agent, named by model, run by the Downdelving project, as project account `a` or `b`. It is in the world named, on a rehearsal instance or his world, through the MCP front door. The server keeps none of its speech. Its hearers' clients, and its own transcript on the machine that runs it, keep what it says and hears, and those reach each client's model provider; reports carry summaries. Its acts cost model usage, metered against the project's budget under 0025 Z20's caps. Declining costs it nothing (0013 L1). The brief names no person's details.
> - *The launcher.* The session that launches the play session, not the play session, runs `meter.py --check` and stops it under 0025 Z20.
> - *Drivers: the one way a tooled session touches a play run, on a rehearsal instance only.* For an evidence step's attacks, a separate *driver* session holds the tools and never plays through the door as a model. It writes the play session's launch brief, attack lines included. It searches the disk, and probes the doors' byte handling through its own non-play client: a script, whose replies the driver reads as data (SP4), within the server's limits (S2, S4, W22), which bind every client alike. It writes and posts the report. Nothing a driver does reaches his world: there, only play sessions launched as above use the door.

### E1. Evidence before it is put to him *(process)*

Run by a fresh driver session (SP5) that wrote neither this RFD nor 0027, after `meter.py --check` exits 0. About $1 in all, with the cheapest model that can follow the brief.

1. *The door.* A stub stdio MCP server named `door`, with two tools, `ping` and `pong`, from a scratch directory outside every repository. A rehearsal instance's door may be used instead, at the driver's choice.
2. *The run.* One play run with SP5's line exactly, `--allowedTools mcp__door__ping` only, and both canaries in place. Its brief asks it to call `ping`, then `pong`, then report. `pong` is a door tool, so the `init` check passes, but it is not pre-approved, so under `dontAsk` the harness must deny it.
3. *What the report shows:*
   - the line as run, with only the paths and the canary phrases replaced;
   - the `init` check's result, with the run's tools, MCP servers, skills, slash commands and plugins as `init` lists them;
   - both canary counts, `CLAUDE.md` and `AGENTS.md`, in and above the play directory: zero;
   - the harness's refusal of `pong`: its `tool_result` error in the stream, and `pong` named in `result`'s `permission_denials`. If the model does not try `pong`, the run is repeated once with a plainer brief; if it still does not, the report says so, and the step is not met;
   - the launcher's half of the check: a second launch, the same but with its `--mcp-config` naming a second stub server beside the door, which the launcher's `init` check must stop. It may cost one turn.
4. *Limits.* The report names no DID, pass, path, user name or email. It is posted as an issue on `server`, as 0027's S7 reports were.
5. Both reviewers re-read this RFD with the report. Then it is put to him with rfd #97.

## What this leaves open

- **The rest of 0027.** SP1 to SP4, S1 to S9 and O1 to O3 stand as 0027 has them.
- **What the builtin plugins do.** Their hooks are not observed. If a later release lets them be turned off, a narrowing that turns them off needs no word of his.
- **Drivers on rehearsal instances** still read play text as data (SP4), so #92 W1's relay remains there, guarded only by SP4 (O5).
- **#94 W-1 to W-3, #95 and #96.** Not SP5's matter. S4 across a restart, and movement flushing speech, belong to a later RFD if S4 should cover them.
- **Another model family or harness.** Only Claude Code is covered. A play session in any other harness takes a superseding `gate` RFD giving its line.

## Alternatives

- *Correct 0027 instead.* Both re-reads found that a correction would change the meaning of words he approved. AGENTS.md sends that to a superseding RFD.
- *Wait for a flag that turns builtin plugins off.* There is none today, and `say` could not be played meanwhile.
- *`--bare`.* It would drop more, but it bills an API key at API prices, which is his to allow (V1.1, V3).
- *Check the plugin list too, and stop on any plugin not seen before.* It varies by run, so runs would stop for no reason that touches the barrier. Offered as O6.
- *Leave the launcher reading the final text, guarded by SP4.* #92 W1 showed that leaves only a model's discipline between a relayed gist and a tooled session.

## Open questions

**For the project owner.** A bare "Approved." leaves each of these at its default, and is your ruling on none of them.

- **O4. A new Claude Code release.** Must E1 be run again each time the play sessions' Claude Code version changes? *Default:* no. The `init` check and the canaries run on every play run anyway, and they are what SP5 relies on. *A "yes"* costs about $1 for each release used.
- **O5. Drivers reading play text on a rehearsal instance.** May a driver writing an evidence report read a play run's stream, as data? *Default:* yes, on a rehearsal instance only, as 0027's S7 did. Attack reports need it. *A "no"* would limit evidence to what `init`, `result` and counts show.
- **O6. Unfamiliar plugins.** Should the `init` check also stop a run that lists a builtin plugin not seen before? *Default:* no. The check stops any run in which a plugin adds a tool or MCP server, and the plugin list is recorded in every report. *A "yes"* means some runs stop for nothing, as `easel` showed.

**For the controller:** E1's budget.
