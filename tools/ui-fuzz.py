#!/usr/bin/env python3
"""Random scenes to compare the simulation of the port with the original game:

    tools/ui-fuzz.py <Mindustry.jar> <output folder> [-k <kind>...] [-s <first seed>] [-n <scenes of each kind>] [-p <processes>] [-t <ticks>...]

Fills an area with random blocks of a kind (items, ducts, liquids, power, payloads, units, crafting, defense), random rotations and random configurations,
with sources and voids in between; the kind `player` plays random actions of the player in a base (builds, mines, carries, commands units…), `mouse` does it with the mouse and the keyboard and `touch` with the fingers (the interface of the phones; alone: `-k touch`), `world` changes the weather, the rules and the status of the units, `logic` runs random programs in processors and `wlogic` in world processors. Then runs `tools/ui-compare.sh` on the scenes: every unit, building and bullet is compared after each number of ticks.
A scene that differs can be run again with its kind and its seed. `--write-only` only writes the files, `--shots` also compares the pictures (`tools/shot-diff.py`).
"""
import argparse, os, pathlib, random, re, subprocess, sys

root = pathlib.Path(__file__).resolve().parent.parent
# the sizes of the blocks, from the sources of the original game (the constructor of the class or the definition of the block)
SIZE, core = {}, root.parent / "Mindustry-160.8/core/src/mindustry"
default = {f.stem: int(m[1]) for f in (core / "world").rglob("*.java") for m in [re.search(r"^        size = (\d+);", f.read_text(encoding="utf-8"), re.M)] if m}
for m in re.finditer(r'new (\w+)\("([a-z0-9-]+)"[^\n]*\)\{\{(.*?)\n        \}\};', (core / "content/Blocks.java").read_text(encoding="utf-8"), re.S):
    size = re.search(r"^            size = (\d+);", m[3], re.M)
    SIZE[m[2]] = int(size[1]) if size else default.get({"PayloadRouter": "PayloadConveyor"}.get(m[1], m[1]), 1)

ITEMS = "copper lead metaglass graphite sand coal titanium thorium scrap silicon plastanium phase-fabric surge-alloy spore-pod blast-compound pyratite".split()
ITEMS2 = "beryllium tungsten oxide carbide sand graphite silicon thorium surge-alloy phase-fabric".split()
LIQUIDS = "water slag oil cryofluid".split()
LIQUIDS2 = "water slag arkycite hydrogen nitrogen ozone cyanogen gallium".split()
KINDS = {
    "items": ("conveyor*8 titanium-conveyor*6 armored-conveyor*3 plastanium-conveyor*3 junction*3 router*3 distributor sorter*3 inverted-sorter*2 overflow-gate*2 underflow-gate*2 bridge-conveyor*4 phase-conveyor*2 unloader*2 container*2 vault "
              "incinerator mass-driver*2 item-source*6 item-void*3 power-source*2 graphite-press silicon-smelter kiln duo", ITEMS, LIQUIDS),
    "ducts": ("duct*9 armored-duct*4 duct-router*4 overflow-duct*2 underflow-duct*2 duct-bridge*4 duct-unloader*2 surge-conveyor*4 surge-router*2 reinforced-container*2 unit-cargo-loader unit-cargo-unload-point*2 item-source*6 item-void*3 "
              "power-source*2 silicon-arc-furnace breach", ITEMS2, LIQUIDS2),
    "liquids": ("conduit*7 pulse-conduit*5 plated-conduit*3 liquid-router*3 liquid-junction*3 bridge-conduit*4 phase-conduit*2 liquid-container liquid-tank liquid-source*6 liquid-void*3 power-source*2 wave cryofluid-mixer melter item-source*2 spore-press", ITEMS, LIQUIDS),
    "liquids2": ("reinforced-conduit*9 reinforced-liquid-junction*3 reinforced-bridge-conduit*4 reinforced-liquid-router*4 reinforced-liquid-container reinforced-liquid-tank liquid-source*6 liquid-void*3 power-source*2 electrolyzer sublimate item-source*2", ITEMS2, LIQUIDS2),
    "power": ("power-node*5 power-node-large*2 surge-tower diode*4 battery*4 battery-large combustion-generator*3 steam-generator*2 differential-generator rtg-generator solar-panel*3 solar-panel-large beam-node*4 beam-tower "
              "chemical-combustion-chamber pyrolysis-generator item-source*7 liquid-source*4 mender*2 lancer arc laser-drill thorium-reactor power-void illuminator overdrive-projector", ITEMS, LIQUIDS),
    "payloads": ("payload-conveyor*8 payload-router*3 reinforced-payload-conveyor*4 reinforced-payload-router*2 payload-mass-driver*2 constructor*2 payload-source*2 payload-void small-deconstructor deconstructor payload-loader*2 payload-unloader*2 "
                 "item-source*8 liquid-source*3 item-void*3 power-source*4", ITEMS, LIQUIDS),
    "units": ("ground-factory*3 air-factory*3 naval-factory additive-reconstructor*3 multiplicative-reconstructor tank-fabricator ship-fabricator mech-fabricator item-source*14 power-source*5 liquid-source*3 payload-conveyor*3 repair-point*2 duo", ITEMS, LIQUIDS),
    "crafting": ("graphite-press multi-press silicon-smelter silicon-crucible kiln plastanium-compressor phase-weaver surge-smelter cryofluid-mixer pyratite-mixer blast-mixer melter separator disassembler spore-press pulverizer*2 cultivator incinerator*2 "
                 "item-source*22 liquid-source*9 power-source*7 item-void*3 liquid-void*2 router*3 unloader", ITEMS, LIQUIDS),
    "crafting2": ("silicon-arc-furnace electrolyzer atmospheric-concentrator oxidation-chamber electric-heater*2 slag-heater phase-heater heat-redirector*2 small-heat-redirector*3 heat-router*2 surge-crucible cyanogen-synthesizer carbide-crucible phase-synthesizer "
                  "heat-source*3 item-source*18 liquid-source*12 power-source*8 item-void*3", ITEMS2, LIQUIDS2),
    "defense": ("duo*3 hail*2 arc*2 scatter lancer wave salvo swarmer segment ripple cyclone fuse mender*3 mend-projector force-projector overdrive-projector shock-mine*3 door*2 copper-wall*3 titanium-wall*3 plastanium-wall*2 phase-wall*2 "
                "surge-wall*2 thorium-wall-large*2 item-source*16 liquid-source*5 power-source*8 battery*2 repair-point", ITEMS, LIQUIDS),
}
UNITS = "dagger mace fortress nova pulsar crawler atrax spiroct flare horizon zenith mono poly mega risso retusa stell merui elude".split()


def offset(size):
    """the first tile of a block, from its place"""
    return (size - 1) // 2


