#!/usr/bin/env python3
"""`cargo test --workspace` with the test binaries run in parallel (cargo runs them one after the other): tools/test-par.py [jobs]

Every binary runs in the directory of its package, like cargo does. Doc tests are not run (the workspace has none that execute).
"""
import concurrent.futures, json, os, subprocess, sys, time

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
jobs = int(sys.argv[1]) if len(sys.argv) > 1 else max(2, (os.cpu_count() or 4) // 2)
build = subprocess.run(["cargo", "test", "--workspace", "--no-run", "--message-format=json"], cwd=RS, capture_output=True, text=True)
if build.returncode:
    for line in build.stdout.splitlines():
        m = json.loads(line)
        if m.get("reason") == "compiler-message" and m["message"]["level"] == "error":
            print(m["message"]["rendered"])
    sys.exit("build failed")
# (proc-macro crates link the shared standard library of the toolchain)
libdir = subprocess.run(["rustc", "--print", "target-libdir"], capture_output=True, text=True).stdout.strip()
tests = []
for line in build.stdout.splitlines():
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]:
        tests.append((m["target"]["name"], m["executable"], os.path.dirname(m["manifest_path"])))


def run(t):
    start = time.time()
    env = dict(os.environ, CARGO_MANIFEST_DIR=t[2], LD_LIBRARY_PATH=libdir + ":" + os.environ.get("LD_LIBRARY_PATH", ""))
    p = subprocess.run([t[1]], cwd=t[2], env=env, capture_output=True, text=True, errors="replace")
    return t[0], p.returncode, time.time() - start, p.stdout + p.stderr


failed = 0
slow = []
with concurrent.futures.ThreadPoolExecutor(jobs) as pool:
    for name, code, secs, out in pool.map(run, tests):
        slow.append((secs, name))
        if code:
            failed += 1
            print(f"FAILED {name} (exit {code})\n{out[-3000:]}")
print(f"{len(tests)} test binaries, {failed} failed; slowest: " + ", ".join(f"{n} {s:.0f}s" for s, n in sorted(slow, reverse=True)[:4]))
sys.exit(1 if failed else 0)
