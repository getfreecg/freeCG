#!/usr/bin/env python3
# Copyright 2026 NotoriousPyro
#
# Use of this source code is governed by an MIT-style
# license that can be found in the LICENSE file or at
# https://opensource.org/licenses/MIT.
"""Find the lines of the pinned commit that the fix of each question changed.

python baseline/plain-questions/lines.py CLONES SPLIT

It reads the diffs from GitHub with `gh` and writes `lines/SPLIT.json`: by question and
file, the first and last line of each place. A fix can be younger than the pinned commit,
so each hunk is looked up by its text. One with too little of it left is not counted.
"""
import argparse, concurrent.futures, glob, json, os, re, subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
parser = argparse.ArgumentParser()
parser.add_argument("clones")
parser.add_argument("split")
args = parser.parse_args()


def hunks(diff):
    """Each hunk as path, line, old text and the positions in it that change."""
    out, path, hunk = [], None, None
    for line in diff.split("\n"):
        if line.startswith("diff --git"):
            path = hunk = None
        elif hunk is None and line.startswith("--- a/"):
            path = line[6:].rstrip("\r")
        elif line.startswith("@@") and path:
            hunk = (path, int(re.match(r"@@ -(\d+)", line)[1]), [], [])
            out.append(hunk)
        elif hunk and line[:1] in ("-", " "):
            if line[0] == "-":
                hunk[3].append(len(hunk[2]))
            hunk[2].append(line[1:].strip())
        elif hunk and line[:1] == "+":
            # New text belongs to the line before it.
            hunk[3].append(max(0, len(hunk[2]) - 1))
    return out


def find(old, near, lines):
    """Where the old text is, close to `near`, or nothing."""
    text = [i for i, line in enumerate(old) if line]
    best = (0, 0, 0)
    for at in range(max(0, near - 400), min(len(lines), near + 400)):
        same = sum(at + i < len(lines) and lines[at + i] == old[i] for i in text)
        best = max(best, (same, -abs(at + 1 - near), at))
    return best[2] if best[0] >= max(3, len(text) * 0.6) else None


def places(repo, question):
    owner, name, _, number = question["pull"].rstrip("/").split("/")[-4:]
    diff = subprocess.run(["gh", "api", "repos/%s/%s/pulls/%s" % (owner, name, number), "-H", "Accept: application/vnd.github.v3.diff"],
                          capture_output=True)
    if diff.returncode:
        print("no diff for", question["id"], diff.stderr.decode("utf-8", "replace").strip()[:200])
        return question["id"], {}, 0, 0
    diff = diff.stdout.decode("utf-8", "replace")
    found, kept, lost = {}, 0, 0
    for path, near, old, marks in hunks(diff):
        if path not in question["expected"]:
            continue
        file = os.path.join(args.clones, repo, path)
        lines = [line.strip() for line in open(file, encoding="utf-8", errors="replace").read().split("\n")]
        at = find(old, near, lines)
        if at is None:
            lost += 1
            continue
        kept += 1
        ranges = found.setdefault(path, [])
        for line in sorted({min(len(lines), at + 1 + mark) for mark in marks}):
            if ranges and line - ranges[-1][1] <= 3:
                ranges[-1][1] = max(ranges[-1][1], line)
            else:
                ranges.append([line, line])
    return question["id"], found, kept, lost


jobs = []
for file in sorted(glob.glob(os.path.join(HERE, "*.json"))):
    data = json.load(open(file, encoding="utf-8"))
    if isinstance(data, dict) and data.get("split") == args.split and "questions" in data:
        jobs += [(os.path.basename(file)[:-5], q) for q in data["questions"]]
with concurrent.futures.ThreadPoolExecutor(6) as pool:
    done = list(pool.map(lambda job: places(*job), jobs))
os.makedirs(os.path.join(HERE, "lines"), exist_ok=True)
with open(os.path.join(HERE, "lines", args.split + ".json"), "w", encoding="utf-8", newline="\n") as f:
    json.dump({name: found for name, found, _, _ in done if found}, f, separators=(",", ":"))
    f.write("\n")
print("%d questions, %d places found, %d not" % (sum(bool(d[1]) for d in done), sum(d[2] for d in done), sum(d[3] for d in done)))
