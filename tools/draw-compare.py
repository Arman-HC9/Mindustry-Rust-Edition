#!/usr/bin/env python3
"""Compares what the port draws with the original game, pixel by pixel:

    tools/draw-compare.py <Mindustry.jar> <output folder> [-k <kind>...] [-p <processes>] [--saves <folder of .msav>] [--write-only]

Kinds: `blocks` (every block with what it needs around it), `turrets` (every turret with every ammo), `units` (every unit against the same one), `floors` (every floor, ore, wall
and decoration, then random mixes), `place` (the preview of every block, valid or not, lines of blocks, demolition, copies), `select` (every block under the mouse, then
clicked), `effects` (every effect, at several ages). `--saves` shows saves around their core. The steps are those of `mindustry/core/src/ui_tour.rs`; they run in both games with
`tools/ui-compare.sh` (SHOTS=1) and `tools/shot-diff.py` compares the pictures; `<output folder>/shots.png` shows the regions that differ. Random scenes: `tools/ui-fuzz.py --shots`.
"""
import argparse, os, pathlib, random, re, shutil, subprocess, sys

root = pathlib.Path(__file__).resolve().parent.parent
blocks_java = (root.parent / "Mindustry-160.8/core/src/mindustry/content/Blocks.java").read_text(encoding="utf-8")
kinds = {}
for kind, name in re.findall(r'\w+ = new (\w+)\("([\w-]+)"', blocks_java): kinds.setdefault(kind, []).append(name)


def blocks():
    for f in range(0, 288, 48): yield f"b{f} = empty:260,70; benches:{f},48; tick:+90; view:73,24,2", f"+b{f}.right = view:185,24,2"


def turrets():
    for f in range(0, 128, 16):
        yield (f"t{f} = slow:20; empty:250,90; turrets:{f},16; tick:+45; view:73,22,2", f"+t{f}.right = view:185,22,2",
               f"+t{f}.later = tick:+60; view:73,22,2", f"+t{f}.later.right = view:185,22,2")


def units():
    for f in range(0, 72, 12):
        yield (f"u{f} = slow:20; empty:230,90; fights:{f},12; tick:+30; view:73,40,2", f"+u{f}.right = view:185,40,2",
               f"+u{f}.later = tick:+60; view:73,40,2", f"+u{f}.later.right = view:185,40,2")


def floors(scenes):
    ground = kinds["Floor"] + kinds["ShallowLiquid"] + kinds["EmptyFloor"] + kinds["ColoredFloor"]
    ores = ["ore-" + x for x in re.findall(r"new OreBlock\(Items\.(\w+)\)", blocks_java)]
    over = kinds["CharacterOverlay"] + kinds["RuneOverlay"] + kinds["OverlayFloor"] + kinds["OreBlock"] + ores + kinds["SpawnBlock"]
    walls = kinds["StaticWall"] + kinds["StaticTree"] + kinds["ColoredWall"]
    props = kinds["TreeBlock"] + kinds["Prop"] + kinds["Seaweed"] + kinds["SeaBush"] + kinds["StaticProp"] + kinds["TallBlock"]

    def patches(cmd, items, size=7, cols=15, before=()):
        out = list(before)
        for i, n in enumerate(items):
            x, y = 20 + i % cols * size, 6 + i // cols * size
            out.append(f"{cmd} {n} {x} {y} {x + size - (3 if cmd == 'fill' else 1)} {y + size - (3 if cmd == 'fill' else 1)}")
        return out

    shuffled = ground[:]
    random.Random(3).shuffle(shuffled)
    all_scenes = {"floors": patches("floor", ground), "floors-mixed": patches("floor", shuffled, 5, 21), "overlays": patches("overlay", over),
                  "overlays-water": patches("overlay", over, before=["floor deep-water 18 2 60 44", "floor grass 61 2 127 44"]), "walls": patches("fill", walls),
                  "props": patches("fill", props, 9, 12, ["floor grass 18 2 127 44"]), "vents": patches("fill", kinds["SteamVent"], 9, 12)}
    for seed in range(4):
        r, out = random.Random(seed), []
        for n, cmd, names, big in (500, "floor", ground, 6), (120, "overlay", over, 5), (120, "fill", walls, 4):
            for _ in range(n):
                x, y = r.randrange(18, 124), r.randrange(2, 44)
                out.append(f"{cmd} {r.choice(names)} {x} {y} {min(x + r.randrange(big), 127)} {min(y + r.randrange(big), 45)}")
        out += [f"{r.choice(props)} {r.randrange(18, 124)} {r.randrange(3, 42)}" for _ in range(80)]
        all_scenes[f"mix{seed}"] = out
    for n, lines in all_scenes.items():
        (scenes / f"{n}.txt").write_text("\n".join(lines) + "\n")
        yield (f"{n} = empty:130,46; scene:{n}; tick:+20; view:73,23,2",)


