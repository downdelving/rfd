#!/usr/bin/env python3
"""Place n seats at points far apart in a space of named axes.

Why this exists: when a model is asked to write "n different positions" it
writes n variations on the position it already favours. Here a script chooses
the positions instead. A topic is described as a few axes, each with a handful
of values; a position is one value on every axis; the script picks n positions
that differ from each other on as many axes as possible. The uncomfortable
corners of the space get a seat because nobody was asked whether they liked them.

Usage:
    spread.py AXES.json N [--seed S]

AXES.json:
    {
      "topic": "one line naming what is being decided",
      "axes": [
        {"name": "origin", "question": "...", "values": {"key": "what this value means", ...}},
        ...
      ],
      "forbid": [ {"axis-a": "value", "axis-b": "value"}, ... ]   (optional)
    }

"forbid" lists combinations that contradict themselves; any position containing
every pair in one entry is left out of the space.

Output: JSON on stdout, a list of n positions, each a mapping of axis name to
value key. The same seed always gives the same answer.

Method: distance between two positions is the number of axes on which they
differ. From many random starting points, build a set greedily (always add the
position farthest from those already chosen), then keep the set whose closest
pair is farthest apart; ties go to the larger total distance, then to the set
that uses the most distinct values, so no value is left unheard without need.
"""
import argparse
import itertools
import json
import random
import sys


def load_space(spec):
    """Every allowed position, as a tuple of value keys in axis order."""
    names = [a["name"] for a in spec["axes"]]
    index = {n: i for i, n in enumerate(names)}
    forbid = [[(index[k], v) for k, v in entry.items()] for entry in spec.get("forbid", [])]
    points = []
    for combo in itertools.product(*[list(a["values"]) for a in spec["axes"]]):
        if any(all(combo[i] == v for i, v in entry) for entry in forbid):
            continue
        points.append(combo)
    return names, points


def distance(a, b):
    return sum(1 for x, y in zip(a, b) if x != y)


def score(chosen):
    """Higher is better: closest pair, then total distance, then distinct values used."""
    pairs = [distance(a, b) for a, b in itertools.combinations(chosen, 2)]
    used = len({(i, v) for p in chosen for i, v in enumerate(p)})
    return (min(pairs) if pairs else 0, sum(pairs), used)


def greedy(points, n, rng):
    chosen = [rng.choice(points)]
    while len(chosen) < n:
        best, best_key = [], None
        for p in points:
            if p in chosen:
                continue
            key = score(chosen + [p])
            if best_key is None or key > best_key:
                best, best_key = [p], key
            elif key == best_key:
                best.append(p)
        chosen.append(rng.choice(best))
    return chosen


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("axes")
    ap.add_argument("n", type=int)
    ap.add_argument("--seed", type=int, default=None)
    ap.add_argument("--restarts", type=int, default=200)
    args = ap.parse_args()

    with open(args.axes) as f:
        spec = json.load(f)
    names, points = load_space(spec)
    if args.n > len(points):
        sys.exit(f"asked for {args.n} positions but the space only holds {len(points)}")

    rng = random.Random(args.seed)
    best, best_key = None, None
    for _ in range(args.restarts):
        candidate = greedy(points, args.n, rng)
        key = score(candidate)
        if best_key is None or key > best_key:
            best, best_key = candidate, key
    rng.shuffle(best)  # seat order carries no meaning
    json.dump([dict(zip(names, p)) for p in best], sys.stdout, indent=2)
    print()
    print(f"closest pair differs on {best_key[0]} of {len(names)} axes; "
          f"{best_key[2]} of {sum(len(a['values']) for a in spec['axes'])} values heard",
          file=sys.stderr)


if __name__ == "__main__":
    main()
