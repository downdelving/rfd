+++
number = 38
title = "Power loss on Goldentooth: a new reading for his world on one Pi 5 (with RFD 0039)"
state = "discussion"
kind = "founding"
reserve = true
authors = [
  { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-goldentooth-rfd-author" },
]

[[reviews]]
role = "generalist"
verdict = "object"
date = "2026-12-16"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-rfd0038-generalist-g7k2" }

[[reviews]]
role = "dissenter"
verdict = "object"
date = "2026-12-16"
reviewer = { harness = "claude-code", model = "claude-opus-5-5", session = "2026-12-16-gt-dissenter-q4m8" }
+++

# Power loss on Goldentooth: a new reading for his world on one Pi 5

## Decision

**In short, for the project owner:**

1. *What this is.* The "new reading" you picked. Moving your world to Goldentooth ends the power-loss reading that covered this Mac (RFD 0026 PL4 item 2, as RFD 0033 carries it: "The new home needs its own test or a new reading"). This RFD is that new reading, for one Pi 5 (`oakheart` by default) with the data on its NVMe and the ledger's second copy on its boot SD card. RFD 0039 (`gate`, `rfd` #115) does the move itself. Both are accepted by one acceptance pull request and your one review.
2. *What it does not show.* That either disk keeps what it says it saved. No plug is pulled. The CI runs and the kill loops show the order of writes when a process dies, not that a disk honours a flush. The SD card is the weaker disk. Both copies sit behind one power supply, so one cut can lose the same tail of both, silently.
3. *What it adds over the Mac's reading.* After an unclean end the server holds: it stays up, serves nothing and writes nothing until a session clears that run on your word (RL3). Kubernetes restarts it by itself, so remembering is not enough; the code does it.
4. *The off-switch* is K7 as written: remove the setting and restart. On this node the server, with K7's setting off, revokes the passes, opens no door at all (the milestone door included) and holds (RL6). Any session can do it at once with one command.
5. *Two readings of founding text* sit here so RFD 0039 reads none: what "removing the setting" is on this node (RL6), and that the cluster's own image registry and your `goldentooth/gitops` repository count as your machines for K8.4 (RL7).
6. *What ends it.* Everything in PL4, plus: reflashing, replacing or reformatting either disk; an unplanned boot from anything but the SD card; moving node; a chaos experiment reaching the world (RL5).
7. *Cost.* Nothing bought. Model use for the evidence, shared with RFD 0039: about $700 to $900, a guess; at $900 the work stops and comes back to you.
8. *Yours:* O1, the node, with a default.

**Kind.** `founding`. PL1 to PL4 are fixed ground, changed only by a superseding founding RFD (RFD 0026, carried by 0028 and 0033); a reading of founding text that lets exception 5 count as closed is founding matter too (0022, "Exception 5": "A `gate` RFD cannot close it itself"). RL6 reads K7 and RL7 reads K8.4, both fixed text of RFD 0025. RFD 0039 replaces gate 3's fact, which only a `gate` RFD may do (0008 G2). Under 0008's rule for kinds ("No kind outranks another") neither may hold the other's matter, so there are two RFDs, as 0033 and 0034 were.

**Marking.** `reserve = true`, as every founding RFD (0017 T1). It takes up the matter of RFDs 0006, 0011, 0025 (K7 and K8.4, read by RL6 and RL7), 0026, 0028 and 0033, all marked (T3).

**Not delegable.** Founding (0033 DG2 item 3). It needs your approval (`registry/ratification.toml`; 0017 T2).

**Beside RFD 0033, not superseding it** (the author's choice; reviewers should test it). PL4 item 2 names "a new reading" as the way back, so supplying one carries out PL4; it does not change PL1 to PL4. This RFD restates none of them. RL1 to RL5 only narrow. RL6 changes nothing in K7: the setting is still removed, the start still revokes every live pass, and the switch is still anyone's at once; it says only how the setting's removal takes effect at once where the setting sits in an image. RL7 reads where K8.4's "his machines" ends. If a reviewer holds that any of these changes fixed text, the fallback is a narrow supersession of RFD 0033 on the 0033-for-0028 pattern, with nothing changed but those items.

**The gates (0008 I16, as 0034 reads it).** 1 No. 2 No. 3 No: RFD 0039 moves fact 3; this RFD moves nothing. 4 No. 5 No. 6 Yes: it lets exception 5 count as closed for his world on new hardware without the verification it names, as 0026 did on the Mac. Nothing opens here: the reading is *applied* only by RFD 0039, accepted together with this RFD.

Sources, read on 2026-12-16: `AGENTS.md`; RFDs 0006 (P3, P19, P20, P22, P32, O1), 0008 (I15 to I17), 0011 (K1, Z2, O1, O4), 0017, 0022, 0025 (K5 to K8, Z17 to Z20), 0026, 0028, 0030, 0033, 0034, 0035, 0036; `server`'s `main` at `c38ce82` (`.github/`, `deploy/`, `scripts/project-pass`, `crates/downdelving/src/{serve,uselog,config}.rs`, `crates/store/src/ledger.rs`); `~/Projects/goldentooth` gitops at `d97657a` (`infrastructure/local-path-nvme-provisioner/`, `netboot/` with `eeprom-update-pi5-job.yaml`, `matchbox-groups.yaml`, `matchbox-profiles.yaml`, `kustomization.yaml` and `ha/README.md`, `chaos-mesh/release.yaml`, `docker-registry/`), `cluster/talconfig.yaml`, clog 091 and 094; goldentooth-mcp `get_node_status` and `get_pods` (2026-12-16). Both round-1 reviews on `rfd` #114 and #115, and the controller's rulings on them of 2026-12-16 (R1 to R7), which are the controller's, not his.

## Why

His words, quoted whole in the owner-record section that `rfd` #114's description drafts, and that the acceptance commit carries (RFD 0034 R1 step 2):

- 2026-12-16T18:32:32.963Z, as his answer to the controller's question (an AskUserQuestion tool result): "Wait, we're hosting this on Goldentooth, right? So why don't we host the second ledger in Goldentooth as well?"
- 2026-12-16T18:33:29.558Z: "Yes, let's go straight to Goldentooth."
- 2026-12-16T21:55:41.425Z: he picked the option labelled "New reading (Recommended)", whose label and text the controller wrote ("A founding RFD reading, with no physical test. CI's crash runs plus an arm64 run and a kill loop on the node's own disks back it."), and "Use the boot SD card".
- 2026-12-16T23:42:04.353Z: told that two things had been misstated (the controller cannot accept the move; there is no Pi power-loss test, only a reading) and what Goldentooth costs against this Mac, he picked "Goldentooth anyway".

These pick the host, the route (a reading, not plug-pulls) and the second device. They are not his approval of this text, and they answer no question here. On 2026-12-09 he deferred the Mac's test "for the time being" (RFD 0026, "Why"); a plug-pull test on a Pi 5 is still the way to close exception 5 outright (PL4 item 1).

## What was checked of the hardware

- The four Pi 5s (`manderly`, `norcross`, `oakheart`, `payne`) are arm64, 16 GiB, Ubuntu 25.10 (live `get_node_status`); the rest of the cluster runs Talos.
- Each boots Ubuntu from an SD card and has a 932 GB NVMe formatted XFS, mounted at `/var/lib/longhorn` (clog 091; `eeprom-update-pi5-job.yaml` mounts "the SD card boot partition", `/dev/mmcblk0p1`). Not re-checked live: no read tool shows block devices. RL1 makes the server check it at every start.
- `local-path-nvme` provisions under `/var/lib/longhorn/local-path-provisioner` on the NVMe. A hostPath outside `/var/lib/longhorn`, on the root filesystem, is on the SD card.
- SD write performance is poor (clog 094: 723 IOPS), enough for an append-only ledger at play rates.
- **Netboot.** Every Pi 5's MAC has a matchbox group with a Talos install profile (`matchbox-groups.yaml`: `oakheart` to `talos-oakheart`), and the netboot stack is live (`netboot/kustomization.yaml` includes `ha/`). The Pi 5 EEPROM job sets `BOOT_ORDER 0xf21`, "SD(1) -> net(2)", and its notes say "SD boot fails -> network boot -> TFTP -> Talos install". Whether that boot order is set on any Pi 5 today was not checkable read-only. `talconfig.yaml` lists no Pi 5, so what that install would write, and where, is unknown. No Pi 5 is free of this, so the choice of node does not avoid it; RL1 and RL5 deal with it.
- **Chaos Mesh.** Its daemon runs privileged on every Pi 5 (`chaos-mesh/release.yaml`; live `chaos-daemon-g7rzp` on `oakheart`), with no namespace filter.

**Why `oakheart`** (a default; O1). It is outside the netboot set (kube-vip, dnsmasq and matchbox float on `manderly`, `norcross` and `payne`) and holds no SeaweedFS or Loki state (on `norcross` and `payne`). It holds Prometheus's volume, and it is the Pi 5 EEPROM job's default target; that job ends in a reboot, which RL5 makes an unclean end.

## Proposal

PL1 to PL4, as RFD 0033 carries them, apply to his world served on the node RL1 names exactly as they applied on the Mac, read with RL1 to RL7. Exception 5 stays open for the milestone door served on any other machine: the milestone door is never served on Goldentooth (RL6; RFD 0039 GT5).

**RL1. Where the reading holds** *(fixed)*.

1. One named Pi 5 (default `oakheart`, O1). The data directory on that node's NVMe, by a local hostPath or `local-path-nvme` volume, never Longhorn, SeaweedFS or any network or replicated volume (0006 P22). The ledger's second copy on the same node's boot SD card, by hostPath outside `/var/lib/longhorn`.
2. The server refuses to start unless the data directory's copy and the second copy are on different *disks*: each file's device is followed through `/sys/dev/block/<major>:<minor>` to its whole disk, and the two disks must differ. A device it cannot follow to a disk refuses too. This is stricter than the `st_dev` check the ledger already makes, which two partitions of one disk pass.
3. The deployment pull request records `findmnt` and `lsblk` output for both paths, read on the node, and the node's live boot order.
4. Before the world first starts there, the matchbox group that would serve the node's MAC a Talos install is removed, by his gitops change (RFD 0039 GT6). So an SD card that fails can make the node boot from the network, but not install over its disks.
5. At every start the server replays both copies and refuses unless they agree entry for entry (`ledger.rs`, "The two copies must then agree"). That is the read-back of the SD copy. It reads through the page cache when the node has not rebooted, so it catches a copy that is damaged or cut short, not one that was never flushed.

**RL2. PL2 item 1 on Linux** *(fixed)*. For each unclean run RL3 names, the machine's own record on that node is: the node's boot time (Prometheus `node_boot_time_seconds`), the container's termination state, reason and exit code for that run, where Kubernetes still holds it, and the node's events. A boot during the run, a termination that is not a clean exit after SIGTERM, or no answer, counts as PL2 item 1's power loss or hard reset. It is read for the oldest uncleared unclean run first, not for the newest termination. Read with read-only tools, changing nothing (0011 Z2).

**RL3. The refusal, enforced** *(fixed)*. The reading holds only while the deployed server does this, with the host setting RFD 0039 GT4 names:

1. At start, before it writes anything (no `start` record, no ledger opened, no pass revoked, nothing bound), it reads the use log. Every run with a `start` and no `stop` that `<data>/cleared` does not name is an *unclean run*.
2. With any unclean run, it *holds*: it writes one line to standard error naming those runs, binds nothing, serves nothing, writes nothing in the data directory or the second copy, and waits until it is stopped. Kubernetes sees a running container, so there is no restart loop, and no restart can add a run that looks clean. A hold is not a start: nothing is opened and no pass can be used, so K7's "at that start" is the next start that is not a hold.
3. *Clearing* is one command, run by a project session through `kubectl exec` into the held pod: `downdelving clear --data <data> --run <run> --issue <url>`. It appends that run and the issue to `<data>/cleared`, syncs it, and stops the held process, which Kubernetes then restarts. The session runs it only on his recorded word for that run, quoted in the issue PL2 item 5 asks for. Nothing in the code can check that word: the credential that can run `clear` can run it without him. That rests on honesty, as 0011 O4 already names for sessions with the server's user.
4. The refusal, the hold and `clear` are a narrowing, built by a reviewed `server` pull request with kill and LazyFS tests (0022 S8.2).

**RL4. Evidence for this reading** *(fixed)*. Each run below, and the `server` commit it ran on, is cited in this section at P, before his review, not in the acceptance commit (0034 R1 steps 3 and 5). They are run again on any commit later deployed there (PL3, read for this node). "Failed" and "not run" count as not passing.

1. `ci` and `crash` pass on the commit put to him, as PL3 says, every tool's own tests included (RFD 0036's board tests among them).
2. The same short kill loops pass on `ubuntu-24.04-arm` on that commit's tree. This needs a workflow change, his (`.github/`).
3. A kill loop on the node: a Job pinned to the node runs the arm64 test binary against directories on the NVMe and on the SD card, 300 kills (a guess). It shows that the code's order of writes holds on those filesystems and that kernel when a process dies. A process kill keeps the page cache, so it shows nothing about flushes; it is here because the option he picked named it.
4. RL3 and RL6: in CI, a real SIGKILL (not a SIGTERM) at each point the crash tests already arm, then three back-to-back starts that each hold, then `clear` and a start that serves; a K7-off start that revokes, binds nothing and holds. On the node, in the rehearsal namespace, the same with a real SIGKILL of the server: Chaos Mesh `container-kill` or `kill -KILL` from the host. `kubectl delete pod --force --grace-period=0` may still send SIGTERM first, so each kill is confirmed by exit code 137 and a run with no `stop`.
5. A second server on the same data directory is refused by the ledger's file lock (`ledger.rs`, `try_lock`): shown in the rehearsal by starting one by `kubectl exec` beside the running one.

Cited runs (placeholders until the runs exist; this list is filled before round 2):

- `server` commit put to him: **[PENDING: commit]**
- item 1: **[PENDING: `ci` run URL]**, **[PENDING: `crash` run URL]**
- item 2: **[PENDING: arm64 run URL]**
- item 3: **[PENDING: node kill loop Job log, issue or comment URL]**
- item 4: **[PENDING: CI test names and run URL; rehearsal record URL]**
- item 5: **[PENDING: rehearsal record URL]**

**RL5. What else ends it** *(fixed)*. Beside PL4:

1. the SD card or NVMe is reflashed, replaced, reformatted or moved;
2. the node boots from anything but its SD card, or its OS is reinstalled (the netboot notes recommend reflashing the Pi 5s, and Talos on them is a stated plan, clog 091);
3. the world, its data or the second copy moves to another node;
4. a Chaos Mesh experiment, or any other fault injection, selects the world's namespace or pod, or injects disk faults on that node, while the world is deployed;
5. the image running is not one built from the commit RL4 cites, or a later commit whose runs passed.

A move needs its own test or new reading, as PL4 item 2 says. Before any planned reflash, the world is stopped cleanly and the reading reported spent.

**RL6. K7 on this node** *(fixed)*, a reading of 0025 K7, which is used as written: "removing the setting and restarting".

1. With the host setting RFD 0039 GT4 names, a start with K7's setting off revokes every live project pass as K7 says, then binds no door at all, the milestone door included, and holds as RL3 item 2 does. So the milestone door is never served on the node, whatever starts it: a restart, a recreated StatefulSet or an uncordon.
2. K7's setting sits in a deployment file inside the image, so "removing the setting" at once is done by `downdelving off --data <data> --issue <url>` through `kubectl exec`. It writes `<data>/k7-off`, naming the issue K7 asks for, syncs it, and stops the server cleanly. Every later start reads that file as K7's setting removed, until a deployment file carrying a new recorded word of his replaces it (the file names the word it turned off). The `server` pull request removing the setting from the file follows.
3. Any project session may run `off` at once, without asking (K7). Nothing is released or deleted (K7; 0008 I20).

**RL7. K8.4 on this node** *(fixed)*, a reading of 0025 K8.4 ("Nothing under this route is posted, registered or made outside the project's repositories and his machines"). For his world on Goldentooth, "his machines" covers the cluster's own image registry (`registry.goldentooth.net`, which stores on his cluster) and his repository `goldentooth/gitops`, which describes only his machines. The manifests there may name the namespace, the workloads, the Role and the image digest. They carry no pass, DID, ledger content, account record or world data. Nothing under this route goes to any other registry or host, `ghcr.io` included.

## What is risked

As RFD 0026's table, with these differences:

| What | On this node | How bad |
|---|---|---|
| Both ledger copies | Behind one Pi 5 power supply, as on the Mac. A cut can lose the same tail of both. | As 0026: silent |
| The second copy | On a consumer SD card. It is less likely than the NVMe to honour a flush. SD cards wear out and fail whole, and the ledger's appends add wear to the card that also holds the root filesystem. | Medium: one copy left; the server refuses a missing or empty copy beside a ledger with entries (`server` #65), and refuses copies that disagree (RL1 item 5) |
| A failed SD card | The node may boot from the network (if its boot order allows), where the matchbox group would serve a Talos install of unknown target. | High until RL1 item 4's gitops change; then the node fails to boot, and RL5 item 2 ends the reading |
| Restarts | Kubernetes restarts the pod on its own. | Closed by RL3's hold |
| Other workloads | Prometheus, gatus and gym share the node and its NVMe. A kubelet eviction or OOM kill of the world's pod is an unclean end, and the world holds until his word. | Low; costs his attention (RFD 0039 asks for Guaranteed QoS) |
| Chaos Mesh | Its privileged daemon runs on the node with no namespace filter. | Ends the reading (RL5 item 4) |
| `goldentooth/gitops` is public | It ties the project to his personal infrastructure in public, by name. | Low; nothing private is in the manifests (RL7) |

0006 O1 stays open for both devices.

## What this leaves open

- The plug-pull test (PL4 item 1). He did not pick it; it stays the way to close exception 5 outright.
- 0026 O10 (a second copy on another machine). Not required.
- Snapshots and unattended restore (0006 P23 to P25).

## Alternatives

- *Plug-pulls on the Pi 5,* about 20 cuts (he did not pick it).
- *A USB SSD for the second copy:* money, his; he picked the SD card.
- *The second copy on another node.* No rule bars it: 0006 P22 binds the data directory, not the second location. It would sit behind a different power supply, so one cut could no longer lose the same tail of both silently. Against it: a network write in every ledger commit (latency), and a ledger that refuses writes whenever that node or the network is down. He picked the SD card; the acceptance ask puts this trade to him in one line.
- *No RL3, sessions remembering:* Kubernetes makes forgetting automatic.
- *Scale to 0 as the off-switch* (round 1): it dropped K7's revocation, lived only in cluster state, and needed a credential that could scale back up. RL6 replaces it.

## Open questions

**For the project owner.** A bare approval leaves it at its default.

- **O1. The node.** *Default:* `oakheart`. Another Pi 5 is the same reading if named before acceptance; `manderly`, `norcross` and `payne` also carry the netboot service.

Not a question: every unclean end on the node, an OOM kill or a node crash included, waits for his word before the world serves again (PL2, RL3).
