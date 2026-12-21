#!/usr/bin/env bash
# Compares how the original game and the port build the content: `tools/content-compare.sh <Mindustry.jar> [mod.zip | mod folder]...`.
# The jar is a real Mindustry 160.8 build (desktop). Both sides load the same mods from their own empty data folder and write every field of every
# content (oracle/modcheck/ModDump.java by reflection, `mindustry-tools dump-content` with the field tables of tools/gen-fields.py); prints the
# messages of the two loads, then the differences grouped by `Class.field` (tools/content-compare.py).
# Known harmless differences: `blendGroup` (`this` in Java, null in the port) and the name of nested status effects, which Java overwrites with the
# raw name after its registration. With bubblewrap installed, both programs run without network and without access to the user's folders.
set -euo pipefail
RS="$(cd "$(dirname "$0")/.." && pwd)"
JAR="$(realpath "$1")"; shift
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
mkdir -p "$W/hl" "$W/cls" "$W/java/mods" "$W/rust/mods"
for m in "$@"; do cp -r "$m" "$W/java/mods/"; cp -r "$m" "$W/rust/mods/"; done
javac -nowarn -cp "$JAR" -d "$W/hl" "$(dirname "$RS")/Arc-160.8/backends/backend-headless/src/arc/backend/headless/HeadlessApplication.java"
javac -nowarn -cp "$JAR:$W/hl" -d "$W/cls" "$RS/oracle/modcheck/ModDump.java"
cargo build -q -p mindustry-tools --manifest-path "$RS/Cargo.toml"
cp "$RS/target/debug/mindustry-tools" "$W/mindustry-tools"
cp "$JAR" "$W/game.jar"
run=(env HOME="$W" LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8 LANGUAGE=en)
if command -v bwrap >/dev/null; then
  run=(bwrap --ro-bind / / --dev /dev --proc /proc --tmpfs /tmp --tmpfs /home --ro-bind "$RS" "$RS" --bind "$W" "$W" --unshare-net --unshare-pid --die-with-parent "${run[@]}")
fi
"${run[@]}" timeout 300 java -Ddump="$W/java.txt" -cp "$W/game.jar:$W/hl:$W/cls" ModDump "$W/java" > "$W/java.log" 2>&1 & java_pid=$!
"${run[@]}" timeout 300 "$W/mindustry-tools" dump-content "$W/rust" "$W/rust.txt" > "$W/rust.log" 2>&1 || echo "the port failed (exit $?)"
wait "$java_pid" || echo "the original game failed (exit $?)"
echo "== messages of the original game"; grep -vE "^(WARNING|java\.lang|Caused by|	)" "$W/java.log" || true
echo "== messages of the port"; sed 's/\x1b\[[0-9;]*m//g' "$W/rust.log"
echo
python3 "$RS/tools/content-compare.py" "$W/java.txt" "$W/rust.txt"