def scene(kind, seed, w=44, h=30):
    rnd = random.Random(f"{kind}-{seed}")
    spec, items, liquids = KINDS[kind]
    pool = [b for part in spec.split() for b in [part.split("*")[0]] * int((part.split("*") + ["1"])[1])]
    used, placed, lines, late = set(), [], [], []
    if kind in ("crafting", "units"): pass
    density = rnd.uniform(0.55, 0.95)
    for _ in range(int(w * h * 1.6)):
        b = rnd.choice(pool)
        s = SIZE[b]
        x, y = rnd.randrange(24, 24 + w), rnd.randrange(12, 12 + h)
        tiles = {(x - offset(s) + i, y - offset(s) + j) for i in range(s) for j in range(s)}
        if tiles & used or rnd.random() > density or any(not (22 <= i < 26 + w and 10 <= j < 14 + h) for i, j in tiles): continue
        used |= tiles
        config = ""
        if b in ("item-source",) or b in ("sorter", "inverted-sorter", "unloader", "duct-router", "duct-unloader", "unit-cargo-unload-point", "surge-router") and rnd.random() < 0.7: config = "item:" + rnd.choice(items)
        elif b == "liquid-source": config = "liquid:" + rnd.choice(liquids)
        elif b == "ground-factory": config = "unit:" + rnd.choice(["dagger", "crawler", "nova"])
        elif b == "air-factory": config = "unit:" + rnd.choice(["flare", "mono"])
        elif b == "naval-factory": config = "unit:" + rnd.choice(["risso", "retusa"])
        elif b == "constructor": config = "block:" + rnd.choice(["router", "duo", "copper-wall-large", "conveyor", "battery"])
        elif b == "payload-source": config = rnd.choice(["block:router", "block:container", "block:battery", "unit:dagger", "unit:mono", "block:thorium-wall-large", "block:combustion-generator"])
        elif b in ("tank-fabricator", "ship-fabricator", "mech-fabricator"): config = "int:0"
        elif b in ("door", "door-large", "switch"): config = "bool:" + rnd.choice(["true", "false"])
        placed.append((b, x, y))
        lines.append(f"{b} {x} {y} {rnd.randrange(4)} {config}".strip())
    # the links of bridges, mass drivers and nodes
    links = {"bridge-conveyor": 3, "phase-conveyor": 11, "bridge-conduit": 3, "phase-conduit": 11}
    for b, x, y in placed:
        if b in links:
            to = [(i, j) for c, i, j in placed if c == b and (i, j) != (x, y) and (i == x and abs(j - y) <= links[b] or j == y and abs(i - x) <= links[b])]
            if to and rnd.random() < 0.9:
                i, j = rnd.choice(to)
                late.append(f"config {x} {y} point:{i - x},{j - y}")
        elif b in ("mass-driver", "payload-mass-driver"):
            to = [(i, j) for c, i, j in placed if c == b and (i, j) != (x, y)]
            if to and rnd.random() < 0.8:
                i, j = rnd.choice(to)
                late.append(f"config {x} {y} point:{i - x},{j - y}")
        elif b in ("power-node", "power-node-large", "surge-tower"):
            near = [(i, j) for c, i, j in placed if (i, j) != (x, y) and abs(i - x) + abs(j - y) <= 6 and c in ("power-node", "power-node-large", "battery", "battery-large", "diode", "combustion-generator", "steam-generator", "solar-panel", "mender", "lancer", "arc", "beam-node")]
            if near: late.append(f"config {x} {y} points:" + ";".join(f"{i - x},{j - y}" for i, j in rnd.sample(near, min(len(near), rnd.randint(1, 4)))))
    # (on different places: units on the same point are pushed in a random direction)
    if kind == "defense":
        late.append("team crux")
        late += [f"unit {rnd.choice(UNITS)} {74 + i % 18} {12 + i // 18}" for i in rnd.sample(range(18 * 30), rnd.randint(6, 14))]
    if kind in ("payloads", "units", "defense"): late += ["team sharded"] + [f"unit {rnd.choice(UNITS)} {24 + i % 42} {12 + i // 42}" for i in rnd.sample(range(42 * 30), rnd.randint(0, 5))]
    return f"# {kind}, seed {seed}\n" + "\n".join(lines + late) + "\n"


BUILD = "conveyor junction router duo copper-wall copper-wall-large mender battery solar-panel power-node combustion-generator graphite-press mechanical-drill container hail scatter bridge-conveyor sorter unloader conduit door".split()
ORDERS = "move repair rebuild assist mine enterPayload loadUnits loadBlocks unloadPayload loopPayload".split()
STANCES = "holdfire pursuetarget patrol ram boost holdposition mineauto".split()


def player(seed):
    """a base with units, and the steps of what the player does: (the scene, the actions of each step)"""
    rnd = random.Random(f"player-{seed}")
    lines = [f"items 8 8 {i} {n}" for i, n in (("copper", 3000), ("lead", 3000), ("graphite", 1500), ("silicon", 1500), ("titanium", 1500), ("metaglass", 500), ("thorium", 800), ("coal", 300))]
    lines += ["overlay ore-copper 18 14 23 18", "overlay ore-lead 26 14 30 18", "overlay ore-titanium 34 14 38 18", "floor shallow-water 42 14 46 18", "container 20 24", "items 20 24 copper 100", "vault 26 25", "duo 30 24", "hail 32 24", "ripple 36 26",
              "items 20 24 graphite 60", "ground-factory 42 26 0 unit:dagger", "power-source 40 26", "item-source 42 24 0 item:silicon", "item-source 43 24 0 item:lead", "fill conveyor 20 30 32 30 0", "item-source 19 30 0 item:copper", "router 33 30",
              "graphite-press 36 32", "fill copper-wall 50 20 50 26", "battery 30 34", "combustion-generator 32 34", "payload-conveyor 24 36 0", "command-center 0 0"][:-1]
    units = [("dagger", 30, 20), ("mace", 33, 20), ("mono", 14, 20), ("poly", 16, 22), ("mega", 18, 26), ("flare", 24, 22), ("horizon", 28, 28), ("nova", 36, 21), ("quad", 40, 32)]
    lines += [f"unit {u} {x} {y}" for u, x, y in rnd.sample(units, rnd.randint(4, 8))]
    lines += ["team crux", "duo 70 24", "copper-wall-large 66 30", "container 74 30", "unit dagger 72 20", "team sharded"]
    places = [(20, 24), (26, 25), (30, 24), (32, 24), (36, 26), (42, 26), (36, 32), (33, 30), (30, 34), (32, 34), (24, 30), (24, 36), (8, 8)]
    steps = []
    for _ in range(9):
        do = []
        for _ in range(rnd.randint(1, 4)):
            k = rnd.choice("plan plan plan plan break break mine mine request request deposit drop move move be pickup pickunit unload tap rotate control leave command command attack order order stance rally aim".split())
            x, y = rnd.choice(places)
            if k == "plan":
                b, x, y = rnd.choice(BUILD), rnd.randint(12, 40), rnd.randint(12, 40)
                c = {"sorter": " item:copper", "unloader": " item:lead", "bridge-conveyor": " point:2,0", "door": " bool:true"}.get(b, "")
                do.append(f"plan {b} {x} {y} {rnd.randrange(4)}{c}")
            elif k == "break": do.append(f"break {x} {y}" if (x, y) != (8, 8) else "break 28 30")
            elif k == "mine": do.append(f"mine {rnd.choice([rnd.randint(18, 23), rnd.randint(26, 30), rnd.randint(34, 38)])} {rnd.randint(14, 18)}")
            elif k == "request": do.append(f"request {x} {y} {rnd.choice(['copper', 'lead', 'graphite', 'silicon'])} {rnd.randint(1, 60)}")
            elif k in ("deposit", "pickup", "tap", "control"): do.append(f"{k} {x} {y}")
            elif k == "drop": do.append(f"drop {rnd.randrange(360)}")
            elif k == "move": do.append(f"move {rnd.randint(12, 46)} {rnd.randint(12, 36)}")
            elif k == "be": do.append(f"be {rnd.choice(['mega', 'quad', 'poly', 'dagger', 'nova', 'horizon', 'gamma', 'mace', 'zenith'])} {rnd.randint(14, 44)} {rnd.randint(14, 34)}")
            elif k == "rotate": do.append(f"rotate {rnd.choice(['24 30', '27 30', '30 30'])} {rnd.choice(['true', 'false'])}")
            elif k == "command": do.append(f"command {rnd.randint(12, 60)} {rnd.randint(12, 40)}{rnd.choice(['', ' queue'])}")
            elif k == "attack": do.append("attack " + rnd.choice(["70 24", "66 30", "74 30"]))
            elif k == "order": do.append("order " + rnd.choice(ORDERS))
            elif k == "stance": do.append(f"stance {rnd.choice(STANCES)} {rnd.choice(['true', 'true', 'false'])}")
            elif k == "rally": do.append(f"rally 42 26 {rnd.randint(12, 50)} {rnd.randint(12, 40)}")
            elif k in ("pickunit", "unload", "leave"): do.append(k)
        steps.append(do)
    return f"# player, seed {seed}\n" + "\n".join(lines) + "\n", steps


