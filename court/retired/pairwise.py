#!/usr/bin/env python3
"""Show how each pair of positions fares head to head on the bench's ballots.

Usage: pairwise.py JUDGE_FILE [JUDGE_FILE ...]

A check on the run-off count in tally.py, not a replacement for it. If one
position beats every other head to head, the ruling is robust to the counting
rule; if the head-to-head results form a cycle, the ruling depends on the rule
and should be reported as fragile.
"""
import itertools
import re
import sys


def read_ballot(path):
    with open(path) as f:
        for line in f:
            m = re.match(r"\s*\**BALLOT\**\s*:\s*\**\s*([\d,\s]+)", line)
            if m:
                return [int(x) for x in re.findall(r"\d+", m.group(1))]
    sys.exit(f"{path}: no BALLOT line found")


ballots = [read_ballot(p) for p in sys.argv[1:]]
cands = sorted({c for b in ballots for c in b})
wins = {c: 0 for c in cands}
for a, b in itertools.combinations(cands, 2):
    fa = sum(1 for bal in ballots if a in bal and (b not in bal or bal.index(a) < bal.index(b)))
    fb = len(ballots) - fa
    winner = a if fa > fb else b
    wins[winner] += 1
    print(f"{a} v {b}: {fa}-{fb}  -> {winner}")
top = [c for c in cands if wins[c] == len(cands) - 1]
print(f"beats every other position head to head: {top[0] if top else 'none (cycle)'}")
