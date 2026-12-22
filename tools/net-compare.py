#!/usr/bin/env python3
"""Plays multiplayer games between the original and the port, and compares what the host and the client see:

    tools/net-compare.py <Mindustry.jar> <output folder> <scenario>... [-g <host>-<client>...] [-p <pairs at once>] [-n <lines>] [-t <tolerance>]

Each scenario is played by java-java, java-rust, rust-java and rust-rust (`<host>-<client>`), each pair in its own isolated network. Its lines:

    start <actions>    what the host does before opening the game (default: `empty:110,60; scene:<name of the scenario>`)
    host <actions>     the host does something (the actions of the tours, see mindustry/core/src/ui_tour.rs), the client waits for it
    client <actions>   the same for the client
    wait <frames>      both let the game run
    check              the game is paused, then the two states are compared
    screen             the screens are compared with those of java-java (tools/ui-diff.py)

The network makes some differences between a host and its client even with the original game (what is not synchronized): the ones that java-java also has
are only counted. Results: `<output folder>/net-<scenario>-<host>-<client>/{host,client}/dump.txt`.
"""
import argparse, importlib.util, pathlib, re, shutil, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
parser.add_argument("jar")
parser.add_argument("out", type=pathlib.Path)
parser.add_argument("scenarios", nargs="+", type=pathlib.Path)
parser.add_argument("-g", nargs="*", default=["java-java", "java-rust", "rust-java", "rust-rust"])
parser.add_argument("-p", type=int, default=3)
parser.add_argument("-n", type=int, default=12)
parser.add_argument("-t", type=float, default=2)
args = parser.parse_args()


def steps(path):
    """the steps of the host and of the client"""
    text = [l.strip() for l in path.read_text().splitlines()]
    text = [l.partition(" ") for l in text if l and not l.startswith("#")]
    start = next((a for k, _, a in text if k == "start"), f"empty:110,60; scene:{path.stem}")
    host = [f"open = slow:12; name:host; {start}; wait:60; host:6567; signal:hosted; await:joined"]
    client = ["open = slow:12; name:guest; await:hosted; join:127.0.0.1:6567; wait:30; signal:joined"]
    for i, (kind, _, a) in enumerate(text):
        if kind == "host":
            host.append(f"+{i}h = {a}; signal:{i}"); client.append(f"+{i}h = await:{i}")
        elif kind == "client":
            client.append(f"+{i}c = {a}; signal:{i}"); host.append(f"+{i}c = await:{i}")
        elif kind == "wait":
            for l in host, client: l.append(f"+{i}w = wait:{a}")
        elif kind in ("check", "screen"):
            show = "world:2" if kind == "check" else "wait:0"
            pause, resume = ("pause; ", "; resume") if kind == "check" else ("", "")
            host.append(f"+{kind}{i} = {pause}wait:60; signal:{i}a; await:{i}b; {show}")
            host.append(f"+{i}r = signal:{i}c; await:{i}d{resume}")
            client.append(f"+{kind}{i} = await:{i}a; wait:10; {show}; signal:{i}b")
            client.append(f"+{i}r = await:{i}c; signal:{i}d")
        elif kind != "start": raise SystemExit(f"{path}: {kind}?")
    for l in host, client: l.append("+end = wait:30")
    return host, client


folders = []
for scenario in args.scenarios:
    host, client = steps(scenario)
    for games in args.g:
        o = args.out.resolve() / f"net-{scenario.stem}-{games}"
        shutil.rmtree(o, ignore_errors=True)
        for side, lines in ("host", host), ("client", client):
            (o / side).mkdir(parents=True)
            (o / side / "steps.txt").write_text("\n".join(lines) + "\n")
            if (scenario.parent / "scenes").exists(): shutil.copytree(scenario.parent / "scenes", o / side / "scenes")
        (o / "games").write_text(games.replace("-", " ") + "\n")
        folders.append((scenario.stem, games, o))
subprocess.run([str(HERE / "ui-compare.sh"), args.jar, str(args.out), "--net", str(args.p), *(str(o) for _, _, o in folders)], check=True)

sys.argv = ["sim-diff.py", "/dev/null", "/dev/null", "-t", str(args.t)]
spec = importlib.util.spec_from_file_location("sim_diff", HERE / "sim-diff.py")
sim = importlib.util.module_from_spec(spec)
try: spec.loader.exec_module(sim)
except SystemExit: pass

IGNORED = {"id", "rand", "tick", "camera"}
bad = 0
known = {}
for name, games, o in folders:
    problems, count = [], 0
    dumps = {}
    for side in "host", "client":
        f = o / side / "dump.txt"
        dumps[side] = sim.read(f) if f.exists() else {}
        text = f.read_text(errors="replace") if f.exists() else ""
        problems += [f"{side}: {l[2:300]}" for l in text.splitlines() if re.match(r"! (exception|join failed|log err)", l) and "community servers" not in l]
        if "=== +end" not in text: problems.append(f"{side}: stopped before the end")
    for step, (state, _) in dumps["host"].items():
        if not step.startswith("+check"): continue
        if step not in dumps["client"]: continue
        for a, b in sim.pairs(state, dumps["client"][step][0]):
            if a is None or b is None: what = [(step, sim.key(a or b), "missing" if b is None else "only on the client")]; text = f"{'missing on the client' if b is None else 'only on the client'}: {(a or b)[:180]}"
            else:
                d = [(x, y) for x, y in sim.fields(a, b) if (x if x != "-" else y).partition("=")[0] not in IGNORED and not (a.startswith("game") and (x + y).partition("=")[0] == "player")]
                what = [(step, sim.key(a), (x if x != "-" else y).partition("=")[0] if "=" in x + y else "position") for x, y in d]
                text = f"{sim.key(a)} | " + ", ".join(f"{x} -> {y}" for x, y in d)[:260]
            if not what: continue
            count += 1
            if games == "java-java": known.setdefault(name, set()).update(what)
            if games == "java-java" or any(w not in known.get(name, ()) for w in what): problems.append(f"{step[1:]}: {text}")
    seen = [p for p in problems if not (games == "java-java" and ": stopped" not in p and "exception" not in p)]
    bad += bool(seen) and games != "java-java"
    print(f"== {name} {games}: {count} differences between the host and the client" + ("" if games == "java-java" else f", {len(problems)} of the port"))
    for p in problems[:args.n]: print("   " + p)
    if len(problems) > args.n: print(f"   … {len(problems) - args.n} more")
    base = args.out.resolve() / f"net-{name}-java-java"
    if games != "java-java" and base.exists():
        for side, game in zip(("host", "client"), games.split("-")):
            if game == "java" or not (o / side / "dump.txt").exists(): continue
            r = subprocess.run([sys.executable, str(HERE / "ui-diff.py"), str(base / side / "dump.txt"), str(o / side / "dump.txt"), "-s", r"^\+screen"], capture_output=True, text=True)
            lines = [l for l in r.stdout.splitlines() if l.strip()]
            if len(lines) > 1: print(f"   screens of the {side}:"); print("\n".join("      " + l[:220] for l in lines[:args.n]))
print(f"{bad} of {len([f for f in folders if f[1] != 'java-java'])} games with differences of the port")
