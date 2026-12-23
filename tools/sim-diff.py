#!/usr/bin/env python3
"""Compares the states of the game written by the two tours (see tools/ui-compare.sh):

    tools/sim-diff.py <java dump> <rust dump> [-n <lines>] [-s <step regex>] [-t <tolerance>] [-a] [-1]

For each step whose state differs (`-a`: for every step, `-1`: only for the first one of a game, before the steps `+…` that follow it): the number of objects that differ, then the first ones. Units, buildings and bullets are
paired by place. The comparison is exact (to the decimals asked by `world:<decimals>`) unless a tolerance is given.
With `random:true` in the steps: the first random number that is drawn at a different place. The exit code is 1 if a step differs.
"""
import argparse, collections, re, struct, sys, zlib

parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
parser.add_argument("java")
parser.add_argument("rust")
parser.add_argument("-n", type=int, default=3)
parser.add_argument("-s", default="")
parser.add_argument("-t", type=float, default=0)
parser.add_argument("-a", action="store_true")
parser.add_argument("-1", dest="first", action="store_true")
args = parser.parse_args()


def read(path):
    """step -> (the lines of the state, the random numbers)"""
    steps, state, random = {}, None, None
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.rstrip("\n")
        if line.startswith("=== "): state, random = steps[line[4:]] = ([], [])
        elif state is None: pass
        elif line.startswith("# "): state.append(line[2:])
        elif line.startswith("! game "): state.append(line[2:])
        elif line.startswith("! random "): random.append(line[9:])
        elif line.startswith("! trace "): state.append(line[2:])
    return steps


def key(line):
    """what identifies an object: the block and the place of a building, the type of a unit or bullet"""
    w = line.split(" ")
    if w[0] == "trace": return " ".join(w[:3])
    return " ".join(w[:3] if w[0] == "B" else w[:2] if w[0] in "Ub" else w[:1])


def place(line):
    for w in line.split(" ")[1:4]:
        try:
            x, y = w.split(",")
            return float(x), float(y)
        except ValueError:
            pass
    return 0, 0


def close(a, b):
    x, y = re.split(r"[,:=]", a), re.split(r"[,:=]", b)
    if len(x) != len(y): return False
    for i, j in zip(x, y):
        try:
            if i != j and abs(float(i) - float(j)) > args.t: return False
        except ValueError:
            return False
    return True


def inflate(d):
    i = d.find(b"\x78\x9c")
    if i < 4: return d
    n = struct.unpack(">i", d[i - 4:i])[0]
    try: return d[:i - 4] + zlib.decompress(d[i:i + n]) + d[i + n:]
    except zlib.error: return d


def data(a, b):
    """what differs between two objects written as in a save (`bytes:true`), without the last bit of the floats: Math.sin… of Java is not StrictMath"""
    # (the code of the processors is compressed: another zlib gives other bytes)
    a, b = [inflate(bytes.fromhex(x[5:])) for x in (a, b)]
    if len(a) != len(b): return f"{len(a)} bytes {a.hex()[:160]}", f"{len(b)} bytes {b.hex()[:160]}"
    i = 0
    while i < len(a):
        if a[i] != b[i]:
            for size, kind in (4, ">f"), (8, ">d"):
                for k in range(max(0, i - size + 1), min(i, len(a) - size) + 1):
                    x, y = struct.unpack(kind, a[k:k + size])[0], struct.unpack(kind, b[k:k + size])[0]
                    if a[k:i] == b[k:i] and 1e-12 < abs(x) < 1e9 and abs(x - y) <= max(args.t, 2e-6 * abs(x)): break
                else: continue
                i = k + size - 1
                break
            else: return f"data[{i}] {a[max(0, i - 6):i].hex()}[{a[i:i + 10].hex()}", f"{b[i:i + 10].hex()}]"
        i += 1


def fields(a, b):
    """the fields that differ"""
    x, y = [{(p.partition("=")[0] if "=" in p else i): p for i, p in enumerate(l.split(" "))} for l in (a, b)]
    if "data" in x and "data" in y and x["data"] != y["data"]:
        d = data(x["data"], y["data"])
        x["data"], y["data"] = d or ("", "")
    return [(x.get(k, "-"), y.get(k, "-")) for k in list(x) + [k for k in y if k not in x] if x.get(k) != y.get(k) and not (args.t and k in x and k in y and close(x[k], y[k]))]


def pairs(a, b):
    ca, cb = collections.Counter(a), collections.Counter(b)
    others = collections.defaultdict(list)
    for l in (cb - ca).elements(): others[key(l)].append(l)
    for l in (ca - cb).elements():
        same = others.get(key(l))
        if same:
            x, y = place(l)
            o = min(same, key=lambda o: (place(o)[0] - x) ** 2 + (place(o)[1] - y) ** 2)
            same.remove(o)
            yield l, o
        else: yield l, None
    for rest in others.values():
        for l in rest: yield None, l


java, rust = read(args.java), read(args.rust)
identical = different = 0
game_differs = False
for name, (state, random) in java.items():
    if not re.search(args.s, name) or not (state or random): continue
    if name not in rust:
        print(f"{name}: missing in the port")
        different += 1
        continue
    state2, random2 = rust[name]
    lines = []
    # (the banned blocks and units have no order)
    order = lambda l: [re.sub(r"\{values:\[([^\]]*)\]\}", lambda m: "{" + ",".join(sorted(m[1].split(","))) + "}", x) if x.startswith("rules") else x for x in l]
    state, state2 = order(state), order(state2)
    # (`trace`: only the first instruction that gives another result)
    traces = [[x for x in l if x.startswith("trace ")] for l in (state, state2)]
    state, state2 = [[x for x in l if not x.startswith("trace ")] for l in (state, state2)]
    done = set()
    for a, b in zip(*traces):
        if a != b and a.split(" ")[1] not in done:
            done.add(a.split(" ")[1])
            d = fields(a, b)
            lines.append(f"{' '.join(a.split(' ')[:5])} | " + ", ".join(f"{x} -> {y}" for x, y in d)[:900])
    for a, b in pairs(state, state2):
        if a is None: lines.append(f"only in the port: {b[:200]}")
        elif b is None: lines.append(f"only in the original: {a[:200]}")
        else:
            d = fields(a, b)
            if d: lines.append(f"{key(a)} | " + ", ".join(f"{x} -> {y}" for x, y in d)[:300])
    # (the names of the methods, not the lines: the files differ)
    norm = lambda s: re.sub(r"[^a-z]", "", s.split(" ")[0].lower().replace("lambda", "").replace("closure", ""))
    for i, (a, b) in enumerate(zip(random, random2) if lines or len(random) != len(random2) else ()):
        if norm(a) and norm(b) and norm(a) != norm(b) and "<" not in a.split(" ")[0]:
            lines.append(f"random number {i} of {len(random)} (port: {len(random2)}):\n      java {a}\n      rust {b}")
            break
    if lines: different += 1
    else: identical += 1
    if not name.startswith("+"): game_differs = False
    if args.first and game_differs: continue
    game_differs |= bool(lines)
    if lines or args.a:
        print(f"{name}: " + (f"{len(lines)} of {len(state)} objects differ" if lines else f"identical, {len(state)} objects"))
        for l in lines[:args.n]: print("   " + l)
print(f"{identical} identical states, {different} different")
sys.exit(different > 0)
