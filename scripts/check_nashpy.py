"""Cross-check the pure Nash equilibria found by `equilibre` against Nashpy.

Usage (from the repository root):
    python3 -m venv .venv && .venv/bin/pip install nashpy
    .venv/bin/python scripts/check_nashpy.py examples/*.game

Exits with status 1 if any game disagrees.
"""

import re
import subprocess
import sys

import nashpy
import numpy as np


def parse(path):
    """Read a .game file: row names, column names, row payoffs, column payoffs."""
    lines = [l for l in open(path) if l.strip() and not l.lstrip().startswith("#")]
    columns = [c.strip() for c in lines[0].split("|")[1:]]
    rows, a, b = [], [], []
    for line in lines[1:]:
        parts = [p.strip() for p in line.split("|")]
        rows.append(parts[0])
        cells = [tuple(float(x) for x in p.split(",")) for p in parts[1:]]
        a.append([c[0] for c in cells])
        b.append([c[1] for c in cells])
    return rows, columns, np.array(a), np.array(b)


def nashpy_pure(path):
    """Pure equilibria according to Nashpy (support enumeration)."""
    rows, columns, a, b = parse(path)
    found = set()
    for s, t in nashpy.Game(a, b).support_enumeration(tol=1e-9):
        if s.max() > 1 - 1e-9 and t.max() > 1 - 1e-9:
            found.add(f"({rows[s.argmax()]}, {columns[t.argmax()]})")
    return found


def cli_pure(path):
    """Pure equilibria printed by the `equilibre` command of this repository."""
    out = subprocess.run(
        ["cargo", "run", "-q", "-p", "equilibre-cli", "--", path],
        capture_output=True, text=True, check=True,
    ).stdout
    section = out.split("Pure Nash equilibria", 1)[1]
    return set(re.findall(r"^\s+(\(.+?\))\s+payoffs", section, re.MULTILINE))


def main(paths):
    failed = False
    for path in paths:
        ours, theirs = cli_pure(path), nashpy_pure(path)
        status = "ok" if ours == theirs else "MISMATCH"
        failed |= ours != theirs
        print(f"{status:8} {path}: {sorted(ours) or 'none'}")
        if ours != theirs:
            print(f"         nashpy: {sorted(theirs) or 'none'}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