# places of the base of `player`: containers, turrets, factories, crafters, power, belts, walls, ore
SPOTS = [(20, 24), (26, 25), (30, 24), (32, 24), (36, 26), (42, 26), (36, 32), (33, 30), (30, 34), (32, 34), (24, 30), (27, 30), (24, 36), (50, 22), (40, 26), (20, 16), (28, 16), (36, 16), (42, 24)]


def controls(seed, touch):
    """the base of `player`, played with the mouse and the keyboard (or with the fingers): (the scene, the actions of each step)"""
    rnd = random.Random(f"{'touch' if touch else 'mouse'}-{seed}")
    text, _ = player(seed)
    r, out = rnd.randint, rnd.choice
    text += "\n".join(["bridge-conveyor 38 20 0 point:3,0", "bridge-conveyor 41 20", "sorter 24 33 0 item:lead", "unloader 22 24 0 item:copper", "door 48 24", "power-node 38 34", "mender 34 34", "conveyor 28 33 1", "conveyor 28 34 1", "conveyor 28 35 0", "message 44 30", "constructor 46 36 0", "logic-processor 18 30 0"]) + "\n"
    last = [28, 24]

    def spot(): return out(SPOTS)
    def free(): return r(12, 44), r(14, 38)
    def at(p, dx=0.0): return f"input:tile,{p[0] + dx},{p[1]}"
    def drag(a, b, n=4): return [at((round(a[0] + (b[0] - a[0]) * i / n, 2), round(a[1] + (b[1] - a[1]) * i / n, 2))) + f"; wait:{r(1, 3)}" for i in range(1, n + 1)]
    def near(p, d=9): return p[0] + r(-d, d), p[1] + r(-d, d)
    def key(k, n=2): return [f"input:keydown,{k}", f"wait:{n}", f"input:keyup,{k}", "wait:2"]
    def click(p, b="left", n=2): return [at(p), "wait:2", f"input:down,{b}", f"wait:{n}", f"input:up,{b}", f"wait:{r(1, 6)}"]
    def tap(p, n=2): return [at(p), f"input:down,left", f"wait:{n}", f"input:up,left", f"wait:{r(1, 5)}"]

    def mouse():
        k = out("place place place place place diagonal erase erase pick click click click ctrl shoot shoot mine schematic schematic rebuild units units units groups respawn pause clear rotate zoom move move move payload keys ui space deselect drop ping plans shift shift be be".split())
        p, q = free(), free()
        if k in ("place", "diagonal"):
            a = [f"select:{out(BUILD)}", "wait:2"] + [f"input:scroll,{out([1, -1])}; wait:1" for _ in range(r(0, 2))]
            if k == "diagonal": a += ["input:keydown,controlLeft"]
            for _ in range(r(1, 2)): a += [at(p), "wait:2", "input:down,left", "wait:2"] + (drag(p, near(p)) if rnd.random() < 0.7 else []) + ["input:up,left", "wait:2"]; p = near(p)
            if k == "diagonal": a += ["input:keyup,controlLeft"]
            return a + (["select:", "wait:2"] if rnd.random() < 0.7 else [])
        if k == "erase": return [at(p), "wait:2", "input:down,right", "wait:3"] + drag(p, near(p)) + ["input:up,right", "wait:2"]
        if k == "pick": return click(spot(), "middle") + click(q) + ["select:"]
        if k == "click": return click(spot(), out(["left", "left", "left", "right"]))
        if k == "ctrl": return ["input:keydown,controlLeft"] + click(spot()) + ["input:keyup,controlLeft"]
        if k == "shoot": return [at(out([(70, 24), (66, 30), p])), "wait:2", "input:down,left", f"wait:{r(5, 50)}"] + drag(p, q) + ["input:up,left", "wait:2"]
        if k == "mine": return click((out([r(18, 23), r(26, 30), r(34, 38)]), r(14, 18)))
        if k == "schematic":
            s = spot()
            a = [at(near(s, 4)), "wait:2", "input:keydown,f", "wait:2"] + drag(s, near(s, 8)) + ["input:keyup,f", "wait:3"]
            a += sum((out([key("z"), key("x"), ["input:scroll,1", "wait:2"], ["input:scroll,-1", "wait:2"]]) for _ in range(r(0, 3))), [])
            return a + [at(q), "wait:2"] + (click(q) if rnd.random() < 0.7 else []) + (click(q, "right") if rnd.random() < 0.6 else [])
        if k == "rebuild": return [at(p), "wait:2", "input:keydown,b", "wait:2"] + drag(p, near(p, 12)) + ["input:keyup,b", "wait:3"]
        if k in ("units", "groups"):
            a = ["input:keydown,shiftLeft", "wait:2"]
            a += key("g") if rnd.random() < 0.3 else key("h") if rnd.random() < 0.1 else [at((12, 18)), "wait:2", "input:down,left", "wait:2"] + drag((12, 18), (r(30, 46), r(24, 36))) + ["input:up,left", "wait:2"]
            if k == "groups": a += ["input:keydown,controlLeft", "wait:1"] + key("num1") + ["input:keyup,controlLeft", "wait:1"] + click(q) + key("num1", 2) + (key("num1", 2) if rnd.random() < 0.5 else [])
            for _ in range(r(1, 3)): a += click(out([spot(), free(), (70, 24)]), out(["right", "right", "middle", "left"]))
            return a + ["input:keyup,shiftLeft", "wait:2"]
        if k == "respawn": return key("v")
        if k == "pause": return key("e")
        if k == "clear": return key("q")
        if k == "rotate": return [at((r(20, 32), 30)), "wait:2", "input:keydown,r", "wait:2", f"input:scroll,{out([1, -1])}", "wait:2", "input:keyup,r", "wait:2"]
        if k == "zoom": return [at(p), "wait:2", f"input:scroll,{out([1, -1])}", "wait:20"]
        if k == "move": keys = rnd.sample("wasd", r(1, 2)); return [f"input:keydown,{c}" for c in keys] + [f"wait:{r(10, 50)}"] + [f"input:keyup,{c}" for c in keys] + ["wait:2"]
        if k == "payload": return ["do:be mega 24 24", "wait:4"] + key("leftBracket", r(2, 60)) + [f"do:move {r(16, 40)} {r(16, 34)}", "wait:4"] + key("rightBracket", r(2, 60))
        if k == "keys": return sum((key(out("num1 num2 num3 num4 left right up down comma period".split())) for _ in range(r(1, 4))), []) + click(p) + ["select:"]
        if k == "ui": return [f"input:move,{r(1010, 1270)},{r(10, 330)}", "wait:3", "input:down,left", "wait:2", "input:up,left", "wait:3"]
        if k == "space": return key("space") + click(p) + key("space")
        if k == "deselect": return click(p, "right")
        if k == "drop": return ["do:request 20 24 copper 20", "wait:30"] + [at((28, 24)), "wait:2", "input:down,left", "wait:4"] + drag((28, 24), spot()) + ["input:up,left", "wait:3"]
        if k == "ping": return [at(p), "wait:2"] + key("p")
        if k == "plans": return [f"do:plan duo {p[0]} {p[1]} 0", at(p), "wait:3", "input:down,left", "wait:3"] + drag(p, near(p)) + ["input:up,left", "wait:2"]
        if k == "be": return [f"do:be {out('dagger nova pulsar mace crawler atrax flare horizon zenith poly mega mono stell elude merui alpha beta evoke'.split())} {r(14, 44)} {r(14, 34)}", "wait:4"]
        return ["input:keydown,shiftLeft", f"wait:{r(3, 30)}", "input:keyup,shiftLeft"]

    def fingers():
        k = out("place place place place line line line erase erase tap tap tap tap twice twice twice mine pan pan pan hold hold command command command schematic schematic rebuild shift cancel pause build payload ui thrice be be".split())
        p, q, s = free(), free(), spot()
        ok = ["click:#confirmplace", "wait:3"]
        if k == "place": return [f"select:{out(BUILD)}", "wait:2"] + sum((tap(near(p, 6)) for _ in range(r(1, 4))), []) + (ok if rnd.random() < 0.8 else []) + (["select:"] if rnd.random() < 0.6 else [])
        if k == "line": return [f"select:{out(BUILD)}", "wait:2", at(p), "input:down,left", f"wait:{r(24, 34)}"] + drag(p, near(p, 11), 5) + ["input:up,left", "wait:2"] + (ok if rnd.random() < 0.8 else []) + (["select:"] if rnd.random() < 0.6 else [])
        if k == "erase": return ["click:#breakmode", "wait:2"] + (tap(s) if rnd.random() < 0.5 else [at(s), "input:down,left", "wait:28"] + drag(s, near(s)) + ["input:up,left", "wait:2"]) + (ok if rnd.random() < 0.8 else []) + ["click:#breakmode", "wait:2"]
        if k == "tap": return tap(s)
        if k in ("twice", "thrice"): t = out([s, p, (out([r(18, 23), r(26, 30)]), r(14, 18))]); return tap(t) + tap(t) + (tap(t) if k == "thrice" else [])
        if k == "mine": return tap((out([r(18, 23), r(26, 30), r(34, 38)]), r(14, 18)))
        if k == "pan": x, y = r(200, 900), r(150, 600); return [f"input:move,{x},{y}", "input:down,left", "wait:1"] + [f"input:move,{x + i * out([-20, 20, 35])},{y + i * out([-15, 15, 25])}; wait:1" for i in range(1, r(3, 8))] + ["input:up,left", f"wait:{r(2, 40)}"]
        if k == "hold": return [at(out([s, (70, 24), p])), "input:down,left", f"wait:{r(24, 60)}"] + drag(p, q) + ["input:up,left", "wait:2"]
        if k == "command":
            a = ["click:@command", "wait:3"] + (["click:@command.queue", "wait:2"] if rnd.random() < 0.3 else [])
            a += [at((12, 18)), "input:down,left", "wait:28"] + drag((12, 18), (r(30, 46), r(24, 36))) + ["input:up,left", "wait:2"] if rnd.random() < 0.7 else tap(s)
            for _ in range(r(1, 3)): a += tap(out([spot(), free(), (70, 24)]))
            return a + (["click:@command", "wait:2"] if rnd.random() < 0.8 else [])
        if k in ("schematic", "rebuild"):
            a = ["select:", "wait:2", "click:~copy", "wait:2"] + (["click:#confirmplace", "wait:2"] if k == "rebuild" else [])
            a += [at(s), "input:down,left", "wait:2"] + drag(s, near(s, 8)) + ["input:up,left", "wait:4"]
            if k == "schematic": a += sum(([f"click:~{out(['flipX', 'flipY', 'rotate'])}", "wait:2"] for _ in range(r(0, 3))), []) + (ok if rnd.random() < 0.7 else ["click:~cancel", "wait:2"])
            return a
        if k == "shift": return [f"select:{out(BUILD)}", "wait:2"] + tap(p) + tap(near(p, 5)) + ["select:", at(p), "input:down,left", "wait:1"] + drag(p, near(p)) + ["input:up,left", "wait:2"] + ok
        if k == "cancel": return ["click:~cancel", "wait:2"]
        if k == "pause": return [out(["click:~pause", "click:~play"]), "wait:2"]
        if k == "build": return [f"do:plan {out(BUILD)} {p[0]} {p[1]} 0", "wait:30"]
        if k == "be": return [f"do:be {out('dagger nova pulsar mace crawler atrax flare horizon zenith poly mega mono stell elude merui alpha beta evoke'.split())} {r(14, 44)} {r(14, 34)}", "wait:4"]
        if k == "payload": return ["do:be mega 24 24", "wait:4", at(out([s, (28, 24)])), "input:down,left", "wait:30", "input:up,left", "wait:40", at(p), "input:down,left", "wait:30", "input:up,left", "wait:40"]
        return [f"input:move,{r(1010, 1270)},{r(10, 330)}", "wait:3", "input:down,left", "wait:2", "input:up,left", "wait:3"]

    # the settings and the rules that change what the mouse does
    options = {"doubletapmine": 0.2, "buildautopause": 0.2, "commandmodehold": 0.8, "detach-camera": 0.15, "autotarget": 0.8, "conveyorpathfinding": 0.8, "blockreplace": 0.8, "swapdiagonal": 0.3, "distinctcontrolgroups": 0.8}
    options = [f"set:{k}={'true' if rnd.random() < p else 'false'}" for k, p in options.items()]
    options += [f"do:rule {k} true" for k, p in {"infiniteResources": 0.2, "instantBuild": 0.1, "ghostBlocks": 0.5, "placeRangeCheck": 0.1, "derelictRepair": 0.5, "coreIncinerates": 0.3, "onlyDepositCore": 0.1, "disableUnitCap": 0.3}.items() if rnd.random() < p]
    if rnd.random() < 0.4: options += [f"do:be {out('dagger nova pulsar quasar mace fortress crawler atrax spiroct flare horizon zenith poly quad mono stell locus elude merui obviate alpha emanate'.split())} 28 24", "wait:4"]
    steps = [["wait:80", "do:move 28 24", *options, "wait:30"]] + [sum(((fingers if touch else mouse)() for _ in range(r(1, 3))), []) for _ in range(10)]
    return text.replace("# player", "# touch" if touch else "# mouse"), steps


