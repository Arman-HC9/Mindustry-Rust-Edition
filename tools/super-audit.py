#!/usr/bin/env python3
"""Looks for `super.method()` calls that skip a class: tools/super-audit.py

In the port a class table is `const VT: XVt = XVt { method: Self::method, ..Parent::VT }` and `super.method()` is `(Parent::VT.method)(this)`. A call through
the table of a more distant ancestor is only right when no class in between overrides the method. This prints the calls where one does, then the
methods that a class defines under the name of a table entry without putting them in its table.
"""
import glob, os, re, sys

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
files = {f: open(f, encoding="utf-8").read() for f in glob.glob(RS + "/mindustry/core/src/**/*.rs", recursive=True) + glob.glob(RS + "/arc/*/src/**/*.rs", recursive=True)}

# tables: (type, table name) -> (parent type, parent table, {method: line})
tables = {}
for f, s in files.items():
    for m in re.finditer(r"const (\w+): (?:&'static )?[\w:]*Vt(?:able)? = (?:&)?[\w:]*Vt \{", s):
        # the impl block that contains the table
        head = [h for h in re.finditer(r"^impl(?:<[^>]*>)? (?:[\w:]+(?:<[^>]*>)? for )?([\w:]+)(?:<[^{]*>)? \{", s[:m.start()], re.M)]
        if not head: continue
        ty = head[-1].group(1).split("::")[-1]
        depth, i = 1, m.end()
        while depth and i < len(s):
            depth += {"{": 1, "}": -1}.get(s[i], 0)
            i += 1
        body = s[m.end():i - 1]
        p = re.search(r"\.\.(?:[\w:]*?)(\w+)::(\w+)\s*,?\s*$", body.strip())
        # fields at depth 0 only
        own, d, field = set(), 0, ""
        for part in re.finditer(r"[{}()\[\]]|(\w+)\s*:(?!:)|,", body):
            t = part.group(0)
            if t in "{([": d += 1
            elif t in "})]": d -= 1
            elif d == 0 and part.group(1): own.add(part.group(1))
        tables[(ty, m.group(1))] = (p and (p.group(1), p.group(2)), own, f)


def chain(ty, table):
    """the class, its parent… for one kind of table"""
    out = []
    cur = (ty, table)
    while cur in tables and cur not in out:
        out.append(cur)
        cur = tables[cur][0]
        if cur is None: break
    if cur and cur not in out: out.append(cur)
    return out


found = 0
for f, s in sorted(files.items()):
    heads = [(h.start(), h.group(1).split("::")[-1]) for h in re.finditer(r"^impl(?:<[^>]*>)? (?:[\w:]+(?:<[^>]*>)? for )?([\w:]+)(?:<[^{]*>)? \{", s, re.M)]
    for m in re.finditer(r"\((?:[\w:]*?)(\w+)::(\w+)\.(\w+)\)\(", s):
        anc, table, method = m.groups()
        cls = [t for p, t in heads if p < m.start()]
        if not cls or (cls[-1], table) not in tables: continue
        c = chain(cls[-1], table)
        if (anc, table) not in c: continue
        between = c[1:c.index((anc, table))]
        skipped = [t for t, tb in between if method in tables[(t, tb)][1]]
        if skipped:
            found += 1
            print(f"{os.path.relpath(f, RS)}:{s.count(chr(10), 0, m.start()) + 1}: {cls[-1]} calls {anc}.{method}, overridden in {', '.join(skipped)}")

# methods written in a class but absent from its table: nobody can call them through the object
kinds = {}  # table struct -> its fields
for f, s in files.items():
    for m in re.finditer(r"^pub struct (\w*Vt(?:able)?) \{(.*?)^\}", s, re.M | re.S):
        kinds[m.group(1)] = set(re.findall(r"^\s*pub (\w+)\s*:", m.group(2), re.M))
unused = 0
for f, s in sorted(files.items()):
    for m in re.finditer(r"const (\w+): (?:&'static )?(?:[\w:]*::)?(\w*Vt(?:able)?) = ", s):
        head = [h for h in re.finditer(r"^impl(?:<[^>]*>)? (?:[\w:]+(?:<[^>]*>)? for )?([\w:]+)(?:<[^{]*>)? \{", s[:m.start()], re.M)]
        if not head: continue
        ty = head[-1].group(1).split("::")[-1]
        t = tables.get((ty, m.group(1)))
        if not t: continue
        for h in re.finditer(r"^impl(?:<[^>]*>)? " + ty + r"(?:<[^{]*>)? \{(.*?)^\}", s, re.M | re.S):
            for g in re.finditer(r"^    (?:pub(?:\([a-z]+\))? )?fn (\w+)\(this: &(?:dyn|Rc<dyn) (\w+)", h.group(1), re.M):
                n = re.sub(r"(_vt|_base)$", "", g.group(1))
                if n in kinds.get(m.group(2), ()) and n not in t[1] and not g.group(1).endswith("_base"):
                    line = s.count(chr(10), 0, h.start(1) + g.start()) + 1
                    unused += 1
                    print(f"{os.path.relpath(f, RS)}:{line}: {ty}.{g.group(1)} is not in {ty}::{m.group(1)}")
print(f"{len(tables)} class tables, {found} calls to check, {unused} methods outside their table")
