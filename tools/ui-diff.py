#!/usr/bin/env python3
"""Compares the element trees written by oracle/uicheck/UiTour.java and mindustry/core/src/ui_tour.rs: tools/ui-diff.py <java dump> <rust dump> [-v] [-s step]… [-k key]…

Without option: the number of differences per screen, then the differences grouped by kind. `-s <regex>` shows every difference of the screens that match,
`-k <key>` keeps only some properties (`text`, `size`…; `tree` = missing or added elements), `-v` shows everything.
"""
import collections, difflib, re, sys

args = sys.argv[1:]
files = []
steps, keys, verbose = [], [], False
while args:
    a = args.pop(0)
    if a == "-v": verbose = True
    elif a == "-s": steps.append(args.pop(0))
    elif a == "-k": keys.append(args.pop(0))
    else: files.append(a)

# lines of the log that depend on the machine or on the language of the runtime
IGNORED_EVENTS = [r"log err Failed to fetch community servers", r"^log warn .*(Discord|restricted)"]


WRAPPED = {("SettingsTable", "Table"), ("SideBar", "Element"), ("Minimap", "Table"), ("CoreItemsDisplay", "Table"), ("ItemsDisplay", "Table")}


class Node:
    __slots__ = ("cls", "props", "kids", "prefix", "line")

    def __init__(self, cls, props, prefix, line):
        self.cls, self.props, self.prefix, self.line, self.kids = cls, props, prefix, line, []

    def label(self):
        p = self.props
        t = p.get("text") or p.get("image") or p.get("name") or ""
        if not t:
            for k in self.kids:
                t = k.label().split(" ", 1)[-1] if k.label().count(" ") else ""
                if t: break
        return f"{self.prefix}{self.cls} {t[:60]}".strip()

    def key(self):
        """what identifies the element when two lists of children are aligned"""
        return (self.prefix, self.cls, self.props.get("text", self.props.get("image", "")) if not self.kids else self.label())


def read(path):
    res = {}
    cur = None
    for n, line in enumerate(open(path, encoding="utf-8", errors="replace"), 1):
        line = line.rstrip("\n")
        if line.startswith("=== "):
            cur = res[line[4:]] = {"events": [], "root": Node("(screen)", {}, "", n)}
            stack = [(-1, cur["root"])]
            continue
        if line.startswith("! "):
            if not any(re.search(r, line[2:]) for r in IGNORED_EVENTS): cur["events"].append(line[2:])
            continue
        # (the state of the game: see tools/sim-diff.py)
        if line.startswith("# "): continue
        depth = len(line) - len(line.lstrip(" "))
        parts = line.strip(" ").split("\t")
        head, props = parts[0], collections.OrderedDict()
        for p in parts[1:]:
            k, _, v = p.partition("=")
            if k in props: k += "2"
            props[k] = v
        prefix, cls = ("tooltip:", head[8:]) if head.startswith("tooltip:") else ("", head)
        node = Node(cls, props, prefix, n)
        while stack[-1][0] >= depth: stack.pop()
        stack[-1][1].kids.append(node)
        stack.append((depth, node))
    return res


def close(a, b, tol=0.61):
    """two lists of numbers that only differ by rounding"""
    try:
        x, y = [float(v) for v in a.split(",")], [float(v) for v in b.split(",")]
    except ValueError:
        return False
    return len(x) == len(y) and all(abs(i - j) <= tol for i, j in zip(x, y))