STATUS = "burning freezing unmoving slow fast wet muddy melting sapped electrified spore-slowed tarred overdrive overclock shielded boss shocked blasted corroded disarmed invincible".split()
WEATHER = "snowing rain sandstorm sporestorm fog suspend-particles".split()
RULES = {"fog": bool, "staticFog": bool, "lighting": bool, "fire": bool, "reactorExplosions": bool, "damageExplosions": bool, "onlyDepositCore": bool, "disableUnitCap": bool, "placeRangeCheck": bool, "unitCapVariable": bool, "coreIncinerates": bool, "ghostBlocks": bool, "logicUnitControl": bool, "logicUnitBuild": bool,
         "unitPayloadUpdate": bool, "unitPayloadsExplode": bool, "cleanupDeadTeams": bool, "derelictRepair": bool, "hideSpawns": bool, "solarMultiplier": (0, 3), "unitBuildSpeedMultiplier": (0.5, 4), "unitDamageMultiplier": (0.5, 4), "unitHealthMultiplier": (0.5, 3),
         "unitCostMultiplier": (0.5, 2), "unitCrashDamageMultiplier": (0, 3), "unitMineSpeedMultiplier": (0.5, 3), "blockHealthMultiplier": (0.5, 3), "blockDamageMultiplier": (0.5, 3), "buildCostMultiplier": (0.5, 2), "buildSpeedMultiplier": (0.5, 3),
         "deconstructRefundMultiplier": (0, 1), "objectiveTimerMultiplier": (0.5, 2), "dragMultiplier": (0.3, 1.5)}


