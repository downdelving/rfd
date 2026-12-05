#!/usr/bin/env python3
"""Draw seats for a hearing and write one plain-language file per seat.

Usage:
    prepare.py AXES.json N SEED OUTDIR PREFIX

Runs spread.py (same directory) on AXES.json, saves the draw as
OUTDIR/PREFIX-draw.json, and writes OUTDIR/PREFIX-1.md ... PREFIX-N.md. Each
file states one seat's value on every axis in words, so an agent can be handed
its seat without seeing the others or the machinery.
"""
import json
import os
import subprocess
import sys

axes_path, n, seed, outdir, prefix = sys.argv[1:6]
here = os.path.dirname(os.path.abspath(__file__))
draw = subprocess.run(
    [sys.executable, os.path.join(here, "spread.py"), axes_path, n, "--seed", seed],
    check=True, capture_output=True, text=True)
sys.stderr.write(draw.stderr)
seats = json.loads(draw.stdout)
with open(axes_path) as f:
    spec = json.load(f)
os.makedirs(outdir, exist_ok=True)
with open(os.path.join(outdir, f"{prefix}-draw.json"), "w") as f:
    json.dump(seats, f, indent=2)
for i, seat in enumerate(seats, 1):
    lines = [f"# {prefix.capitalize()} {i}", "", spec["topic"], ""]
    for axis in spec["axes"]:
        lines.append(f"- **{axis['question']}** {axis['values'][seat[axis['name']]]}")
    with open(os.path.join(outdir, f"{prefix}-{i}.md"), "w") as f:
        f.write("\n".join(lines) + "\n")
    print(f"{prefix} {i}: " + ", ".join(f"{k}={v}" for k, v in seat.items()))
