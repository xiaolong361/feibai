#!/usr/bin/env python3
"""Generate Feibai's Japanese dictionary from Mozc dictionary_oss files."""

import argparse
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="Mozc dictionary_oss directory")
    parser.add_argument("output", type=Path, help="output dictionary")
    args = parser.parse_args()

    entries = {}
    for path in sorted(args.source.glob("dictionary[0-9][0-9].txt")):
        with path.open(encoding="utf-8") as source:
            for line in source:
                fields = line.rstrip("\n").split("\t")
                if len(fields) not in (5, 6):
                    raise ValueError(f"{path}: invalid dictionary row")
                reading, _, _, cost, word = fields[:5]
                key = (reading, word)
                cost = int(cost)
                entries[key] = min(entries.get(key, cost), cost)
    if not entries:
        raise ValueError(f"no Mozc dictionary entries in {args.source}")
    with args.output.open("w", encoding="utf-8", newline="\n") as output:
        output.write("# Mozc dictionary_oss; see data/dicts/MOZC-LICENSE.txt\n")
        for (reading, word), cost in sorted(entries.items()):
            output.write(f"{reading}\t{word}\t{cost}\n")


if __name__ == "__main__":
    main()
