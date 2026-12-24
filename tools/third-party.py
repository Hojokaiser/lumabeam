#!/usr/bin/env python3
"""Lists the Rust packages in a build with their license texts.

    cargo metadata --format-version 1 --locked --filter-platform <target> | tools/third-party.py > THIRD-PARTY.txt

Several builds go into one list when their metadata comes one after the other.
"""
import json, pathlib, sys

found = {}
for line in filter(str.strip, sys.stdin):
    meta = json.loads(line)
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    todo, used = [meta["resolve"]["root"]], set()
    while todo:
        i = todo.pop()
        if i in used:
            continue
        used.add(i)
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] != "dev" for k in d["dep_kinds"])]
    used.discard(meta["resolve"]["root"])
    found |= {p["id"]: p for p in meta["packages"] if p["id"] in used}
packages = sorted(found.values(), key=lambda p: (p["name"], p["version"]))

print("Third-party software in LumaBeam\n")
print("LumaBeam is built with these Rust packages. Slint is used under GPL-3.0 (see LICENSE).\n")
texts = {}
for p in packages:
    print(f"{p['name']} {p['version']}: {p['license'] or 'see its license text'}  {p['repository'] or ''}".rstrip())
    folder = pathlib.Path(p["manifest_path"]).parent
    for f in sorted(folder.iterdir()):
        if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE")):
            texts.setdefault(f.read_text(errors="replace").strip(), []).append(f"{p['name']} {p['version']}")
print("\nAlso inside: the Rust standard library (MIT OR Apache-2.0, https://github.com/rust-lang/rust).")
for text, names in texts.items():
    print("\n" + "=" * 78 + "\n" + ", ".join(names) + "\n" + "=" * 78 + "\n\n" + text)
