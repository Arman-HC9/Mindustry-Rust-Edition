#!/usr/bin/env python3
"""Calls to the method of a parent class where the original calls the overridden one: `tools/virtual-audit.py`.

`(Building::VT.accept_item)(this, ..)` is `super.acceptItem(..)`. When the Java file of the class never calls `super.acceptItem(`, the call should have been
`this.accept_item(..)`: the subclasses (or the class itself) are skipped. Static calls such as `Building::accept_item(this, ..)` are reported too.
"""
import pathlib, re

root = pathlib.Path(__file__).resolve().parent.parent
project = root.parent


def camel(name):
    head, *tail = name.rstrip("_").split("_")
    return head + "".join(w.capitalize() for w in tail)


count = 0
for path in sorted((root / "mindustry/core/src").rglob("*.rs")) + sorted((root / "arc/arc-core/src").rglob("*.rs")):
    text = path.read_text(encoding="utf-8")
    first = text.split("\n", 1)[0]
    if not first.startswith("// port of: "): continue
    java = project / first[12:].strip()
    if not java.exists(): continue
    jt = java.read_text(encoding="utf-8")
    for i, line in enumerate(text.split("\n"), 1):
        if line.strip().startswith("//"): continue
        for m in re.finditer(r"\((?:[A-Za-z_]+::)*([A-Z]\w+)::(\w*VT)\.(\w+)\)\(", line):
            name = camel(m[3])
            if re.search(rf"\bsuper\.{name}\(", jt): continue
            # (the port splits some Java overloads and constructors: `init_content` = `init`…)
            alias = {"damageTeam": "damage", "changeTeamPower": "changeTeam", "controlObj": "control", "senseContent": "sense", "setPropContent": "setProp", "initContent": "init", "initBlock": "init", "readRevision": "read", "drawBase": "draw", "getDefault": "get"}.get(name)
            if alias and re.search(rf"\bsuper\.{alias}\(", jt): continue
            count += 1
            print(f"{path.relative_to(root)}:{i}: {line.strip()[:170]}")
print(f"{count} calls of a parent method that the original does not make")
