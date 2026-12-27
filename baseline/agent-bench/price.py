# Copyright 2026 NotoriousPyro
#
# Use of this source code is governed by an MIT-style
# license that can be found in the LICENSE file or at
# https://opensource.org/licenses/MIT.
"""What the runs of Codex and Vibe in baseline/final cost by list price.

Neither reports a cost. Text that a model reads again from its cache is much
cheaper than new text, so a count of all tokens says little about it.
"""
import gzip
import json
import statistics
from pathlib import Path

# Dollars per million tokens on 2026-12-27: new input, cached input, output.
# https://developers.openai.com/api/docs/pricing (standard, short context)
# https://docs.mistral.ai/inference/pricing
PRICES = {"sol": (2, 0.1, 10), "astra": (8, 0.4, 40), "mistral": (0.21, 0.025, 0.6)}
NEW = {"ui-escape", "deepinfer-schema", "kiri-ports"}
FINAL = Path(__file__).parent.parent / "final"


def cost(name, run):
    use, (new, cached, output) = run["usage"], PRICES[name]
    again = use.get("cached_input_tokens", 0)
    return ((use["input_tokens"] - again) * new + again * cached + use["output_tokens"] * output) / 1e6


def split(runs):
    return [r for r in runs if r["arm"] == "none"], [r for r in runs if r["arm"] == "freecg"]


def questions(title, name, runs):
    """The change of the medians of each question, and their mean per group."""
    without, with_it = split(runs)
    change = {}
    for q in sorted({r["repo"] for r in runs}):
        a, b = (statistics.median(cost(name, r) for r in rs if r["repo"] == q) for rs in (without, with_it))
        change[q] = b / a - 1
    for group in ("new", "famous"):
        of = [c for q, c in change.items() if (q in NEW) == (group == "new")]
        if of:
            print(f"{title} {name:8}{group:7}{statistics.mean(of):+.0%}")
    print("   ", ", ".join(f"{q} {c:+.0%}" for q, c in change.items()))


def callers(name, without, with_it):
    a, b = (statistics.mean(cost(name, r) for r in rs) for rs in (without, with_it))
    print(f"callers {name:8}${a:.4f} ${b:.4f} {b / a - 1:+.0%}")


def load(name):
    return json.loads(gzip.decompress((FINAL / name).read_bytes()))


first, last = load("agents-3.0.json.gz"), load("agents-3.0-fixed.json.gz")
short = lambda model: next(n for n in PRICES if n in model)
for name in PRICES:
    questions("low ", name, last["questions"][name])
for part in first["questions"]:
    if part["effort"] == "high" and part["agent"] != "claude":
        questions("high", short(part["model"]), part["runs"])
for part in first["callers_after_fix"]:
    name = short(part["model"])
    without, with_it = split(part["runs"])
    callers(name, without, last["callers_mistral"] if name == "mistral" else with_it)
