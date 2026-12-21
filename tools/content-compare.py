#!/usr/bin/env python3
"""Compares the content of the original game with the one of the port, field by field: `tools/content-compare.py <java dump> <rust dump> [group]`.

The dumps are written by `java -Ddump=<out> ModDump <data folder>` (oracle/modcheck/ModDump.java) and `mindustry-tools dump-content <data
folder> <out>` for the same data folder (see tools/content-compare.sh). Differences are grouped by class and field, with an example;
with a group name (`UnitType.speed`) every difference of that group is listed. `?` values are not compared.

`tools/content-compare.py --golden <java dump> <java messages> <out>` keeps the messages and the contents that the mod oracle/modcheck/mod makes
or patches, for the test oracle_mod_content.
"""
import collections, os, re, sys


def read(path):
    out = {}
    with open(path, encoding="utf-8") as fh:
        for l in fh:
            k, sep, v = l.rstrip("\n").partition(" = ")
            if sep:
                # (the text of an error may hold the address of an object)
                out[k] = re.sub(r"([A-Za-z])@[0-9a-f]+\b", r"\1@#", v) if k.startswith("error:") else v
    return out


def close(a, b):
    """The sampled functions are printed with three decimals, rounded differently by the two languages."""
    if not a.startswith(("progress ", "interp ")) or not b.startswith(a.split()[0]):
        return False
    x, y = a.split()[1:], b.split()[1:]
    return len(x) == len(y) and all(abs(float(p) - float(q)) < 0.0015 for p, q in zip(x, y))


def grouping(dumps):
    """`path -> Class.field`"""
    classes = {k[:-6]: v for d in dumps for k, v in d.items() if k.endswith(".class")}

    def group(path):
        # the longest prefix that is an object, then the field below it
        i = len(path)
        while True:
            i = max(path.rfind(".", 0, i), path.rfind("[", 0, i))
            if i < 0:
                return path
            if path[:i] in classes:
                rest = path[i + 1:]
                return classes[path[:i]] + "." + re.sub(r"\[.*?\]", "[]", re.sub(r"\.\d+", ".#", rest))

    return group


def golden(dump, messages, out):
    mod = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "oracle/modcheck/mod")
    # the files that patch a content of the game have its name
    patched = {os.path.splitext(f)[0] for _, _, files in os.walk(mod + "/content") for f in files}
    with open(messages, encoding="utf-8") as fh:
        lines = fh.readlines()
    values = {k: v for k, v in read(dump).items() if not v.startswith("?")}
    # the usual value of a field says nothing about the mod
    group = grouping([values])
    counts = collections.defaultdict(collections.Counter)
    for k, v in values.items():
        counts[group(k)][v] += 1
    usual = {g: c.most_common(1)[0] for g, c in counts.items()}
    with open(out, "w", encoding="utf-8") as fh:
        fh.writelines("# " + l for l in lines)
        for k, v in values.items():
            name = re.split(r"[.:]", k)[1]
            value, count = usual[group(k)]
            if (name.startswith("parser-check") or name in patched) and not (v == value and count > 5 and not k.endswith(".class")):
                fh.write(f"{k} = {v}\n")


def main():
    if sys.argv[1] == "--golden":
        return golden(*sys.argv[2:5])
    java, rust = read(sys.argv[1]), read(sys.argv[2])
    only = sys.argv[3] if len(sys.argv) > 3 else None
    group = grouping([rust, java])
    kinds = {"value": collections.OrderedDict(), "missing in the port": collections.OrderedDict(), "only in the port": collections.OrderedDict()}
    unknown = collections.Counter()
    compared = 0
    # below an object of another class or a missing one, only the object is reported
    def hidden(path, other):
        i = len(path)
        while True:
            i = max(path.rfind(".", 0, i), path.rfind("[", 0, i))
            if i < 0:
                return False
            if path[:i] + ".class" in java and path[:i] + ".class" in rust:
                return java[path[:i] + ".class"] != rust[path[:i] + ".class"]
            if other.get(path[:i]) is not None and path[:i] + ".class" not in other:
                return True

    for k, j in java.items():
        r = rust.get(k)
        if r is not None:
            if r.startswith("?") or j.startswith("?"):
                if r.startswith("?") and not j.startswith("?"):
                    unknown[group(k)] += 1
                continue
            compared += 1
            if r != j and not close(r, j):
                kinds["value"].setdefault(group(k), []).append((k, j, r))
        elif not j.startswith("?") and not hidden(k, rust):
            kinds["missing in the port"].setdefault(group(k), []).append((k, j, "-"))
    for k, r in rust.items():
        if k not in java and not r.startswith("?") and not hidden(k, java):
            kinds["only in the port"].setdefault(group(k), []).append((k, "-", r))

    print(f"{compared} values compared, {sum(len(x) for x in kinds['value'].values())} different")
    for kind, groups in kinds.items():
        if only is None and groups:
            print(f"\n== {kind}")
        for g, items in sorted(groups.items(), key=lambda x: -len(x[1])):
            if only is not None:
                if g == only:
                    for k, j, r in items:
                        print(f"{k}: java {j[:110]} | port {r[:110]}")
                continue
            k, j, r = items[0]
            if k.startswith("error:"):
                print(f"       {k}\n         java {j}\n         port {r}")
                continue
            print(f"{len(items):6} {g}   e.g. {k}: java {j[:70]} | port {r[:70]}")
    if only is None and unknown:
        print("\n== not compared by the port's dump: " + ", ".join(f"{g} ({n})" for g, n in unknown.most_common()))


if __name__ == "__main__":
    main()
