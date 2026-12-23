#!/usr/bin/env python3
"""Methods that hide a virtual method of their parent: tools/shadow-audit.py

`block.draw_base(tile)` goes through the class table when it is the method of `Block`. If `Floor` also has a `pub fn draw_base(&self, …)` that does the work itself,
then the same call on a `&Floor` skips the subclasses (an ore was drawn like a floor). This prints the methods of a struct that have the name of a method of one of
its parents (found with `Deref`) which goes through a table, when they do not.
"""
import glob, os, re

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
files = {f: re.sub(r"//[^\n]*", "", open(f, encoding="utf-8").read()) for f in glob.glob(RS + "/mindustry/*/src/**/*.rs", recursive=True) + glob.glob(RS + "/arc/*/src/**/*.rs", recursive=True)}
TABLE = re.compile(r"\(\s*(?:\(?\*?self\)?[\w.()&*]*|this[\w.()&*]*)\.(?:\w*vt\w*|\w*hooks?|\w*table)(?:\(\)|\.get\(\)|\.borrow\(\))[\w.()]*\.\w+\s*\)\(|\.\w*vt\(\)\.\w+\)\(|\w*vt\.get\(\)\.\w+\)\(")


def block(s, i):
    d = 0
    for j in range(i, len(s)):
        if s[j] == "{": d += 1
        elif s[j] == "}":
            d -= 1
            if not d: return s[i:j + 1]
    return s[i:]


parent, methods = {}, {}
for f, s in files.items():
    for m in re.finditer(r"impl(?:<[^>]*>)? (?:std::ops::)?Deref for (\w+)(?:<[^>]*>)? \{\s*type Target = ([\w:]+)", s): parent[m.group(1)] = m.group(2).split("::")[-1]
    # (the traits with default methods: `impl dyn BlockT`, `trait UnlockableExt`)
    for m in re.finditer(r"^impl(?:<[^>]*>)? (\w+)(?:<[^{]*?>)? \{", s, re.M):
        body = block(s, m.end() - 1)
        for g in re.finditer(r"^    pub(?:\([a-z]+\))? fn (\w+)(?:<[^(]*>)?\(\s*(?:&(?:mut )?self|self: &)", body, re.M):
            i = body.find("{", g.end())
            code = block(body, i) if i > 0 else ""
            methods.setdefault(m.group(1), {})[g.group(1)] = (f, s.count("\n", 0, m.end() - 1 + g.start()) + 1, bool(TABLE.search(code)))

n = 0
for ty in sorted(methods):
    seen, p = set(), parent.get(ty)
    while p and p not in seen:
        seen.add(p)
        for name, (_, _, virtual) in methods.get(p, {}).items():
            mine = methods[ty].get(name)
            if virtual and mine and not mine[2]:
                n += 1
                print(f"{os.path.relpath(mine[0], RS)}:{mine[1]}: {ty}.{name} hides the virtual {p}.{name}")
        p = parent.get(p)
print(f"{len(methods)} types, {n} methods that hide a virtual one")
