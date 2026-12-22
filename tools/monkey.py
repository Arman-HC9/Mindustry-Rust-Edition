#!/usr/bin/env python3
"""Random clicks and keys on the screens of the client, to find crashes: `tools/monkey.py <work dir> [seeds] [frames]`.

Every run is sandboxed with `bwrap`: no network, the file system read-only except the work dir, its own HOME and data folder, so
a random click cannot join a server, open a browser or delete anything. `MONKEY_DATA=<folder>` is copied as the game data folder
(to start from real saves and settings). Reports the panics with the screen and the seed that reproduce them.
"""
import concurrent.futures, os, random, shutil, subprocess, sys

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.environ.get("MONKEY_BIN", os.path.join(RS, "target/release/mindustry-desktop"))
WIDTH, HEIGHT = 1600, 900
SCREENS = ["", "play:Fortress", "sector:serpulo-97", "planet", "research", "loaddialog", "custom", "database", "editor", "editormaps",
           "logic", "mods", "modbrowser", "objectives", "assets", "menubuilder", "info:duo",
           "settings", "schematics", "slot:sector-erekir-3", "sector:erekir-10", "groundzero"]
KEYS = list("wasdqefrtbghm123456789") + ["esc", "enter", "space", "shift", "ctrl"]


def script(seed, frames):
    rnd = random.Random(seed)
    lines, f = [], 90
    while f < frames - 40:
        x, y = rnd.randrange(5, WIDTH - 5), rnd.randrange(5, HEIGHT - 5)
        r = rnd.random()
        if r < 0.65:
            button = "left" if rnd.random() < 0.85 else "right"
            lines += [f"{f} move {x} {y}", f"{f + 2} down {button} {x} {y}", f"{f + 5} up {button} {x} {y}"]
        elif r < 0.75:
            lines += [f"{f} move {x} {y}", f"{f + 2} down left {x} {y}", f"{f + 6} move {rnd.randrange(5, WIDTH - 5)} {rnd.randrange(5, HEIGHT - 5)}",
                      f"{f + 9} up left {x} {y}"]
        else:
            key = rnd.choice(KEYS)
            lines += [f"{f} key down {key}", f"{f + 3} key up {key}"]
        f += rnd.randrange(10, 25)
    return "\n".join(lines) + "\n"


def run(work, screen, seed, frames):
    d = os.path.join(work, f"{(screen or 'menu').replace(':', '-')}-{seed}")
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(d)
    if os.environ.get("MONKEY_DATA"):
        shutil.copytree(os.environ["MONKEY_DATA"], os.path.join(d, "data/Mindustry"))
    with open(os.path.join(d, "input.txt"), "w") as f:
        f.write(script(f"{screen}{seed}", frames))
    env = {"HOME": d, "MINDUSTRY_DATA_DIR": os.path.join(d, "data", "Mindustry"), "DBUS_SESSION_BUS_ADDRESS": "/dev/null", "MINDUSTRY_NO_DIALOG": "1",
           "ARC_NO_VSYNC": "1", "ARC_FPS_CAP": "240", "ARC_INPUT_SCRIPT": os.path.join(d, "input.txt"), "MINDUSTRY_SHOT_FRAME": str(frames),
           "MINDUSTRY_SCREENSHOT": os.path.join(d, "end.png"), "MINDUSTRY_TEST_SHOW": screen, "RUST_BACKTRACE": "1", "BROWSER": "true",
           # no window and no sound: the runs do not disturb whoever uses the computer
           "SDL_VIDEODRIVER": "offscreen", "SDL_AUDIODRIVER": "dummy",
           "MINDUSTRY_ASSETS": os.path.join(RS, "assets"), "MINDUSTRY_RESOURCES": os.path.join(RS, "resources")}
    cmd = ["bwrap", "--ro-bind", "/", "/", "--dev-bind", "/dev", "/dev", "--bind", work, work, "--unshare-net", "--unshare-pid", "--proc", "/proc",
           "--die-with-parent"]
    # no native file dialogs: they would open on the screen of whoever runs this (and no display for the Tk fallback of tinyfiledialogs)
    for tool in ("zenity", "kdialog", "yad", "qarma", "matedialog", "Xdialog", "xdg-open"):
        if shutil.which(tool):
            cmd += ["--bind", "/dev/null", os.path.realpath(shutil.which(tool))]
    cmd += ["env", "-u", "DISPLAY", "-u", "WAYLAND_DISPLAY"]
    cmd += [f"{k}={v}" for k, v in env.items()] + ["timeout", "120", BIN, "-width", str(WIDTH), "-height", str(HEIGHT)]
    p = subprocess.run(cmd, cwd=d, stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace")
    out = p.stdout + p.stderr
    open(os.path.join(d, "log.txt"), "w").write(out)
    shutil.rmtree(os.path.join(d, "data"), ignore_errors=True)
    panic = next((i for i, l in enumerate(out.split("\n")) if "panicked at" in l), None)
    if panic is not None:
        ls = out.split("\n")
        return f"PANIC {os.path.basename(d)}: {ls[panic].split('panicked at')[1].strip()} {ls[panic + 1][:120] if panic + 1 < len(ls) else ''}"
    if p.returncode == 124:
        return f"HANG {os.path.basename(d)}"
    return None


def main():
    work = os.path.abspath(sys.argv[1])
    seeds = int(sys.argv[2]) if len(sys.argv) > 2 else 3
    frames = int(sys.argv[3]) if len(sys.argv) > 3 else 1500
    os.makedirs(work, exist_ok=True)
    jobs = [(s, n) for s in SCREENS for n in range(seeds)]
    with concurrent.futures.ThreadPoolExecutor(int(os.environ.get("JOBS", "4"))) as pool:
        for r in pool.map(lambda j: run(work, j[0], j[1], frames), jobs):
            if r:
                print(r, flush=True)
    print(f"{len(jobs)} runs done")


if __name__ == "__main__":
    main()