# a place with ores, water, conveyors, nodes… to put blocks on (the middle of the view is the tile 46,27)
PLACE = """floor deep-water 60 20 66 34
overlay ore-copper 40 20 45 26
overlay ore-titanium 46 20 50 24
fill sand-wall 54 30 57 33
overlay ore-wall-beryllium 54 30 57 33
conveyor 44 27 0
conveyor 45 27 0
conveyor 47 28 1
conduit 44 29 0
duct 48 26 2
bridge-conveyor 43 25
power-node 50 27
battery 52 27
duo 41 29
container 42 31
team crux
duo 62 28
"""


def place(scenes):
    (scenes / "place.txt").write_text(PLACE)
    names = [n for k, v in kinds.items() for n in v if k not in ("AirBlock", "SpawnBlock", "Floor", "ShallowLiquid", "EmptyFloor", "ColoredFloor", "StaticWall", "StaticTree", "ColoredWall", "TreeBlock", "Prop", "Seaweed", "SeaBush", "StaticProp",
                                                                "TallBlock", "SteamVent", "CharacterOverlay", "RuneOverlay", "OverlayFloor", "OreBlock", "RemoveWall", "RemoveOre", "Cliff", "MissileUnitType")]
    center = "input:move,576,408"
    for part in range(0, len(names), 48):
        out = [f"p{part} = empty:110,60; scene:place; tick:+70; view:46,27,3; {center}"]
        for i, n in enumerate(names[part:part + 48]):
            x, y = [(576, 408), (500, 330), (700, 408), (970, 430), (780, 500)][i % 5]
            out.append(f"+p{part}.{n} = select:{n}; input:move,{x},{y}; input:scroll,1; wait:2")
        yield tuple(out)
    out = [f"lines = empty:110,60; scene:place; tick:+70; view:46,27,3; {center}"]
    for n in ("conveyor", "titanium-conveyor", "plastanium-conveyor", "duct", "conduit", "reinforced-conduit", "bridge-conveyor", "duct-bridge", "bridge-conduit", "power-node", "beam-node", "copper-wall", "thorium-wall-large", "mechanical-drill", "junction",
              "sorter", "surge-conveyor", "payload-conveyor", "plated-conduit", "phase-conveyor", "reinforced-bridge-conduit", "unit-cargo-loader", "large-power-node" if False else "power-node-large", "diode"):
        for k, (x, y) in enumerate([(850, 408), (576, 640), (800, 560)]):
            out.append(f"+lines.{n}.{k} = select:{n}; input:move,400,300; wait:1; input:down,left; wait:1; input:move,{x},{y}; wait:3")
            out.append(f"+lines.{n}.{k}.end = input:up,left; wait:2")
        out.append(f"+lines.{n}.clear = select:; input:move,300,200; input:down,right; wait:1; input:move,900,700; wait:3")
        out.append(f"+lines.{n}.cleared = input:up,right; wait:2; key:q")
    yield tuple(out)
    out = [f"copy = empty:110,60; scene:place; tick:+70; view:46,27,3; {center}", "+copy.1 = select:; input:move,430,300; input:keydown,f; wait:2; input:move,760,520; wait:3", "+copy.2 = input:keyup,f; wait:4", "+copy.3 = input:move,600,600; wait:3",
           "+copy.4 = input:keydown,r; wait:1; input:keyup,r; wait:2", "+copy.5 = input:keydown,z; wait:1; input:keyup,z; wait:2", "+copy.6 = input:keydown,x; wait:1; input:keyup,x; wait:2", "+copy.7 = input:scroll,1; wait:2",
           "+copy.8 = input:down,left; wait:1; input:up,left; wait:3", "+copy.9 = tick:+40"]
    yield tuple(out)


