#!/usr/bin/env python3
"""Calls to a `#[remote]` function that do not go through `Call`: the other players would not see the effect (`tools/remote-audit.py [-a]`).

Java calls `Call.name(...)`; a direct call `Type::name(...)` runs only locally. Prints the direct calls of the port when the Java sources use `Call.name(`
(`-a`: all of them), with the number of `Call.name(` and of direct calls of the Java sources: a few of them are direct in Java too.
"""
import pathlib, re, sys

root = pathlib.Path(__file__).resolve().parent.parent
java = root.parent / "Mindustry-160.8"
sources = {p: p.read_text(encoding="utf-8") for d in ("mindustry/core/src", "mindustry/desktop/src", "mindustry/server/src") for p in (root / d).rglob("*.rs") if "gen_" not in p.parts}
java_text = "\n".join(p.read_text(encoding="utf-8") for d in ("core/src", "desktop/src", "server/src") for p in (java / d).rglob("*.java"))


def camel(name):
    head, *tail = name.split("_")
    return head + "".join(w.capitalize() for w in tail)


remotes = {}
for p, s in sources.items():
    for m in re.finditer(r"#\[(?:mindustry_attrs::)?remote\((.*?)\)\]\s*(?:#\[[^\n]*\]\s*)*pub fn (\w+)", s, re.S):
        owner = re.findall(r"^impl(?:<[^>]*>)? (\w+)", s[: m.start()], re.M)
        remotes[m[2]] = (p, owner[-1] if owner else "")
count = 0
for name, (where, owner) in sorted(remotes.items()):
    calls = len(re.findall(rf"\bCall\.{camel(name)}\(", java_text))
    direct = len(re.findall(rf"(?<!Call\.)(?<!void )\b{camel(name)}\(", java_text))
    if not calls and "-a" not in sys.argv: continue
    for p, s in sources.items():
        for m in re.finditer(rf"\b(\w+)::{name}\(", s):
            if m[1] != owner and not (m[1] == "Self" and p == where): continue
            line = s[: m.start()].count("\n") + 1
            text = s.splitlines()[line - 1].strip()
            if text.startswith("//"): continue
            count += 1
            print(f"{p.relative_to(root)}:{line}: {text[:150]}   [Java: {calls} Call.{camel(name)}, {direct} direct]")
print(f"{count} direct calls, {len(remotes)} remote functions")
