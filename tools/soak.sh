#!/usr/bin/env bash
# Simulates many games without a window and lists the ones that crash: `tools/soak.sh <ticks> <log dir> <save or map dir>...`
# Every `.msav` of a `maps` folder is started as a new game, every other `.msav` is loaded as a save; all campaign sector presets are
# started too. `WAVE_EVERY` (default 1800) forces waves. `XDG_DATA_HOME` defaults to a folder inside the log dir.
set -uo pipefail
RS="$(cd "$(dirname "$0")/.." && pwd)"
TICKS="$1"; LOGS="$2"; shift 2
mkdir -p "$LOGS"
export XDG_DATA_HOME="${XDG_DATA_HOME:-$LOGS/data}" WAVE_EVERY="${WAVE_EVERY:-1800}" RUST_BACKTRACE=1
cargo build -q --release -p mindustry-tools --manifest-path "$RS/Cargo.toml" || exit 1
BIN="$RS/target/release/mindustry-tools"
{
  for d in "$@"; do
    find "$d" -name '*.msav' ! -name '*backup*' | sort | while read -r f; do
      case "$f" in */maps/*) echo "map:$f" ;; *) echo "$f" ;; esac
    done
  done
  grep -ohE 'new_preset\("[A-Za-z0-9]+"|SectorPreset::new[a-z_]*\("[A-Za-z0-9]+"' "$RS/mindustry/core/src/content/sector_presets.rs" \
    | sed -E 's/.*\("([^"]+)"/sector:\1/' | sort -u
} > "$LOGS/specs.txt"
export BIN LOGS TICKS
xargs -a "$LOGS/specs.txt" -d '\n' -P "${JOBS:-12}" -I{} bash -c '
  n=$(basename "${1#map:}" .msav); n=${n#sector:}; case "$1" in map:*) n="map-$n" ;; sector:*) n="sector-preset-$n" ;; esac
  "$BIN" run-save "$1" "$TICKS" > "$LOGS/$n.log" 2>&1 || echo "$n: $(grep -m1 -A1 -E "panicked at" "$LOGS/$n.log" | sed "s|.*/out/||;s|.*mindustry-rs/||" | tr "\n" " " | cut -c1-200) $(grep -m1 "LOAD FAILED" "$LOGS/$n.log" | cut -c1-200)"
' _ {}
echo "$(wc -l < "$LOGS/specs.txt") games"