def compare(j, r, path, out):
    if j.cls == "View":
        for n in (j, r): n.kids.sort(key=lambda k: (k.props.get("imageStyle", ""), k.props.get("name", "")))
    # (a class of the port may wrap the element instead of extending it)
    if j.cls != r.cls and (j.cls, r.cls) not in WRAPPED and not (j.cls.endswith(("Dialog", "ColorPicker")) and r.cls in ("BaseDialog", "Dialog")): out.append(("class", path, f"{j.cls} -> {r.cls}", j, r))
    for k in list(j.props) + [k for k in r.props if k not in j.props]:
        a, b = j.props.get(k), r.props.get(k)
        if a == b: continue
        if a is not None and b is not None and k in ("pos", "size", "scroll", "scale") and close(a, b): continue
        # (the space before AM/PM depends on the version of the JVM)
        if k == "text" and a is not None and b is not None and a.replace("\u202f", " ") == b.replace("\u202f", " "): continue
        # the text of the frame rate
        if k == "size" and j.props.get("name") == "fps/ping": continue
        # the rules of the editor are written back when the dialog is hidden (they are not shared with the game like in Java)
        if k == "listeners" and j.cls == "CustomRulesDialog" and int(b) == int(a) + 1: continue
        # the image of a button is set from its style when it is drawn
        if k == "image" and "whiteui" in (a, b) and path and path[-1].startswith("ImageButton"): continue
        out.append((k, path, f"{'(none)' if a is None else a or 'yes'} -> {'(none)' if b is None else b or 'yes'}", j, r))
    ja, ra = [k.key() for k in j.kids], [k.key() for k in r.kids]
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, ja, ra, autojunk=False).get_opcodes():
        if op == "equal" or (op == "replace" and i2 - i1 == j2 - j1):
            for a, b in zip(j.kids[i1:i2], r.kids[j1:j2]): compare(a, b, path + [a.label()], out)
            continue
        # unequal number of elements: pair those of the same class in order, the others are missing or added
        jl, rl = j.kids[i1:i2], r.kids[j1:j2]
        sm = difflib.SequenceMatcher(None, [k.cls for k in jl], [k.cls for k in rl], autojunk=False)
        for o, a1, a2, b1, b2 in sm.get_opcodes():
            if o == "equal":
                for a, b in zip(jl[a1:a2], rl[b1:b2]): compare(a, b, path + [a.label()], out)
            else:
                for a in jl[a1:a2]: out.append(("tree", path, f"missing {a.label()}", a, None))
                for b in rl[b1:b2]: out.append(("tree", path, f"added {b.label()}", None, b))


java, rust = read(files[0]), read(files[1])
total = collections.Counter()
kinds = collections.defaultdict(list)
print(f"{len(java)} screens (original game), {len(rust)} (port)")
missing = [s for s in java if s not in rust]
if missing: print("screens only in the original game:", ", ".join(missing[:20]))
extra = [s for s in rust if s not in java]
if extra: print("screens only in the port:", ", ".join(extra[:20]))
same = 0
for name, j in java.items():
    if name not in rust: continue
    r = rust[name]
    out = []
    if j["events"] != r["events"]:
        out.append(("events", [], f"{j['events']} -> {r['events']}", None, None))
    compare(j["root"], r["root"], [], out)
    if keys: out = [o for o in out if o[0] in keys]
    if not out:
        same += 1
        continue
    show = verbose or any(re.search(s, name) for s in steps)
    if not steps or show:
        c = collections.Counter(o[0] for o in out)
        print(f"{name}: {len(out)} differences ({', '.join(f'{k} {n}' for k, n in c.most_common(8))})")
    if show:
        for k, path, text, a, b in out:
            print(f"   [{k}] {' > '.join(path[-3:])}: {text[:400]}  (J{a.line if a else '-'} R{b.line if b else '-'})")
    for k, path, text, a, b in out:
        total[k] += 1
        kinds[(k, text if k not in ("pos", "size") else k)].append(name + ": " + " > ".join(path[-2:]))
print(f"{same} identical screens")
if not steps:
    print("differences by property:", ", ".join(f"{k} {n}" for k, n in total.most_common()))
    print("most frequent:")
    for (k, t), l in sorted(((x, y) for x, y in kinds.items() if x[0] not in ("pos", "size")), key=lambda x: -len(x[1]))[:40]:
        print(f"  {len(l):5} [{k}] {t[:200]}   e.g. {l[0][:120]}")
