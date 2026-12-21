#!/usr/bin/env bash
# Compares how the original game and the port build the content: `tools/content-compare.sh [--golden] <Mindustry.jar> [mod.zip | mod folder]...`.
# The jar is a real Mindustry 160.8 build (desktop). Both sides load the same mods from their own empty data folder and write every field of every
# content (oracle/modcheck/ModDump.java by reflection, `mindustry-tools dump-content` with the field tables of tools/gen-fields.py); prints the
# messages of the port, those that differ, then the differences grouped by `Class.field` (tools/content-compare.py).
# Known harmless differences: `blendGroup` (`this` in Java, null in the port) and the name of nested status effects, which Java overwrites with the
# raw name after its registration. With bubblewrap installed, both programs run without network and without access to the user's folders.
set -euo pipefail
RS="$(cd "$(dirname "$0")/.." && pwd)"
# --golden: only the original game runs, with the mod oracle/modcheck/mod, and its content becomes the reference of the test
# mindustry/tools/tests/oracle_mod_content.rs (oracle/golden/ModContent.txt)
GOLDEN=
if [ "$1" = --golden ]; then GOLDEN=1; shift; set -- "$1" "$RS/oracle/modcheck/mod"; fi
JAR="$(realpath "$1")"; shift
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
mkdir -p "$W/hl" "$W/cls" "$W/java/mods" "$W/rust/mods"
for m in "$@"; do cp -r "$m" "$W/java/mods/"; cp -r "$m" "$W/rust/mods/"; done
javac -nowarn -cp "$JAR" -d "$W/hl" "$(dirname "$RS")/Arc-160.8/backends/backend-headless/src/arc/backend/headless/HeadlessApplication.java"
javac -nowarn -cp "$JAR:$W/hl" -d "$W/cls" "$RS/oracle/modcheck/ModDump.java"
if [ -z "$GOLDEN" ]; then
  cargo build -q -p mindustry-tools --manifest-path "$RS/Cargo.toml"
  cp "$RS/target/debug/mindustry-tools" "$W/mindustry-tools"
fi
cp "$JAR" "$W/game.jar"
run=(env HOME="$W" LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8 LANGUAGE=en)
if command -v bwrap >/dev/null; then
  run=(bwrap --ro-bind / / --dev /dev --proc /proc --tmpfs /tmp --tmpfs /home --ro-bind "$RS" "$RS" --bind "$W" "$W" --unshare-net --unshare-pid --die-with-parent "${run[@]}")
fi
"${run[@]}" timeout 300 java -Ddump="$W/java.txt" -cp "$W/game.jar:$W/hl:$W/cls" ModDump "$W/java" > "$W/java.log" 2>&1 & java_pid=$!
[ -n "$GOLDEN" ] || "${run[@]}" timeout 300 "$W/mindustry-tools" dump-content "$W/rust" "$W/rust.txt" > "$W/rust.log" 2>&1 || echo "the port failed (exit $?)"
wait "$java_pid" || echo "the original game failed (exit $?)"
# the messages without the stack frames, the thread interrupted by the exit, the folder of this run and the addresses of `Object.toString()`
messages() { sed -E 's/\x1b\[[0-9;]*m//g; /^\t(at |\.\.\. )/d; /^WARNING/d; /InterruptedException: sleep/d; s#'"$W"'/(java|rust)/##g; s/([A-Za-z])@[0-9a-f]+\b/\1@#/g' "$1"; }
messages "$W/java.log" > "$W/java.msg"
if [ -n "$GOLDEN" ]; then
  python3 "$RS/tools/content-compare.py" --golden "$W/java.txt" "$W/java.msg" "$RS/oracle/golden/ModContent.txt"
  exit
fi
messages "$W/rust.log" > "$W/rust.msg"
echo "== messages of the port"; cat "$W/rust.msg"
echo "== messages: original game (-) and port (+)"; diff -U1 --label original --label port "$W/java.msg" "$W/rust.msg" || true
echo
python3 "$RS/tools/content-compare.py" "$W/java.txt" "$W/rust.txt"
