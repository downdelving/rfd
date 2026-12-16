+++
number = 39
title = "His world on Goldentooth: gate 3 for one Pi 5, reached by kubectl exec (supersedes RFD 0022 narrowly; with RFD 0038)"
state = "discussion"
kind = "gate"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-goldentooth-rfd-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-16"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-rfd0039-generalist-g7k2" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-16"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-gt-dissenter-q4m8" }
+++

# His world on Goldentooth: gate 3 for one Pi 5, reached by kubectl exec

## Decision

**In short, for the project owner:**

1. *What this is.* The `gate` RFD that RFD 0022 asks for to serve your world on Goldentooth ("Gate 3"; Decision item 3). Your world runs as one pod on one Pi 5 (`oakheart` by default), data on its NVMe, the ledger's second copy on its SD card. Agent sessions on this Mac reach the front door through `kubectl exec`; the door stays a Unix socket inside the pod, and passes never leave it.
2. *With RFD 0038* (`founding`, `rfd` #114): the power-loss reading for that node, and the readings of K7 and K8.4 this needs. One acceptance pull request, your one review.
3. *Agents only there.* The milestone door is never served on Goldentooth: with K7's setting off, the server opens no door at all (RFD 0038 RL6). You cannot play there yourself until a later RFD.
4. *Two corrections.* At 18:33:03Z the controller told you it could accept this RFD itself, and that the power-loss tests would be run again on a Pi. Both were wrong: this RFD is yours, and there is no Pi test, only RFD 0038's reading. Put to you again with both corrected and the Mac set beside it, you picked "Goldentooth anyway" (23:42:04Z).
5. *Why it is yours.* It adds a credential in your cluster (0033 DG2.4), lets a session on another machine reach the door (DG2.2, DG3), and its deployment files and workflows are your `CODEOWNERS` paths (DG2.5).
6. *Your acts,* all before acceptance but the last two: the arm64 workflow (`.github/`); a review of the Dockerfile and the deployment files (`deploy/`); pushing the image to your registry; two gitops changes (rehearsal, then world) and one removing `oakheart`'s netboot install group; minting the cluster token (again every 7 days); this acceptance review; then the deploy pull request and its gitops change. More than the "three or four" the 23:42 question said.
7. *Cost.* Nothing bought. Model use with RFD 0038: about $700 to $900, a guess; at $900 the work stops and comes back to you.
8. *Yours:* O1 and O2, each with a default.

**Kind.** `gate`: it replaces fact 3 under 0008 G2, and *(gate)* defaults of RFD 0022 by name. It reads no founding text: the power-loss reading, K7 on this node and K8.4's "his machines" are RFD 0038's (RL1 to RL7).

**Marking.** `reserve = true` (0017 T1); it takes up the matter of RFDs 0008, 0011, 0022, 0025, 0026 and 0033 (T3).

**Not delegable** (0033 DG2 items 2, 4, 5; DG3): see Decision item 5.

**The gates (0008 I16, as 0034 reads it).**

1. No. Only project sessions use the door; the porter's interface stays off (0022 Q4); no outsider (K8.3 stays met).
2. No. Accounts `a` and `b` only (0025 Z17).
3. **Yes.** A session opens from another machine, by a new route, on a new host; and `kubectl exec` is a route to the served world's binary from another machine (0011 O1).
4. No.
5. No. The tools are those already admitted (0022 S3, 0032, 0036).
6. **Yes.** 0022 S4 and S5 are replaced for the host; a new credential exists; the back-door registry's "No remote route" is untouched, because the milestone door is not served here. RFD 0038 RL3 and RL6 add refusals.

**Supersedes RFD 0022, narrowly.** This RFD incorporates *RFD 0022's text as at commit `9e476d7`, `rfd/0022-front-doors-on-main/README.md`*, which governs as written, its fixed ground Q1 to Q4 included, except: fact 3 reads as under "Gate 3" below; S5 reads as GT5; in S4, "his world under S5" means his world on the node GT1 names; Decision item 3 is answered by this RFD. From acceptance, a reference to RFD 0022 reads as one to this RFD. The acceptance pull request adds `supersedes = [22]`, sets 0022 `superseded` with `superseded_by = 39`, and adds his lines for both (0017 T2.4). Its commits before P correct `AGENTS.md`'s "Front doors", worded to take effect on acceptance, so his review of the head covers them.

**Exception 5.** By RFD 0038's reading of RFD 0026 PL1 (as RFD 0033 carries it), applied here, exception 5 counts as closed for putting this door, with its admitted tools, to him on that node. Not verified: "durably" stays unverified against power loss. It counts only while PL2 and PL3 and RFD 0038's RL1 to RL4 and RL6 hold and nothing in PL4 or RL5 has happened. The `server` commit put to him and its runs are cited in RFD 0038 RL4 and in GT6 below, at P.

Sources: as RFD 0038's, and `registry/front-doors.toml`, `registry/back-doors.toml`, RFD 0014 (H1). The scope and pairing are the controller's rulings of 2026-12-16, not his.

## Why

His words (owner-record section drafted in `rfd` #114's description): "Wait, we're hosting this on Goldentooth, right? So why don't we host the second ledger in Goldentooth as well?" (2026-12-16T18:32:32.963Z, an AskUserQuestion answer); "Yes, let's go straight to Goldentooth." (18:33:29.558Z); at 21:55:41.425Z the controller-written options "Yes, turn it on", "New reading (Recommended)" and "Use the boot SD card"; and at 23:42:04.353Z "Goldentooth anyway", picked after both errors in the 18:33:03Z message were corrected and the Mac was offered beside it with its costs. The 18:32 and 18:33 words alone are not cited as choosing Goldentooth over the Mac at this cost; the 23:42 pick is. "Yes, turn it on" is his K7 word for his world on Goldentooth, once the owner record holds it (0025 K7); he may give it again in his own words in GT4's review. None approves this text.

## Gate 3

**The fact replaced** (0022): "**3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states; or, in the world the milestone serves on the development machine where it runs today (2026-12-10), through the front door `mcp-front-door`, on a Unix socket on that machine, as a project account proved by a project pass, while RFD 0025 K7's setting is on. Nothing else accepts a session, a credential, or a connection from another machine."

**The new fact:** "**3.** A session opens only through a back door that is registered, and that the project owner allowed in recorded words on the terms its entry states; or, in his world served on the one Goldentooth node RFD 0039 names, through the front door `mcp-front-door`, on a Unix socket inside that world's pod, as a project account proved by a project pass, while RFD 0025 K7's setting is on; that socket is reached from another machine only by `kubectl exec` into that pod, run by a project session on his development machine with the credential RFD 0039 names. Nothing else accepts a session, a credential, or a connection from another machine."

The Mac's clause goes: his world is served in one place (A1). A rehearsal or scratch instance on the Mac is unchanged (0022 S4).

**Who can newly do what.** A project session as `a` or `b` plays as under 0022, from the same Mac, through a different pipe. Said plainly: the credential lets its holder run any `downdelving` subcommand in the world's container as the server's user, and nothing else, because the image holds no shell or other program (GT3). Those are `connect`, `clear` and `off` (RFD 0038 RL3, RL6), the pass commands (GT3), `check`, `doors`, and `serve`, which the ledger's lock refuses beside the running server. So a holder can play as either account, clear an unclean run, or issue a pass, without his word; only honesty stops that (0011 Z2, O4). It cannot edit the store, the ledger or the use log by hand, as a shell on the Mac can today.

**An outsider in a week, unwatched** (0008 I19 item 6). The door is reachable only by someone holding a credential with `pods/exec` on that pod: him (cluster admin), and the token of GT2. The pod has no Service and a deny-all network policy. The token is a new key, readable by any project session on this Mac (DG2.4); with it an outsider gets what a project session gets, above, until it expires or he deletes the RoleBinding.

**The way back** (G2; I20). Any project session runs `downdelving off` through `kubectl exec` (RFD 0038 RL6): passes revoked, no door, the server held. Deleting the RoleBinding removes the route at once; that is his or any cluster admin's act. Fact 3 is then 0008's original in effect, since the milestone door is not served either. Returning takes his recorded word (K7).

## Proposal

All *(gate)* defaults; loosening one needs him.

**GT1. Hosting.** Namespace `downdelving-world`. One StatefulSet, pod `world-0`, pinned to the node RFD 0038 RL1 names (default `oakheart`; RFD 0038 O1):

- no liveness or readiness probe (a probe kill is an unclean end);
- `terminationGracePeriodSeconds: 60`; SIGTERM writes the use log's `stop`; the server is PID 1 (exec-form `ENTRYPOINT`);
- Guaranteed QoS (requests equal to limits), so a kubelet eviction is less likely on a node shared with Prometheus;
- `runAsNonRoot`, read-only root filesystem, no service-account token, no Service;
- a network policy denying all ingress and egress (the server makes no connection, 0006 P3);
- volumes as RFD 0038 RL1; the pass directory beside the data directory, not in it (Z18);
- the namespace carries no Chaos Mesh selector, and RFD 0038 RL5 item 4 ends the reading if an experiment reaches it.

No `replicas` field is needed for safety: a start with K7 off holds (RFD 0038 RL6), so a recreated StatefulSet serves nothing new. The world checkout comes from `world`'s public `main` by a separate git-sync CronJob writing a volume the server reads: its image pinned by digest, with its own network policy allowing egress to GitHub only; reload follows 0011 Z2.

**GT2. The route and its credential.**

- The play session's `--mcp-config` names one server, the door, whose command is `kubectl --kubeconfig <file> exec -i -n downdelving-world world-0 -c server -- downdelving connect --data <data> --pass-file <pass dir>/<label>.pass`. RFD 0030's SP5 as RFD 0036 carries it is unchanged: the `init` check still sees only the door's tools. The play model has no tools, so it cannot read the kubeconfig; the launcher holds it. The pass file is read inside the pod and never crosses to the Mac.
- *The Role*, one per namespace (`downdelving-world`, `downdelving-rehearsal`): `get` on `pods` and `create` and `get` on `pods/exec`, both with `resourceNames: [world-0]`. Nothing else: no `list`, `scale`, `delete`, `pods/attach`, `pods/portforward` or `pods/ephemeralcontainers`.
- *The token:* a ServiceAccount `downdelving-player` bound to that Role; a TokenRequest token (`kubectl create token --duration=168h`), minted by him with a prepared script, in a kubeconfig at `~/.config/downdelving/goldentooth-player.kubeconfig`, mode 0600. It expires after 7 days and is minted again by him. Revocation: delete the RoleBinding (at once), or the ServiceAccount (every token it has).
- Never his own admin kubeconfig (RFD 0014 H1; 0033 DG2.4).

**GT3. The image.** A `deploy/Dockerfile` in `server` (his, as every `deploy/` file): a static arm64 binary and the reviewed `deploy/` files, nothing else; no shell, no Python. A workflow (his, `.github/`) builds it natively on `ubuntu-24.04-arm` from the commit put to him and saves it with its digest as a run artifact. He pushes it to `registry.goldentooth.net` (RFD 0038 RL7) with a prepared script, and it is deployed pinned by digest. Each later image is the same act, only after RFD 0038 RL4's runs pass on its commit; no image automation. `scripts/project-pass world-issue` and `world-withdraw` become `downdelving pass issue` and `pass withdraw`, so passes are made in the pod.

**GT4. His world's deployment file.** One `server` pull request, his review (0022 S5): `deploy/goldentooth-world.toml` with `[host] cluster = true` (RFD 0038 RL1's disk check, RL3's hold, RL6's K7-off hold, and the milestone door never bound), `[project_accounts] on = true, labels = ["a","b"], lifetime_hours = 24, word = "<owner-record section>"`, `[mcp] door = true`, `[boards] on = true`, `[ledger] second = <SD path>`, `[porter] terms = "1"` and no interface, quoting the merged owner-record section. A gitops change, his, deploys it.

**GT5. On, off, and agents only** (replaces 0022 S5 for this host). The world on Goldentooth serves only while K7's setting is on; with it off the server holds and serves nothing (RFD 0038 RL6). K7 is turned off as written, by RFD 0038 RL6's `downdelving off`, at once, by any project session, then reported in an issue and followed by the pull request removing the setting. Turning it on again needs his recorded word (K7). An image update is a restart; it ends sessions mid-`wait` (0022 S7.1) and is made only between play stretches.

**GT6. The order** (G2, I19; the controller's ruling R3), each step after `meter.py --check` exits 0:

1. *Text* reworked (this commit); no evidence cited yet.
2. *Code*, reviewed `server` pull requests naming gate 3 with `ci` and `crash` passing: RFD 0038 RL3's hold and `clear`; RL6's K7-off hold and `off`; RL1's disk check; the pass commands; `deploy/Dockerfile` and `deploy/goldentooth-rehearsal.toml` (his review).
3. *His acts:* the arm64 workflow and arm64 CI job; the image push; gitops for `downdelving-rehearsal` on the node with its Role, RoleBinding and ServiceAccount; removing the node's matchbox install group; minting the rehearsal token.
4. *Rehearsal* in `downdelving-rehearsal` with fake accounts, through GT2's route with SP5's line: walks as `a` and `b`; `off` and its hold; RFD 0038 RL4 items 3 to 5, with real SIGKILLs. Deleted after.
5. *Attacks* by two fresh sessions that wrote neither RFD nor the code: exec into another pod or container, reach the socket another way, what the token reaches, pass handling, a recreated StatefulSet with K7 off, `clear` and `off` misused, the second copy on the wrong disk. Posted whole.
6. *Citations* into RFD 0038 RL4 and here, then round 2 of both reviews, then the acceptance pull request to him.

Cited (placeholders until step 6): rehearsal record **[PENDING: URL]**; attack reports **[PENDING: URL]**, **[PENDING: URL]**; `server` commit and runs as RFD 0038 RL4 lists them.

## What this does not decide

The milestone door's future on Goldentooth; any DID through the door (0022 Q4); outsiders (gate 1 and PL4 item 6); a network door (0012); in-cluster play sessions.

## Alternatives

- *His world on this Mac now, under RFD 0022 as it stands; Goldentooth later.* Already allowed and covered by RFD 0026's reading. It needs his K7 word recorded, a second-copy device (the Lefford image or a place he names) and a deploy pull request: one review each, about $100 of model use. He was offered it at 23:42 and picked Goldentooth.
- *Port-forward to a TCP listener,* or a TLS door: new transports, a listener reachable from another machine (0012 W1, W3; DG2.2), gaining nothing now.
- *Play sessions in the cluster:* API keys in the cluster and a new launcher.
- *A public image on `ghcr.io`:* needs a reading of K8.4 beyond RFD 0038 RL7; the cluster's own registry needs none.
- *velaryon:* amd64 and GPU-busy; he said yes to a Pi 5 (0026 O9).

## Open questions

**For the project owner.** A bare approval leaves each at its default.

- **O1. The route from your Mac** (RFD 0011 O1: "Does he allow that route, for which doors, and for project sessions he runs or himself alone?"). *Default:* yes, this route only: `kubectl exec` by project sessions on this Mac into the world's one pod, with GT2's token, for the front door and the `downdelving` commands above.
- **O2. Shared node.** *Default:* the world shares `oakheart` with Prometheus, gatus and gym. *The other way:* taint the node for the world alone.
