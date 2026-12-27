# Copyright 2026 NotoriousPyro
#
# Use of this source code is governed by an MIT-style
# license that can be found in the LICENSE file or at
# https://opensource.org/licenses/MIT.

"""List the links that differ between two graphs of freeCG for the same checkout.

python baseline/accuracy/changed.py LANGUAGE REPO OLD.sqlite NEW.sqlite

If no link is gone or new, the accuracy of the old graph also holds for the new one,
without asking the compiler again. A link is what score.py calls a link.
"""
import collections, json, os, sys

sys.dont_write_bytecode = True
import score


def links(database, language, repo):
    texts = {}

    def text(file):
        if file not in texts:
            with open(os.path.join(repo, file), encoding="utf-8", errors="replace") as f:
                texts[file] = f.read().split("\n")
        return texts[file]

    graph = score.Graph(database, language, text)
    return {(file, first, last, *graph.nodes[target][1:4]) for file, first, last, target in graph.links}


def main():
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    language, repo, old, new = sys.argv[1:]
    score.LANGUAGE = language
    old, new = (links(database, language, repo) for database in (old, new))
    gone, added = sorted(old - new, key=str), sorted(new - old, key=str)
    for sign, rows in (("-", gone), ("+", added)):
        for file, first, _, name, where, line in rows:
            print("%s %s:%s  %s  %s:%s" % (sign, file, first, name, where, line))
    print(json.dumps(collections.OrderedDict(old=len(old), new=len(new), gone=len(gone), added=len(added))))


if __name__ == "__main__":
    main()