def world(seed):
    """the base of `player`, where the weather, the rules and the status of the units change"""
    rnd = random.Random(f"world-{seed}")
    text, _ = player(seed)
    more = ["team sharded", "solar-panel 48 30", "solar-panel-large 52 32", "mender 46 24", "illuminator 44 30", "lancer 46 34", "battery 48 34", "cultivator 52 36", "liquid-source 52 38 0 liquid:water", "power-source 50 36"]
    more += [f"unit {rnd.choice(UNITS)} {50 + i % 14} {12 + i // 14 * 2}" for i in rnd.sample(range(14 * 8), 8)] + ["team crux"] + [f"unit {rnd.choice(UNITS)} {74 + i % 14} {12 + i // 14 * 2}" for i in rnd.sample(range(14 * 12), 8)] + ["team sharded"]
    steps = []
    for _ in range(6):
        do = []
        for _ in range(rnd.randint(1, 4)):
            k = rnd.choice(["weather", "status", "status", "rule", "rule", "rule", "command"])
            if k == "weather": do.append(f"weather {rnd.choice(WEATHER)} {rnd.randint(10, 100)} {rnd.randint(30, 300)}")
            elif k == "status": do.append(f"status {rnd.choice(STATUS)} {rnd.randint(10, 300)}")
            elif k == "command": do.append(f"command {rnd.randint(50, 80)} {rnd.randint(12, 40)}")
            else:
                r = rnd.choice(list(RULES))
                do.append(f"rule {r} " + (rnd.choice(["true", "false"]) if RULES[r] is bool else str(round(rnd.uniform(*RULES[r]), 2))))
        steps.append(do)
    return text + "\n".join(more) + "\n", steps


OPS2 = "add sub mul div idiv mod emod pow equal notEqual land lessThan lessThanEq greaterThan greaterThanEq strictEqual shl shr ushr or and xor max min angle angleDiff len noise logn".split()
OPS1 = "not abs sign log log10 floor ceil round sqrt rand sin cos tan asin acos atan".split()
PROPS = ("totalItems firstItem totalLiquids totalPower itemCapacity liquidCapacity powerCapacity powerNetStored powerNetCapacity powerNetIn powerNetOut ammo ammoCapacity currentAmmoType memoryCapacity health maxHealth heat shield armor "
         "efficiency progress timescale rotation x y velocityX velocityY shootX shootY cameraX cameraY cameraWidth cameraHeight displayWidth displayHeight bufferSize operations size solid dead range shooting boosting mineX mineY mining buildX buildY "
         "building breaking speed team type flag controlled controller name payloadCount payloadType totalPayload payloadCapacity maxUnits id enabled config color copper graphite silicon lead titanium water dagger").split()
CONDS = "equal notEqual lessThan lessThanEq greaterThan greaterThanEq strictEqual always".split()


EFFECTS = ("warn cross blockFall placeBlock placeBlockSpark breakBlock spawn trail breakProp smokeCloud vapor hit hitSquare shootSmall shootBig smokeSmall smokeBig smokeColor smokeSquare smokeSquareBig spark sparkBig sparkShoot sparkShootBig drill drillBig "
           "lightBlock explosion smokePuff sparkExplosion crossExplosion wave bubble").split()
MARKERS = "shapeText point shape text line texture quad light minimap".split()
CONTROLS = {"remove": 0, "world": "b", "minimap": "b", "light": "b", "autoscale": "b", "pos": "pp", "endPos": "pp", "drawLayer": "n", "color": "c", "radius": "n", "stroke": "n", "outline": "b", "rotation": "n", "shape": "nbb", "arc": "nn", "flushText": "b", "fontSize": "f", "textHeight": "n",
            "textAlign": "a", "lineAlign": "a", "labelFlags": "bb", "texture": "bt", "textureSize": "nn", "posi": "ipp", "uvi": "iff", "colori": "ic"}
TEAM_RULES = "buildSpeed unitHealth unitBuildSpeed unitMineSpeed unitCost unitDamage blockHealth blockDamage rtsMinWeight rtsMinSquad".split()
WORLD_RULES = {"currentWaveTime": (5, 60), "waveTimer": None, "waves": None, "wave": (1, 20), "waveSpacing": (5, 60), "waveSending": None, "attackMode": None, "enemyCoreBuildRadius": (0, 50), "dropZoneRadius": (0, 50), "unitCap": (0, 20), "lighting": None, "canGameOver": None, "unitLight": None,
               "solarMultiplier": (-1, 5), "dragMultiplier": (-1, 3), "pauseDisabled": None, "musicVolume": (-1, 2)}


