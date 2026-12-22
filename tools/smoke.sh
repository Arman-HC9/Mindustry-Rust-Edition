#!/usr/bin/env bash
# Starts the game offscreen on several screens and fails if one of them crashes or logs an error (run it before each commit):
#   tools/smoke.sh <outdir> [name=screen[@frame] …]
# `screen` is a value of MINDUSTRY_TEST_SHOW, `frame` the frame of the screenshot (200 by default); each start has its own empty data folder in <outdir>
# (or a copy of $SEED_DATA), so the real game data are never touched. Variables: BIN, W, H, JOBS (4), LIMIT (seconds, 60).
root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:?usage: tools/smoke.sh <outdir> [name=screen[@frame] …]}; shift
mkdir -p "$out"; out=$(cd "$out" && pwd); cd "$root" || exit 1
[ $# -eq 0 ] && set -- menu= play=groundzero@1500 editor=editor schematics=schematics planet=planet settings=settings mods=mods load=loaddialog
export ROOT=$root OUT=$out
one() {
  spec=$1; name=${spec%%=*}; rest=${spec#*=}; frames=${rest##*@}; show=${rest%@*}
  [ "$frames" = "$rest" ] && frames=200
  data=$OUT/data-$name; mkdir -p "$data"; [ -n "$SEED_DATA" ] && cp -r "$SEED_DATA"/. "$data"/
  rm -f "$OUT/$name.png"
  MINDUSTRY_DATA_DIR=$data/Mindustry RUST_BACKTRACE=1 SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy MINDUSTRY_NO_DIALOG=1 ARC_NO_VSYNC=1 \
    MINDUSTRY_ASSETS=$ROOT/assets MINDUSTRY_RESOURCES=$ROOT/resources MINDUSTRY_TEST_SHOW="$show" MINDUSTRY_SCREENSHOT=$OUT/$name.png \
    MINDUSTRY_SHOT_FRAME=$frames timeout "${LIMIT:-60}" "${BIN:-target/debug/mindustry-desktop}" -width "${W:-1280}" -height "${H:-720}" > "$OUT/$name.log" 2>&1
  code=$?; panics=$(grep -ac panicked "$OUT/$name.log"); errors=$(grep -ac '\[E\]' "$OUT/$name.log"); shot=no; [ -s "$OUT/$name.png" ] && shot=yes
  echo "$name: exit $code, screenshot $shot, $panics panics, $errors errors"
  [ "$code" = 0 ] && [ "$shot" = yes ] && [ "$panics" = 0 ] && [ "$errors" = 0 ]
}
export -f one
printf '%s\0' "$@" | xargs -0 -n1 -P"${JOBS:-4}" bash -c 'one "$0"' && echo "smoke test passed" || { echo "smoke test FAILED (logs in $out)"; exit 1; }
