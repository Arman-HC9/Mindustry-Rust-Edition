#!/usr/bin/env python3
"""Lists the `@Override` methods of the Java classes that the port does not override: tools/override-audit.py [filter]

A class of the port overrides a method when one of its class tables has the entry, or when one of its trait implementations has the function. The names are
compared without the suffixes of the port (`read_revision` = `read`, but `draw_select` is not `draw`). False positives: methods that need no override in the port
(an inherited one already does it), or that are functions of a trait.
"""
import glob, os, re, sys

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
JAVA = os.path.join(os.path.dirname(RS), "Mindustry-160.8/core/src/mindustry")
want = sys.argv[1] if len(sys.argv) > 1 else ""
# the suffixes that the port adds to an overloaded method
SUFFIXES = {"", "revision", "bullet", "content", "vt", "power", "diagonal", "dest", "camera", "base", "driver", "opt", "int", "f"}
KEYWORDS = {"type", "move", "match", "loop", "self", "use", "box", "ref", "in", "gen", "async"}


def snake(n):
    n = re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", n)
    n = re.sub(r"(?<=[A-Z])([A-Z][a-z])", r"_\1", n)
    return n.lower()


def strip(s):
    """without comments and strings (same length for the braces)"""
    s = re.sub(r"/\*.*?\*/", lambda m: re.sub(r"[^\n]", " ", m.group(0)), s, flags=re.S)
    s = re.sub(r"//[^\n]*", "", s)
    return re.sub(r'"(?:\\.|[^"\\\n])*"', '""', s)


def end_of(s, i):
    """the end of the block opened at s[i]"""
    d = 0
    for j in range(i, len(s)):
        if s[j] == "{": d += 1
        elif s[j] == "}":
            d -= 1
            if d == 0: return j
    return len(s)


# the overrides of each class of the port, by simple name
have = {}
bodies = {}
for f in glob.glob(RS + "/mindustry/core/src/**/*.rs", recursive=True):
    s = strip(open(f, encoding="utf-8").read())
    for m in re.finditer(r"^pub struct (\w+)", s, re.M): have.setdefault(m.group(1), set())
    for h in re.finditer(r"^impl(?:<[^>]*>)? (?:([\w:]+)(?:<[^>]*>)? for )?([\w:]+)(?:<[^{]*?>)? \{", s, re.M):
        ty = h.group(2).split("::")[-1]
        body = s[h.end() - 1:end_of(s, h.end() - 1)]
        got = have.setdefault(ty, set())
        if h.group(1):  # a trait
            got.update(re.findall(r"^    fn (\w+)", body, re.M))
            for x in re.findall(r"^    (?:crate::)?(\w+)!\(", body, re.M): got.add("macro:" + x)
        for t in re.finditer(r"const \w+: (?:&'static )?[\w:]*Vt(?:able)? = &?[\w:]*Vt \{", body):
            tb = body[t.end():end_of(body, t.end() - 1)]
            d = 0
            for part in re.finditer(r"[{}()\[\]]|(\w+)\s*:(?!:)", tb):
                c = part.group(0)
                if c in "{([": d += 1
                elif c in "})]": d -= 1
                elif d == 0 and part.group(1): got.add(part.group(1))
        bodies.setdefault(ty, "")
        bodies[ty] += body

missing = 0
for f in sorted(glob.glob(JAVA + "/**/*.java", recursive=True)):
    rel = os.path.relpath(f, JAVA)
    s = strip(open(f, encoding="utf-8").read())
    # named classes with their range
    classes = []
    for m in re.finditer(r"\bclass (\w+)[^{;]*\{", s): classes.append((m.end() - 1, end_of(s, m.end() - 1), m.group(1)))
    for m in re.finditer(r"@Override\s+(?:@\w+(?:\([^)]*\))?\s+)*(?:public|protected)\s+(?:static |final |synchronized )*[\w<>\[\]., ?]+?\s+(\w+)\s*\(([^)]*)\)", s):
        inside = [c for c in classes if c[0] < m.start() < c[1]]
        if not inside: continue
        cls = max(inside)
        # (an anonymous class inside the class: not looked at)
        if re.search(r"new [\w.<>]+\([^;]*\)\s*\{[^}]*$", s[cls[0]:m.start()].rsplit(";", 1)[-1]): continue
        depth = s.count("{", cls[0], m.start()) - s.count("}", cls[0], m.start())
        if depth != 1: continue
        name = snake(m.group(1))
        # (the components are checked by the entity generator; the text of an object, a pooled reset and an iterator have other forms in Rust)
        if cls[2] not in have or cls[2].endswith("Comp") or m.group(1) in ("toString", "reset", "iterator"):
            continue
        got = have[cls[2]]
        if any(g == "get_" + name or g == name or (g.startswith(name + "_") and g[len(name) + 1:] in SUFFIXES) for g in got): continue
        if (want and want not in rel and want not in cls[2]): continue
        # a plain method of the class: written, but maybe not reachable through the object
        note = "  (a method of the struct)" if re.search(r"fn " + name + r"(?:_\w+)?\(", bodies.get(cls[2], "")) else ""
        missing += 1
        print(f"{rel}:{s.count(chr(10), 0, m.start()) + 1}: {cls[2]}.{m.group(1)}({m.group(2).strip()}){note}")
print(f"{missing} overrides to check")