def world_instruction(rnd, v, num):
    """an instruction that only world processors have"""
    r, out = rnd.randint, rnd.choice
    x, y, team = r(14, 60), r(10, 40), out(["@sharded", "@crux", "@sharded", "@derelict", "null"])
    k = out("query query readq bullet bullet spawnwave cutscene playsound playmusic makemarker makemarker makemarker setmarker setmarker setmarker setmarker localeprint clientdata message effect effect rule rule rule area ban spawn block status explosion fetch prop".split())
    if k == "query": return f"query {out(['circle', 'rect'])} {out(['unit', 'building', 'bullet'])} {team} {x} {y} {r(1, 20)} {r(1, 20)}"
    if k == "readq": return out([f"read {out(v)} @queries {r(0, 4)}", f"sensor {out(v)} @queries @size"])
    if k == "bullet": return f"bullet {out(v)} {out(['@duo', '@dagger', '@lancer', '@ripple', '@zenith', '@router', '@copper', num()])} {out(['0', '1', '-1', num()])} {x} {y} {r(0, 360)} {out(['@sharded', '@crux'])} {out(['null', 'u', 'duo1'])} {out(['-1', str(r(1, 80))])} {out(['1', '0.5', '2'])} {out(['1', '0.5', '2'])} {r(10, 60)} {r(10, 40)}"
    if k == "spawnwave": return f"spawnwave {r(60, 90)} {r(20, 40)} {out(['true', 'false'])}"
    if k == "cutscene": return "cutscene " + out([f"pan {x} {y} {out(['0.06', '0.5', '1'])} 0", f"zoom {out(['0.2', '0.9', num()])} 0 0 0", "stop 0 0 0 0", "stop 0 0 0 0", f"shake {r(0, 5)} 1 0 0", f"active {out(v)} 0 0 0", f"getHud {out(v)} 0 0 0", f"setHud {out(['true', 'false'])} 0 0 0"])
    if k == "playsound": return f"playsound {out(['true', 'false'])} {out(['@sfx-shoot', '@sfx-explosion', '@sfx-click', num()])} {num()} 1 0 {x} {y} {out(['true', 'false'])}"
    if k == "playmusic": return f"playmusic {out([chr(34) + 'game1' + chr(34), 'null', chr(34) + 'nothing' + chr(34)])} {out(['true', 'false'])}"
    if k == "makemarker": return f"makemarker {out(MARKERS)} {r(0, 5)} {x} {y} {out(['true', 'false'])}"
    if k == "setmarker":
        c = out(list(CONTROLS))
        p = [{"b": out(["true", "false"]), "p": str(r(10, 60)), "n": str(round(rnd.uniform(-2, 40), 2)), "c": out(["%ff0000", "%00ff0080", out(v)]), "f": str(round(rnd.uniform(0, 3), 2)), "a": str(out([1, 2, 4, 8, 16, 10, 20])), "t": out(['"router"', '"block-duo-full"', "@router", '"nope"']), "i": str(r(-1, 5))}[q] for q in CONTROLS[c] or ""]
        return f"setmarker {c} {r(0, 5)} {' '.join((p + ['null', 'null', 'null'])[:3])}"
    if k == "localeprint": return f"localeprint {out([chr(34) + 'name' + chr(34), num()])}"
    if k == "clientdata": return f"clientdata {chr(34)}frog{chr(34)} {num()} {out(['0', '1'])}"
    if k == "message": return f"message {out(['notify', 'announce', 'toast', 'mission'])} {out(['0.1', '1', num()])} {out(['@wait', out(v)])}"
    if k == "effect": return f"effect {out(EFFECTS)} {x} {y} {out(['2', '90', num()])} {out(['%ffaaff', out(v)])} {out(['@duo', '@copper', 'null', num()])}"
    if k == "rule":
        if rnd.random() < 0.5: return f"setrule {out(TEAM_RULES)} {round(rnd.uniform(-1, 4), 2)} {team} 0 0 0"
        name = out(list(WORLD_RULES))
        return f"setrule {name} {out(['true', 'false']) if WORLD_RULES[name] is None else round(rnd.uniform(*WORLD_RULES[name]), 2)} 0 0 0 0"
    if k == "area": return out([f"setrule mapArea 0 {r(0, 5)} {r(0, 5)} {r(95, 110)} {r(50, 60)}", "setrule ambientLight %00000080 0 0 0 0", "setrule mapArea 0 0 0 110 60"])
    if k == "ban": return f"setrule {out(['ban', 'unban'])} {out(['@duo', '@router', '@dagger', '@copper'])} 0 0 0 0"
    if k == "spawn": return f"spawn @{out(['dagger', 'mono', 'risso', 'stell', 'merui', 'elude', 'nova', 'crawler', 'quell'])} {x} {y} {out(['0', num()])} {team} {out(v)} {out(['true', 'false'])}"
    if k == "block": return out([f"setblock block @{out(['router', 'air', 'duo', 'mender', 'stone-wall', 'copper-wall-large', 'conveyor'])} {r(50, 60)} {r(28, 40)} {team} {r(-1, 5)}", f"setblock floor @{out(['deep-water', 'grass', 'air', 'ice', 'router'])} {r(50, 60)} {r(28, 40)} {team} 0", f"setblock ore @{out(['ore-copper', 'air', 'ore-coal', 'router'])} {r(50, 60)} {r(28, 40)} {team} 0"])
    if k == "status": return f"status {out(['false', 'true'])} {out(['wet', 'burning', 'freezing', 'overdrive', 'boss', 'shocked', 'melting', 'tarred', 'fast'])} {out(['u', 'u2'] + v[:2])} {num()}"
    if k == "explosion": return f"explosion {team} {x} {y} {r(0, 8)} {num()} {out(['true', 'false'])} {out(['true', 'false'])} {out(['true', 'false'])} {out(['true', 'false'])}"
    if k == "fetch": return f"fetch {out(['unit', 'unitCount', 'player', 'playerCount', 'core', 'coreCount', 'build', 'buildCount'])} {out(v)} {team} {num()} {out(['@conveyor', '@duo', '@dagger', '@mono', 'null'])}"
    return f"setprop @{out(['health', 'x', 'y', 'rotation', 'team', 'flag', 'velocityX', 'velocityY', 'speed', 'totalPower', 'copper', 'water', 'shield', 'armor', 'payloadType', 'ammo'])} {out(['u', 'u2', 'b', 'duo1', 'container1', 'battery1', 'unloader1'] + v[:2])} {out([num(), '@crux', '@sharded', '@dagger', '@router'])}"


TRACE = 400  # instructions


