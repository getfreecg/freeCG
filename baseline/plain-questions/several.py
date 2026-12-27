#!/usr/bin/env python3
# Copyright 2026 NotoriousPyro
#
# Use of this source code is governed by an MIT-style
# license that can be found in the LICENSE file or at
# https://opensource.org/licenses/MIT.
"""Join each three questions about one repository into a question that asks for several things.

python baseline/plain-questions/several.py OUT

OUT is a folder for `--questions` of baseline/explore-eval/run.py.
"""
import glob, json, os, sys

HERE, OUT = os.path.dirname(os.path.abspath(__file__)), sys.argv[1]
os.makedirs(os.path.join(OUT, "lines"), exist_ok=True)
for split in ("tuning", "held-out"):
    lines, places = json.load(open(os.path.join(HERE, "lines", split + ".json"), encoding="utf-8")), {}
    for file in sorted(glob.glob(os.path.join(HERE, "*.json"))):
        data = json.load(open(file, encoding="utf-8"))
        if not isinstance(data, dict) or data.get("split") != split or "questions" not in data:
            continue
        joined = []
        for i in range(0, len(data["questions"]) - 2, 3):
            three = data["questions"][i:i + 3]
            name = "+".join(q["id"] for q in three)
            joined.append(dict(id=name, style="several", question="; ".join(q["question"].strip().rstrip(".") for q in three),
                               expected=sorted({f for q in three for f in q["expected"]})))
            places[name] = found = {}
            for q in three:
                for f, ranges in lines.get(q["id"], {}).items():
                    found.setdefault(f, []).extend(ranges)
        json.dump({**data, "questions": joined}, open(os.path.join(OUT, os.path.basename(file)), "w", encoding="utf-8"))
    json.dump(places, open(os.path.join(OUT, "lines", split + ".json"), "w", encoding="utf-8"))
    print(split, len(places))
