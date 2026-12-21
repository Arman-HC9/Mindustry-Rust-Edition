#!/usr/bin/env bash
# Compares how the original game and the port load the same save files: `tools/save-compare.sh <Mindustry.jar> <save.msav>...`.
# The jar is a real Mindustry 160.8 build (desktop). Prints the lines that differ between the Java summary (oracle/savecheck/SaveDump.java:
# tiles, buildings, units, rules, the hash of every region of the save as it is written back) and the one of `mindustry-tools dump-save`.
# Known harmless differences: the `units` line when the team is over its unit cap (the Java dump runs before the posted kills), and the `map`
# region when a world processor is present (zlib output differs from Java's).
set -euo pipefail
RS="$(cd "$(dirname "$0")/.." && pwd)"
JAR="$1"; shift
W="$(mktemp -d)"
HL="$W/hl"; mkdir -p "$HL"
javac -nowarn -cp "$JAR" -d "$HL" "$(dirname "$RS")/Arc-160.8/backends/backend-headless/src/arc/backend/headless/HeadlessApplication.java"
javac -nowarn -cp "$JAR:$HL" -d "$W" "$RS/oracle/savecheck/SaveDump.java"
cargo build -q -p mindustry-tools --manifest-path "$RS/Cargo.toml"
for f in "$@"; do
  java -cp "$JAR:$HL:$W" SaveDump "$f" 2>/dev/null | grep -E "^(file|size|wave |sector |tiles|blocks|units|groups|region|.*LOAD FAILED)" > "$W/java.txt" || true
  "$RS/target/debug/mindustry-tools" dump-save "$f" 2>/dev/null | grep -E "^(file|size|wave |sector |tiles|blocks|units|groups|region|.*LOAD FAILED)" > "$W/rust.txt" || true
  echo "== $(basename "$f")"
  diff <(sed 's/^wave.*//' "$W/java.txt") <(sed 's/^wave.*//' "$W/rust.txt") || true
done
rm -rf "$W"
