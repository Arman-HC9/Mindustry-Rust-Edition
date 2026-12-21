#!/usr/bin/env python3
"""Heuristic audit of double borrows of the generated `RefMut` component accessors (`unit.stack()`, `state.wind_vector()`...).

A `RefMut` temporary lives until the end of its statement, and until the end of the block when it is in the head of `for`, `match`
or `if let`/`while let`. This lists the places where such a borrow is held while the same object is used again or handed to a
function: review them by hand (false positives are expected).

Usage (from mindustry-rs/, after a build): python3 tools/borrow-audit.py
"""
import glob, os, re

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ACC = set()
for f in glob.glob(RS + "/target/*/build/mindustry-core*/**/out/gen/*.rs", recursive=True):
    for m in re.finditer(r"fn (\w+)\(&self\) -> (?:std::cell::)?RefMut<", open(f).read()):
        ACC.add(m.group(1))
ACC -= {"color", "region", "timer", "in_"}
USE = re.compile(r"\b([a-z_]\w*)\.(%s)\(\)" % "|".join(sorted(ACC)))
HEAD = re.compile(r"^\s*(?:\}\s*else\s+)?(for\b.+\bin\b|match\b|if let\b|while let\b)")

found = 0
for f in sorted(glob.glob(RS + "/mindustry/*/src/**/*.rs", recursive=True)):
    lines = open(f).read().split("\n")
    for i, line in enumerate(lines):
        code = line.split("//")[0]
        for m in USE.finditer(code):
            obj, acc = m.group(1), m.group(2)
            why = None
            head = HEAD.match(code)
            if head and m.start() > head.end(1) - 1 and code.rstrip().endswith("{"):
                # the borrow lives for the whole block: is the object used inside it?
                depth, j, body = code.count("{") - code.count("}"), i + 1, []
                while j < len(lines) and depth > 0:
                    body.append(lines[j].split("//")[0])
                    depth += body[-1].count("{") - body[-1].count("}")
                    j += 1
                # (even `.clone()` keeps the guard alive: the temporary of the head lives until the end of the block)
                if re.search(r"\b%s\b" % obj, "\n".join(body)):
                    why = "held over the block"
            else:
                rest = code[:m.start()] + " " + code[m.end():]
                # the object again in the same call, after or before the borrow
                if re.search(r"\b(%s)\(.*\b%s\b" % (acc, obj), rest) or (
                    re.search(r"\w+(::\w+)*\([^()]*(\([^()]*\))*[^()]*\b%s\b" % obj, rest) and "(" in code[:m.start()]
                ):
                    why = "borrowed inside a call using the same object"
            if why:
                found += 1
                print(f"{os.path.relpath(f, RS)}:{i + 1}: {obj}.{acc}() {why}: {line.strip()[:130]}")
print(f"TOTAL {found} to review")