def program(rnd, world, worlds=0.0):
    """a random processor program; `world`: with the instructions of a world processor"""
    v = [f"v{i}" for i in range(10)]
    links = ["cell1", "cell2", "duo1", "container1", "switch1", "sorter1", "message1", "conveyor1", "unloader1", "battery1", "ripple1", "door1", "display1"]
    objs = links + ["@this", "u", "u2", "b", "core"] + v[:3]
    num = lambda: rnd.choice([rnd.choice(v), rnd.choice(v), str(rnd.randint(-5, 60)), str(round(rnd.uniform(-100, 100), 3)), rnd.choice(["0", "1", "-1", "0.5", "1e6", "1000000", "255", "3.14159", "0xff", "0b101", "@tick", "@links", "@ipt", "@thisx", "@thisy", "@pi", "true", "false", "null", '"text"', "@copper", "@duo", "@dagger"])])
    any_ = lambda: rnd.choice([num, num, lambda: rnd.choice(objs)])()
    out = rnd.choice
    lines = ["set v0 1", "set v1 2.5", "set v2 -7", "getlink b 3", "ulocate building core false @copper v8 v9 v7 core", "ubind @mono", "set u @unit", "ubind @dagger", "set u2 @unit"]
    for _ in range(rnd.randint(25, 60)):
        k = rnd.choice("set op op op op op op op1 op1 sensor sensor sensor sensor read write write control control getlink radar lookup pack unpack select jump jump ubind ucontrol ucontrol ucontrol uradar ulocate print print printflush format draw drawflush printchar wait noop".split()
                       + (["wi"] * int(80 * worlds)) + ("getblock setblock setblock spawn status weathersense weatherset setrule setflag getflag setprop explosion fetch fetch sync effect setrate message bullet".split() if world else []))
        if k == "set": l = f"set {out(v)} {any_()}"
        elif k == "op": l = f"op {rnd.choice(OPS2)} {out(v)} {any_()} {any_()}"
        elif k == "op1": l = f"op {rnd.choice(OPS1)} {out(v)} {any_()} 0"
        elif k == "sensor": l = f"sensor {out(v)} {rnd.choice(objs)} @{rnd.choice(PROPS)}"
        elif k == "read": l = f"read {out(v)} {rnd.choice(['cell1', 'cell2', 'message1', '@this'])} {rnd.choice([num(), str(rnd.randint(0, 63))])}"
        elif k == "write": l = f"write {any_()} {rnd.choice(['cell1', 'cell2'])} {rnd.randint(0, 63)}"
        elif k == "control": l = rnd.choice([f"control enabled {rnd.choice(links)} {num()} 0 0 0", f"control shoot duo1 {num()} {num()} {num()} 0", "control shootp ripple1 u 1 0 0", f"control config sorter1 {rnd.choice(['@copper', '@lead', 'null', num()])} 0 0 0",
                                             f"control config door1 {num()} 0 0 0", f"control color switch1 {num()} 0 0 0"])
        elif k == "getlink": l = f"getlink {rnd.choice(['b', out(v)])} {num()}"
        elif k == "radar": l = f"radar {rnd.choice(['enemy', 'any', 'ally', 'player', 'flying', 'ground', 'boss'])} any {rnd.choice(['any', 'ground', 'flying'])} {rnd.choice(['distance', 'health', 'shield', 'armor', 'maxHealth'])} {rnd.choice(['duo1', 'ripple1'])} {num()} {out(v)}"
        elif k == "lookup": l = f"lookup {rnd.choice(['block', 'unit', 'item', 'liquid', 'team'])} {out(v)} {rnd.choice([num(), str(rnd.randint(0, 20))])}"
        elif k == "pack": l = f"packcolor {out(v)} {num()} {num()} {num()} {num()}"
        elif k == "unpack": l = f"unpackcolor {out(v)} {out(v)} {out(v)} {out(v)} {num()}"
        elif k == "select": l = f"select {out(v)} {rnd.choice(CONDS)} {any_()} {any_()} {any_()} {any_()}"
        elif k == "jump": l = f"jump {rnd.randint(0, 60)} {rnd.choice(CONDS[:-1])} {num()} {num()}"
        elif k == "ubind": l = f"ubind {rnd.choice(['@mono', '@dagger', '@poly', '@flare', '@mega', 'u', 'null'])}"
        elif k == "ucontrol":
            x, y = rnd.randint(14, 50), rnd.randint(14, 36)
            l = "ucontrol " + rnd.choice(["idle 0 0 0 0 0", "stop 0 0 0 0 0", f"move {x} {y} 0 0 0", f"approach {x} {y} 5 0 0", f"pathfind {x} {y} 0 0 0", "autoPathfind 0 0 0 0 0", f"boost {num()} 0 0 0 0", f"target {x} {y} 1 0 0", "targetp u2 1 0 0 0", "itemDrop core 5 0 0 0",
                                          "itemTake container1 @copper 8 0 0", "payDrop 0 0 0 0 0", "payTake 1 0 0 0 0", "payEnter 0 0 0 0 0", f"mine {rnd.randint(18, 23)} {rnd.randint(14, 18)} 0 0 0", f"flag {num()} 0 0 0 0", f"build {x} {y} @router 0 0", f"getBlock {x} {y} {out(v)} {out(v)} {out(v)}",
                                          f"within {x} {y} 8 {out(v)} 0", "unbind 0 0 0 0 0"])
        elif k == "uradar": l = f"uradar {rnd.choice(['enemy', 'ally', 'any'])} any any distance 0 {num()} {out(v)}"
        elif k == "ulocate": l = f"ulocate {rnd.choice(['ore', 'building', 'spawn', 'damaged'])} {rnd.choice(['core', 'storage', 'turret', 'generator', 'factory', 'repair', 'battery'])} {rnd.choice(['true', 'false'])} {rnd.choice(['@copper', '@lead', '@titanium'])} {out(v)} {out(v)} {out(v)} b"
        elif k == "print": l = f"print {rnd.choice([any_(), chr(34) + rnd.choice(['frog', 'a{0}b', '{1} x', 'line']) + chr(34)])}"
        elif k == "printflush": l = "printflush message1"
        elif k == "format": l = f"format {any_()}"
        elif k == "draw": l = rnd.choice([f"draw clear {num()} {num()} {num()} 0 0 0", f"draw color {num()} {num()} {num()} 255 0 0", f"draw line {num()} {num()} {num()} {num()} 0 0", f"draw rect {num()} {num()} {num()} {num()} 0 0", f"draw poly {num()} {num()} 5 {num()} 0 0", f"draw stroke {num()} 0 0 0 0 0"])
        elif k == "drawflush": l = "drawflush display1"
        elif k == "printchar": l = f"printchar {rnd.randint(33, 120)}"
        elif k == "wait": l = f"wait {rnd.choice(['0.05', '0.2', num()])}"
        elif k == "wi": l = world_instruction(rnd, v, num)
        elif k == "getblock": l = f"getblock {rnd.choice(['floor', 'ore', 'block', 'building'])} {out(v)} {rnd.randint(14, 60)} {rnd.randint(10, 40)}"
        elif k == "setblock": l = rnd.choice([f"setblock block {rnd.choice(['@router', '@copper-wall', '@air', '@conveyor'])} {rnd.randint(50, 60)} {rnd.randint(30, 40)} @sharded {rnd.randint(0, 3)}", f"setblock floor @stone {rnd.randint(50, 60)} {rnd.randint(30, 40)} @derelict 0", f"setblock ore @ore-lead {rnd.randint(50, 60)} {rnd.randint(30, 40)} @derelict 0"])
        elif k == "spawn": l = f"spawn {rnd.choice(['@dagger', '@flare', '@mono'])} {rnd.randint(20, 60)} {rnd.randint(14, 40)} {rnd.choice(['0', '90', num()])} {rnd.choice(['@sharded', '@crux'])} {out(v)}"
        elif k == "status": l = f"status {rnd.choice(['false', 'true'])} {rnd.choice(['wet', 'burning', 'freezing', 'overdrive', 'boss', 'shocked'])} {rnd.choice(['u', 'u2'])} {rnd.randint(1, 10)}"
        elif k == "weathersense": l = f"weathersense {out(v)} @{rnd.choice(['rain', 'snowing', 'sandstorm'])}"
        elif k == "weatherset": l = f"weatherset @{rnd.choice(['rain', 'snowing', 'sandstorm', 'sporestorm', 'fog'])} {num()}"
        elif k == "setrule": l = rnd.choice(["setrule waveSpacing 30 0 0 0 0", "setrule unitDamage 2 @sharded 0 0 0", f"setrule buildSpeed {rnd.randint(1, 4)} @sharded 0 0 0", f"setrule blockHealth {rnd.randint(1, 3)} @crux 0 0 0", "setrule unitCap 5 0 0 0 0", f"setrule lighting {num()} 0 0 0 0", "setrule currentWaveTime 20 0 0 0 0"])
        elif k == "setflag": l = f"setflag {chr(34)}flag{rnd.randint(0, 2)}{chr(34)} {num()}"
        elif k == "getflag": l = f"getflag {out(v)} {chr(34)}flag{rnd.randint(0, 2)}{chr(34)}"
        elif k == "setprop": l = rnd.choice([f"setprop @copper container1 {rnd.randint(0, 200)}", f"setprop @health u {rnd.randint(1, 300)}", f"setprop @x u2 {rnd.randint(20, 40)}", "setprop @team duo1 @crux", f"setprop @rotation u2 {num()}", f"setprop @flag u {num()}"])
        elif k == "explosion": l = f"explosion @crux {rnd.randint(50, 60)} {rnd.randint(30, 40)} 3 {rnd.randint(1, 60)} true true false true"
        elif k == "fetch": l = f"fetch {rnd.choice(['unit', 'unitCount', 'player', 'playerCount', 'core', 'coreCount', 'build', 'buildCount'])} {out(v)} @sharded {rnd.randint(0, 3)} {rnd.choice(['@conveyor', '@duo', '@dagger'])}"
        elif k == "sync": l = f"sync {out(v)}"
        elif k == "effect": l = f"effect {rnd.choice(['warn', 'cross', 'blockFall', 'placeBlock', 'explosion'])} {rnd.randint(20, 60)} {rnd.randint(14, 40)} 2 %ffaaff @copper"
        elif k == "setrate": l = f"setrate {rnd.choice(['5', '50', num()])}"
        elif k == "message": l = "message announce 1 @wait"
        elif k == "bullet": l = "noop"
        else: l = "noop"
        lines.append(l)
    return "\n".join(lines) + "\n"


