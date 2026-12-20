#!/usr/bin/env python3
"""Heuristic audit: Java public/protected methods without a Rust `fn` of the same snake_case name (or name_suffix).

Usage: python3 tools/method-audit.py [path-prefix]   (run from mindustry-rs/)
False positives are expected (getters ported as fields, interface methods in other files, renamed overloads);
the output is a list to review, not a failure.
"""
import os, re, sys

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
P = os.path.dirname(RS)
prefix = sys.argv[1] if len(sys.argv) > 1 else ""

def snake(name):
    s = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', name)
    s = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', s)
    return s.lower()

method_re = re.compile(r'^\s*(?:@\w+(?:\([^)]*\))?\s+)*(public|protected)\s+(?:(?:static|final|synchronized|abstract|native|default|strictfp)\s+)*(?:<[^>]+>\s+)?[\w\[\]<>?,. ]+?\s+(\w+)\s*\(', re.M)
SKIP = {"toString", "hashCode", "equals", "iterator", "hasNext", "next", "remove", "compareTo", "clone", "run", "get", "dispose", "reset", "main"}
# Methods defined by shared macros / Deref targets in rt/ (a file using them gets their fns).
RT = os.path.join(RS, "arc/arc-core/src/rt")
macro_fns = {}
for f in os.listdir(RT):
    t = open(os.path.join(RT, f), encoding="utf-8").read()
    for mname in re.findall(r'macro_rules!\s+(\w+)', t):
        macro_fns[mname] = set(re.findall(r'\bfn\s+(\w+)', t))
DEREF = {"PrimKeyMap": "prim_key_map.rs", "HashTable": "hash_table.rs", "PrimSeq": "prim_seq.rs"}
deref_fns = {k: set(re.findall(r'\bfn\s+(\w+)', open(os.path.join(RT, v), encoding="utf-8").read())) for k, v in DEREF.items() if os.path.exists(os.path.join(RT, v))}
SKIP |= {"place"}
total = 0
for root, _, files in os.walk(RS):
    if "/target" in root or "/tools" in root:
        continue
    for f in files:
        if not f.endswith(".rs"):
            continue
        path = os.path.join(root, f)
        with open(path, encoding="utf-8", errors="replace") as fh:
            first = fh.readline()
            body = first + fh.read()
        m = re.match(r'// port of: (\S+\.java)', first)
        if not m or not m.group(1).startswith(prefix):
            continue
        jpath = os.path.join(P, m.group(1))
        if not os.path.exists(jpath):
            continue
        java = open(jpath, encoding="utf-8", errors="replace").read()
        # drop comments
        java = re.sub(r'/\*.*?\*/', '', java, flags=re.S)
        java = re.sub(r'//[^\n]*', '', java)
        names = {n for _, n in method_re.findall(java)} - SKIP
        cls = os.path.splitext(os.path.basename(jpath))[0]
        names.discard(cls)
        fns = set(re.findall(r'\bfn\s+(\w+)', body))
        for mname, mf in macro_fns.items():
            if mname + "!" in body:
                fns |= mf
        for k, df in deref_fns.items():
            if k in body:
                fns |= df
        fields = set(re.findall(r'\bpub(?:\(crate\))?\s+(\w+)\s*:', body))
        missing = []
        for n in sorted(names):
            sn = snake(n)
            cand = [sn, sn + "_", "r#" + sn]
            if any(c in fns for c in cand) or any(fn.startswith(sn + "_") for fn in fns):
                continue
            # vtable entry (`name: Self::f` / `name: |..|`) or the Java name cited in a doc comment
            if re.search(r'\b' + re.escape(sn) + r'\s*:\s*(\||Self::|\w+::)', body) or re.search(r'`' + re.escape(n) + r'[(`]', body):
                continue
            # getX/setX/isX ported as a public field
            base = re.sub(r'^(get|set|is)_', '', sn)
            if base in fields or base in fns:
                continue
            missing.append(n)
        if missing:
            total += len(missing)
            print(f"{os.path.relpath(path, RS)}: {' '.join(missing)}")
print(f"TOTAL {total}", file=sys.stderr)
