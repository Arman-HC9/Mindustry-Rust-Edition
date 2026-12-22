#!/usr/bin/env python3
"""Random scenes to compare the simulation of the port with the original game:

    tools/ui-fuzz.py <Mindustry.jar> <output folder> [-k <kind>...] [-s <first seed>] [-n <scenes of each kind>] [-p <processes>] [-t <ticks>...]

Fills an area with random blocks of a kind (items, ducts, liquids, power, payloads, units, crafting, defense), random rotations and random configurations,
with sources and voids in between, then runs `tools/ui-compare.sh` on the scenes: every unit, building and bullet is compared after each number of ticks.
A scene that differs can be run again with its kind and its seed. `--write-only` only writes the files.
"""
import argparse, pathlib, random, re, subprocess, sys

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


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("jar")
    p.add_argument("out", type=pathlib.Path)
    p.add_argument("-k", nargs="+", default=list(KINDS))
    p.add_argument("-s", type=int, default=1)
    p.add_argument("-n", type=int, default=2)
    p.add_argument("-p", type=int, default=6)
    p.add_argument("-t", type=int, nargs="+", default=[30, 270])
    p.add_argument("--write-only", action="store_true")
    a = p.parse_args()
    steps = a.out / "fuzz"
    (steps / "scenes").mkdir(parents=True, exist_ok=True)
    names = []
    for seed in range(a.s, a.s + a.n):
        for kind in a.k:
            name = f"{kind}-{seed}"
            (steps / "scenes" / f"{name}.txt").write_text(scene(kind, seed))
            names.append(name)
    files = []
    for i in range(min(a.p, len(names))):
        f = steps / f"sim-fuzz{i}.txt"
        f.write_text("".join(f"{n} = slow:40; empty:110,60; scene:{n}; world:5\n" + "".join(f"+{n}.{t} = tick:+{t}; world:5\n" for t in a.t) for n in names[i :: a.p]))
        files.append(str(f))
    if not a.write_only: sys.exit(subprocess.call([str(root / "tools/ui-compare.sh"), a.jar, str(a.out), *files]))
