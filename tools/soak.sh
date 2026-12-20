#!/bin/bash
# Soak test of the dedicated server: hosts a map, runs two waves for N seconds and reports panics.
# usage: tools/soak.sh <map name> [seconds]   (build first: cargo build -p mindustry-server)
# all maps: find ../Mindustry-160.8/core/assets/maps -name '*.msav' | sed 's#.*/##; s#\.msav##' | xargs -P 6 -I{} tools/soak.sh {} 25
map="$1"; secs="${2:-25}"
root="$(cd "$(dirname "$0")/.." && pwd)"
dir="${TMPDIR:-/tmp}/mindustry_soak/run_$map"
rm -rf "$dir"; mkdir -p "$dir"; cd "$dir" || exit 1
( printf 'host %s\n' "$map"; sleep 3; printf 'runwave\nrunwave\n'; sleep "$secs"; printf 'status\n'; sleep 1; printf 'exit\n' ) | timeout $((secs+40)) "$root/target/debug/mindustry-server" > out.txt 2>&1
echo "$map exit=$? panics=$(grep -c panicked out.txt)"
grep -A3 panicked out.txt | head -8