def logic(seed, folder, name, worlds=False):
    """`worlds`: mostly the instructions of the world processors"""
    rnd = random.Random(f"{'wlogic' if worlds else 'logic'}-{seed}")
    # (without this rule, the world processors do not take their program)
    lines = ["rule allowEditWorldProcessors true"] + [f"items 8 8 {i} 900" for i in ("copper", "lead", "graphite", "silicon")]
    lines += ["overlay ore-copper 18 14 23 18", "memory-cell 26 20", "memory-bank 28 20", "duo 31 20", "items 31 20 graphite 5"][:4] + ["container 34 20", "items 34 20 copper 120", "items 34 20 lead 30", "switch 37 20 0 bool:true", "sorter 39 20 0 item:lead", "message 41 20",
              "fill conveyor 26 24 34 24 0", "item-source 25 24 0 item:copper", "unloader 36 24 0 item:copper", "battery 38 24", "ripple 41 26", "item-source 43 26 0 item:graphite", "door 45 20 0 bool:false", "logic-display 48 22"]
    lines += [f"unit {u} {x} {y}" for u, x, y in (("mono", 20, 24), ("dagger", 30, 28), ("poly", 24, 28), ("flare", 36, 30), ("mega", 42, 32), ("dagger", 33, 31))]
    lines += ["team crux", "unit dagger 70 30", "unit flare 74 34", "duo 66 30", "team sharded"]
    links = ";".join(f"{n},{x},{y}" for n, x, y in (("cell1", 26, 20), ("cell2", 28, 20), ("duo1", 31, 20), ("container1", 34, 20), ("switch1", 37, 20), ("sorter1", 39, 20), ("message1", 41, 20), ("conveyor1", 28, 24), ("unloader1", 36, 24), ("battery1", 38, 24), ("ripple1", 41, 26), ("door1", 45, 20), ("display1", 48, 22)))
    for i in range(3):
        world = i == 2 or worlds
        (folder / f"{name}-{i}.mlog").write_text(program(rnd, world, float(worlds)))
        x, y = 30 + i * 4, 16
        rel = ";".join(f"{n},{int(a) - x},{int(b) - y}" for n, a, b in (l.split(",") for l in links.split(";")))
        lines.append(f"{'world-processor' if world else 'logic-processor'} {x} {y} 0")
        lines.append(f"config {x} {y} code:{name}-{i}.mlog;{rel}")
    if worlds: lines += ["team crux", "rule waves true", "overlay spawn 80 30 80 30"]
    return f"# logic, seed {seed}\n" + "\n".join(lines) + "\n"


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("jar")
    p.add_argument("out", type=pathlib.Path)
    p.add_argument("-k", nargs="+", default=[*KINDS, "player", "mouse", "world", "logic", "wlogic"])
    p.add_argument("-s", type=int, default=1)
    p.add_argument("-n", type=int, default=2)
    p.add_argument("-p", type=int, default=6)
    p.add_argument("-t", type=int, nargs="+", default=[30, 270])
    p.add_argument("--write-only", action="store_true")
    p.add_argument("--bytes", action="store_true", help="also compare every building and unit as written in a save")
    p.add_argument("--frames", action="store_true", help="`mouse` and `touch`: also compare what the player does at each frame")
    p.add_argument("--shots", action="store_true", help="also compare the pictures of the scenes")
    a = p.parse_args()
    steps = a.out / "fuzz"
    (steps / "scenes").mkdir(parents=True, exist_ok=True)
    names, actions = [], {}
    for seed in range(a.s, a.s + a.n):
        for kind in a.k:
            name = f"{kind}-{seed}"
            if kind in ("player", "world"):
                text, actions[name] = (player if kind == "player" else world)(seed)
            elif kind in ("mouse", "touch"): text, actions[name] = controls(seed, kind == "touch")
            elif kind in ("logic", "wlogic"): text = logic(seed, steps / "scenes", name, kind == "wlogic")
            else: text = scene(kind, seed)
            (steps / "scenes" / f"{name}.txt").write_text(text)
            names.append(name)
    files = []
    bytes_ = "bytes:true; " if a.bytes else ""
    frames = "frames:controls; " if a.frames else ""
    for i in range(min(a.p, len(names))):
        f = steps / f"sim-fuzz{i}.txt"
        mine = names[i :: a.p]
        # the programs alone, an instruction at a time
        text = "".join(f"{n}-trace = slow:40; empty:110,60; scene:{n}" + "".join(f"; do:trace {30 + k * 4} 16 {TRACE}" for k in range(3)) + "\n" for n in mine if n.startswith(("logic", "wlogic")))
        for n in mine:
            text += f"{n} = slow:40; {bytes_}empty:110,60; scene:{n}; world:5\n"
            view = "view:46,27,3; " if a.shots else ""
            if n.startswith(("mouse", "touch")): text += "".join(f"+{n}.{k} = {frames}" + "; ".join(do) + f"; wait:12; controls; {view}world:5; rules\n" for k, do in enumerate(actions[n]))
            elif n in actions: text += "".join(f"+{n}.{k} = " + "".join(f"do:{x}; " for x in do) + f"tick:+45; {view}world:5; rules\n" for k, do in enumerate(actions[n]))
            else: text += "".join(f"+{n}.{t} = tick:+{t}; {view}world:5; rules\n" for t in a.t)
        f.write_text(text)
        files.append(str(f))
    if not a.write_only:
        env = {"LIMIT": "560", **os.environ, **({"SHOTS": "1", "WIDTH": "1152", "HEIGHT": "816"} if a.shots else {}), **({"MOBILE": "1"} if "touch" in a.k else {})}
        code = subprocess.call([str(root / "tools/ui-compare.sh"), a.jar, str(a.out), *files], env=env)
        if a.shots: code |= subprocess.call([str(root / "tools/shot-diff.py"), *(str(a.out / pathlib.Path(f).stem) for f in files), "-t", "12", "-o", str(a.out / "shots.png")])
        sys.exit(code)
