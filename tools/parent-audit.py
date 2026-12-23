#!/usr/bin/env python3
"""Compares the parent of each class with the original, then lists the fields that the port never reads: tools/parent-audit.py

A door that extends `WallBuild` instead of `Building` is drawn like a wall. The parent of a class of the port is the target of its `Deref`. A field that Java reads but
that the port never does is often a line written with the wrong field.
"""
import glob, os, re

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
P = os.path.dirname(RS)


def strip(s):
    s = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), s, flags=re.S)
    return re.sub(r"//[^\n]*", "", s)


def snake(n):
    n = re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", n)
    return re.sub(r"(?<=[A-Z])([A-Z][a-z])", r"_\1", n).lower()


rust = {}   # java file -> text of the port
parents = {}  # type -> parent, by file
everything = []
for f in glob.glob(RS + "/mindustry/*/src/**/*.rs", recursive=True) + glob.glob(RS + "/arc/*/src/**/*.rs", recursive=True):
    raw = open(f, encoding="utf-8").read()
    s = strip(raw)
    everything.append(s)
    m = re.match(r"// port of: (\S+)", raw)
    if m: rust[m.group(1)] = (f, s)
    for d in re.finditer(r"impl(?:<[^>]*>)? (?:std::ops::)?Deref for (\w+)(?:<[^>]*>)? \{\s*type Target = ([\w:]+)", s):
        parents.setdefault(d.group(1), set()).add(d.group(2).split("::")[-1])

wrong = 0
for rel, (f, s) in sorted(rust.items()):
    path = os.path.join(P, rel)
    if not os.path.exists(path): continue
    j = strip(open(path, encoding="utf-8").read())
    for m in re.finditer(r"\bclass (\w+)(?:<[^{]*?>)?\s+extends\s+([\w.]+)", j):
        cls, parent = m.group(1), m.group(2).split(".")[-1]
        have = parents.get(cls)
        if have and parent not in have and not re.search(r"Comp$", cls):
            wrong += 1
            print(f"{os.path.relpath(f, RS)}: {cls} extends {'/'.join(sorted(have))} instead of {parent}")
print(f"{wrong} classes with another parent")

# fields that the file of the class uses in Java, but that the file of the port only declares
unread = 0
for rel, (f, s) in sorted(rust.items()):
    path = os.path.join(P, rel)
    # (the fields of the components are read through generated accessors)
    if "/core/src" not in rel or "/comp/" in rel or not os.path.exists(path): continue
    j = strip(open(path, encoding="utf-8").read())
    seen = set()
    for m in re.finditer(r"^\s*(?:(?:public|protected|private|final|transient|volatile|@\w+(?:\([^)]*\))?)\s+)+(?!static|class|interface|enum|abstract|return)[\w<>\[\]., ?]+?\s+(\w+(?:\s*=[^;,]*)?(?:,\s*\w+(?:\s*=[^;,]*)?)*)\s*;", j, re.M):
        for part in re.split(r",(?![^()<]*[)>])", m.group(1)):
            name = re.match(r"\s*(\w+)", part)
            if not name or name.group(1) in seen: continue
            name = name.group(1)
            seen.add(name)
            r = snake(name)
            if not re.search(r"\bpub(?:\([a-z]+\))? (?:r#)?" + r + r"_?\s*:|^\s+" + r + r"_?\s*:", s, re.M): continue
            used = len(re.findall(r"(?<![\w])" + name + r"\b(?!\s*=[^=])", j)) - ("=" not in part)
            # (in the port: a use that is not a declaration, an initial value or a write)
            mine = len(re.findall(r"\." + r + r"_?\b(?!\s*(?:\.\s*set\s*\(|=[^=]))", s)) + len(re.findall(r"\b(?:get_)?" + r + r"_?\(", s))
            if used > 0 and not mine:
                unread += 1
                print(f"{os.path.relpath(f, RS)}: {r} is not used ({used} uses in Java)")
print(f"{unread} fields not used in their file")
