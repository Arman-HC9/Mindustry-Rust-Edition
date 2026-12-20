#!/usr/bin/env python3
"""Port coverage tracker: maps every Java source file to its expected Rust file.

Usage:
  port-status.py                 summary per crate
  port-status.py --missing [PFX] list Java files without a finished Rust port (optional path prefix filter)
  port-status.py --map FILE.java print the expected Rust path for one Java file
A Java file counts as ported when its Rust file exists, starts with `// port of: <java path>`
and contains no todo!() / unimplemented!() / PORT-INCOMPLETE marker (used for files ported in part
because some dependencies are not ported yet; the marker says what is missing).
"""
import os, re, sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))  # the project root (parent of mindustry-rs/, holding Arc-160.8/ and Mindustry-160.8/)
RS = os.path.join(ROOT, "mindustry-rs")

# (java source root, rust crate dir, rust subdir, strip first package segment?)
ROOTS = [
    ("Arc-160.8/arc-core/src", "arc/arc-core", "src", True),
    ("Arc-160.8/arc-core/unsafe", "arc/arc-core", "src/unsafe_buffers", False),
    ("Arc-160.8/arc-core/test", "arc/arc-core", "tests", False),
    ("Arc-160.8/backends/backend-headless/src", "arc/backend-headless", "src", True),
    ("Arc-160.8/backends/backend-sdl/src", "arc/backend-sdl", "src", True),
    ("Arc-160.8/backends/backend-sdl3/src", "arc/backend-sdl3", "src", True),
    ("Arc-160.8/backends/backend-android/src", "arc/backend-android", "src", True),
    ("Arc-160.8/backends/backend-robovm/src", "arc/backend-robovm", "src", True),
]
for ext in ["arcnet", "discord", "filedialogs", "flabel", "freetype", "fx", "g3d",
            "packer", "profiling", "recorder", "tiled"]:
    ROOTS.append((f"Arc-160.8/extensions/{ext}/src", f"arc/ext-{ext}", "src", True))
ROOTS += [
    ("Mindustry-160.8/annotations/src/main/java", "mindustry/macros", "src", True),
    ("Mindustry-160.8/core/src", "mindustry/core", "src", True),
    ("Mindustry-160.8/desktop/src", "mindustry/desktop", "src", True),
    ("Mindustry-160.8/server/src", "mindustry/server", "src", True),
    ("Mindustry-160.8/tools/src", "mindustry/tools", "src", True),
    ("Mindustry-160.8/tests/src/test/java", "mindustry/tests", "tests", False),
    ("Mindustry-160.8/android/src", "mindustry/android", "src", True),
    ("Mindustry-160.8/ios/src", "mindustry/ios", "src", True),
]
DEFERRED = ("arc/backend-android", "arc/backend-robovm", "mindustry/android", "mindustry/ios")

KEYWORDS = {"as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
            "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod",
            "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait",
            "true", "type", "unsafe", "use", "where", "while", "abstract", "become", "box", "do",
            "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
            "gen", "lib", "main", "build"}

def snake(name):
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", name)
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s)
    s = s.lower()
    return s + "_" if s in KEYWORDS else s

def rust_path(java_rel):
    for jroot, crate, sub, strip in ROOTS:
        if java_rel.startswith(jroot + "/"):
            parts = java_rel[len(jroot) + 1:].split("/")
            if strip and len(parts) > 1:
                parts = parts[1:]
            stem = parts[-1][:-5]
            jdir = os.path.join(ROOT, os.path.dirname(java_rel))
            sib = {snake(d) for d in os.listdir(jdir) if os.path.isdir(os.path.join(jdir, d))} if os.path.isdir(jdir) else set()
            parts = [snake(p) for p in parts[:-1]] + [snake(stem)]
            if parts[-1] in sib:
                parts[-1] += "_class"
            return crate, os.path.join(crate, sub, *parts) + ".rs"
    return None, None

def status(java_rel):
    crate, rp = rust_path(java_rel)
    full = os.path.join(RS, rp)
    if not os.path.exists(full):
        return crate, rp, "missing"
    txt = open(full, encoding="utf-8").read()
    if f"// port of: {java_rel}" not in "\n".join(txt.split("\n")[:3]):
        return crate, rp, "no-header"
    if re.search(r"\b(todo|unimplemented)!\(", txt) or "PORT-INCOMPLETE" in txt:
        return crate, rp, "todo"
    return crate, rp, "done"

def all_java():
    out = []
    for jroot, *_ in ROOTS:
        base = os.path.join(ROOT, jroot)
        for dp, _, fs in os.walk(base):
            if jroot.endswith("/src") and "/test/java" in dp and "tests" not in jroot:
                pass
            for f in fs:
                if f.endswith(".java"):
                    rel = os.path.relpath(os.path.join(dp, f), ROOT)
                    # avoid double-counting nested roots (tests/src/test/java under tests/src)
                    if rust_path(rel)[0] is not None and any(rel.startswith(r + "/") for r, *_ in ROOTS if r == jroot):
                        out.append(rel)
    return sorted(set(out))

def main():
    args = sys.argv[1:]
    if args[:1] == ["--map"]:
        print(rust_path(args[1])[1]); return
    files = all_java()
    if args[:1] == ["--missing"]:
        pfx = args[1] if len(args) > 1 else ""
        for j in files:
            if j.startswith(pfx):
                c, rp, st = status(j)
                if st != "done" and not c.startswith(DEFERRED):
                    print(f"{st:10} {j} -> {rp}")
        return
    per = {}
    for j in files:
        c, rp, st = status(j)
        d = per.setdefault(c, [0, 0])
        d[1] += 1
        d[0] += st == "done"
    td = tt = 0
    for c in sorted(per):
        d, t = per[c]
        tag = " (deferred)" if c.startswith(DEFERRED) else ""
        if not tag:
            td += d; tt += t
        print(f"{c:28} {d:5}/{t:<5} {100*d/t:5.1f}%{tag}")
    print(f"{'TOTAL (desktop+server)':28} {td:5}/{tt:<5} {100*td/tt:5.1f}%")
    sys.exit(0 if td == tt else 1)

if __name__ == "__main__":
    main()