def select():
    for f in range(0, 288, 24):
        out = [f"s{f} = empty:260,70; benches:{f},24; tick:+90"]
        for i in range(24):
            x, y = 24 + i % 16 * 14, 10 + i // 16 * 14
            out.append(f"+s{f}.{i} = view:{x},{y},3; input:move,576,408; wait:3")
            out.append(f"+s{f}.{i}.click = input:down,left; wait:1; input:up,left; wait:14")
            out.append(f"+s{f}.{i}.out = input:move,300,700; input:down,left; wait:1; input:up,left; wait:14")
        yield tuple(out)


def effects():
    for f in range(0, 720, 60):
        yield tuple(f"{'+' if t else ''}e{f}.{t} = " + (f"empty:130,46; view:73,23,2; effects:{f},60; " if not t else "") + f"tick:+{5 if not t else 8}; view:73,23,2" for t in range(5))


p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
p.add_argument("jar")
p.add_argument("out", type=pathlib.Path)
p.add_argument("-k", nargs="+", default=["blocks", "turrets", "units", "floors", "place", "select", "effects"])
p.add_argument("-p", type=int, default=5)
p.add_argument("-t", default="12", help="threshold of tools/shot-diff.py")
p.add_argument("--saves", type=pathlib.Path)
p.add_argument("--write-only", action="store_true")
a = p.parse_args()
steps = a.out / "steps"
shutil.rmtree(steps, ignore_errors=True)
(steps / "scenes").mkdir(parents=True)
groups = []  # (name, size of the window, groups of steps that belong together)
if a.saves:
    data = (a.out / "saves").resolve()
    data.mkdir(parents=True, exist_ok=True)
    saves = []
    for f in sorted(a.saves.glob("*.msav")):
        shutil.copy(f, data / f.name)
        n = re.sub(r"\W+", "_", f.stem)
        saves.append((f"{n} = slow:20; save:{data / f.name}; tick:+30", f"+{n}.all = view:core,0,0,0.6", f"+{n}.core = view:core,0,0,2", f"+{n}.right = view:core,40,30,1.5", f"+{n}.left = view:core,-40,-30,1.5"))
    groups.append(("saves", (1280, 720), saves))
else:
    for k in a.k:
        make = {"blocks": blocks, "turrets": turrets, "units": units, "floors": lambda: floors(steps / "scenes"), "place": lambda: place(steps / "scenes"), "select": select, "effects": effects}[k]
        groups.append((k, (1152, 816) if k in ("place", "select") else (1792, 672), list(make())))
if a.write_only: print("\n".join(l for _, _, g in groups for s in g for l in s)); sys.exit()
folders, code = [], 0
for name, (w, h), parts in groups:
    files = []
    for i in range(min(a.p, len(parts))):
        f = steps / f"draw-{name}{i}.txt"
        f.write_text("".join(l + "\n" for s in parts[i::a.p] for l in s))
        files.append(str(f))
        folders.append(str(a.out / f.stem))
    out = subprocess.run([str(root / "tools/ui-compare.sh"), a.jar, str(a.out), *files], env={**os.environ, "SHOTS": "1", "WIDTH": str(w), "HEIGHT": str(h)}, capture_output=True, text=True)
    print("\n".join(l for l in (out.stdout + out.stderr).splitlines() if "stopped with" in l or "rror" in l and "differences" not in l))
sys.exit(subprocess.call([str(root / "tools/shot-diff.py"), *folders, "-t", a.t, "-o", str(a.out / "shots.png")]))
