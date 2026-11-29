"""Rebuilds underlines.txt, the game's modifier wording with its underlined words in [brackets].

The source is the RePoE community export of the game's data. After a game patch, download
https://repoe-fork.github.io/poe2/stat_translations/stat_descriptions.min.json
and run:  python make_underlines.py path/to/stat_descriptions.min.json
"""
import json
import re
import sys
from pathlib import Path

with open(sys.argv[1], encoding="utf-8") as source:
    entries = json.load(source)

lines = set()
for entry in entries:
    for variant in entry.get("English", []):
        for line in variant["string"].split("\n"):
            line = line.strip()
            if not line or "#" in line or "[DNT" in line:
                continue
            # [Key|shown words] and [shown words] both become [shown words]; numbers become #.
            line = re.sub(r"\[(?:[^\]|]*\|)?([^\]|]*)\]", r"[\1]", line)
            lines.add(re.sub(r"\{[^}]*\}", "#", line))

out = Path(__file__).with_name("underlines.txt")
out.write_bytes(("\n".join(sorted(lines)) + "\n").encode("utf-8"))
print(f"{len(lines)} lines -> {out}")
