#!/usr/bin/env bash
# Runs the same steps in the original game and in the port, offscreen, and compares their screens and their simulation:
#
#   tools/ui-compare.sh <Mindustry.jar> <output folder> <steps file>...
#   tools/ui-compare.sh <Mindustry.jar> <output folder> --saves <folder of .msav> [<processes> [<ticks>...]]
#
# (`Math.sin`, `pow`… of HotSpot can differ from `StrictMath`, that the port follows, by the last bit: `-XX:-UseLibmIntrinsic` gives the same numbers in both.)
# The jar is a real Mindustry 160.8 build (desktop). The steps are described in mindustry/core/src/ui_tour.rs, examples in oracle/uicheck/*.txt;
# `--saves` loads every save of the folder and compares each unit, building and bullet after each number of ticks. Everything runs at the same time.
# The results stay in the output folder: `<name>/{java,rust}/dump.txt`, and screenshots with SHOTS=1 (compare them with tools/shot-diff.py). Other settings: WIDTH, HEIGHT, LIMIT (seconds),
# SIMDIFF (the options of tools/sim-diff.py), SPLIT (processes for each file), DATA (a data folder of the game, copied for each process: settings, saves, campaign),
# LOCALE (`fr_FR`), MOBILE=1 (the interface of the phones, `-testMobile`).
#
# Both games get the same clock and the same random numbers, no network, no sound, and an empty data folder. Three classes of the original are patched for
# that (the reference sources stay untouched). `slow:40` in the steps lets the pathfinding thread of the original keep up.
set -euo pipefail
RS="$(cd "$(dirname "$0")/.." && pwd)"
ARC="$(dirname "$RS")/Arc-160.8"
JAR="$(realpath "$1")"; mkdir -p "$2"; OUT="$(realpath "$2")"; shift 2
WIDTH="${WIDTH:-1280}" HEIGHT="${HEIGHT:-720}" LIMIT="${LIMIT:-280}" LOCALE="${LOCALE:-en_US}" MOBILE="${MOBILE:-}"
SAVES=""

mkdir -p "$OUT/cls" "$OUT/src"
# GLEW reports an unknown error without an X display, although OpenGL works
sed 's/if(errorMessage != null)/if(errorMessage != null \&\& !errorMessage.equals("Unknown error"))/' \
  "$ARC/backends/backend-sdl/src/arc/backend/sdl/SdlGraphics.java" > "$OUT/src/SdlGraphics.java"
# `Time.millis()` and `Time.nanos()` follow the frames instead of the real time
sed -e 's/return System.currentTimeMillis();/return fixedMillis > 0 ? fixedMillis : System.currentTimeMillis();/' \
  -e 's/return System.nanoTime();/return fixedMillis > 0 ? fixedMillis * 1000000L : System.nanoTime();/' \
  -e 's/^    public static float time, globalTime;/&\n    public static volatile long fixedMillis;/' "$ARC/arc-core/src/arc/util/Time.java" > "$OUT/src/Time.java"
# the timers too: their tasks are due at a frame, not at a moment of the computer
sed -e 's/System.nanoTime() \/ 1000000/now()/' -e 's/if(pauseMillis == 0){/if(pauseMillis == 0 \&\& Time.fixedMillis == 0){/' \
  -e 's/^    static TimerThread thread;/&\n    static long now(){ return Time.fixedMillis > 0 ? Time.fixedMillis : System.nanoTime() \/ 1000000; }\n    public static void step(){ synchronized(threadLock){ if(thread != null) for(int i = 0; i < thread.instances.size; i++) thread.instances.get(i).update(now(), 5000); } }/' \
  "$ARC/arc-core/src/arc/util/Timer.java" > "$OUT/src/Timer.java"
javac -nowarn -XDignore.symbol.file -cp "$JAR" -d "$OUT/cls" "$OUT"/src/*.java "$RS"/oracle/uicheck/*.java > "$OUT/javac.txt" 2>&1 || { grep -A3 "error:" "$OUT/javac.txt"; exit 1; }
cargo build -q -p mindustry-desktop --manifest-path "$RS/Cargo.toml"
# for the pictures the port uses the atlas of the jar: the scorch marks are drawn at random each time an atlas is made
RES="$RS/resources"
if [ -n "${SHOTS:-}" ]; then
  RES="$OUT/resources"
  [ -d "$RES" ] || { cp -r "$RS/resources" "$RES"; unzip -qo "$JAR" 'sprites/sprites*.png' sprites/sprites.aatls sprites/block_colors.png -d "$RES"; }
fi

sandbox(){
  local box=()
  if command -v bwrap > /dev/null; then
    box=(bwrap --ro-bind / / --dev-bind /dev /dev --tmpfs /dev/snd --proc /proc --tmpfs /tmp --tmpfs /run --tmpfs "$HOME" --ro-bind "$RS" "$RS" --ro-bind "$JAR" "$JAR")
    [ -n "$SAVES" ] && box+=(--ro-bind "$SAVES" "$SAVES")
    box+=(--bind "$OUT" "$OUT" --unshare-net --unshare-pid --die-with-parent)
  fi
  "${box[@]}" env -u XDG_RUNTIME_DIR -u WAYLAND_DISPLAY -u DISPLAY -u PULSE_SERVER HOME="$OUT" LANG="$LOCALE.UTF-8" LC_ALL="$LOCALE.UTF-8" LANGUAGE="${LOCALE%_*}" \
    SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=none timeout "$LIMIT" "$@"
}

# game <java|rust> <folder>: runs <folder>/steps.txt in that game, with its own data folder
game(){
  mkdir -p "$2/data"
  [ -n "${SHOTS:-}" ] && mkdir -p "$2/shots"
  if [ "$1" = java ]; then
    env XDG_DATA_HOME="$2/data" java -Xmx1500m -XX:+UnlockDiagnosticVMOptions -XX:-UseLibmIntrinsic -Duser.language="${LOCALE%_*}" -Duser.country="${LOCALE#*_}" -DSDL2_STATIC=1 -Dnodiscord=true -cp "$OUT/cls:$JAR" UiTour "$2/steps.txt" "$2" "$WIDTH" "$HEIGHT" > "$2/log.txt" 2>&1
  else
    env MINDUSTRY_DATA_DIR="$2/data/Mindustry" RUST_BACKTRACE=1 MINDUSTRY_NO_DIALOG=1 ARC_NO_VSYNC=1 ARC_FIXED_DELTA=0.016666668 \
      MINDUSTRY_ASSETS="$RS/assets" MINDUSTRY_RESOURCES="$RES" MINDUSTRY_UI_TOUR="$2/steps.txt" MINDUSTRY_UI_TOUR_OUT="$2" \
      "$RS/target/debug/mindustry-desktop" -width "$WIDTH" -height "$HEIGHT" ${MOBILE:+-testMobile} > "$2/log.txt" 2>&1
  fi
  local code=$?
  # (the music that the game copied there)
  rm -rf "$2/data/Mindustry/cache"
  [ $code = 0 ] || echo "$(basename "$(dirname "$2")")/$(basename "$2") ($1) stopped with code $code"
}
export OUT JAR RS RES WIDTH HEIGHT LOCALE MOBILE
export SHOTS="${SHOTS:-}"
export -f game

# compare <name>: runs <output folder>/<name>/steps.txt in both games
compare(){
  local g
  for g in java rust; do
    rm -rf "${OUT:?}/$1/$g"; mkdir -p "$OUT/$1/$g/data"
    [ -n "${DATA:-}" ] && cp -r "$DATA" "$OUT/$1/$g/data/Mindustry"
    ln -s ../steps.txt "$OUT/$1/$g/steps.txt"
    [ -d "$OUT/$1/scenes" ] && ln -s ../scenes "$OUT/$1/$g/scenes"
    sandbox bash -c 'game "$@"' bash "$g" "$OUT/$1/$g" &
  done
}

# used by tools/net-compare.py: --net <processes> <folder>...: runs `host` and `client` of each folder together, in their own network (the file `games` says
# which game each one is)
if [ "$1" = "--net" ]; then
  max="$2"; shift 2
  for o in "$@"; do
    while [ "$(jobs -rp | wc -l)" -ge "$max" ]; do wait -n || true; done
    sandbox bash -c 'read -r h c < "$1/games"; game "$h" "$1/host" & game "$c" "$1/client" & wait' bash "$o" &
  done
  wait || true
  exit 0
fi

names=()
if [ "$1" = "--saves" ]; then
  SAVES="$(realpath "$2")"; n="${3:-4}"; ticks=("${@:4}"); [ ${#ticks[@]} -gt 0 ] || ticks=(10 60 200)
  rm -rf "$OUT"/saves-*
  i=0
  for f in "$SAVES"/*.msav; do
    name="saves-$((i % n))"; i=$((i + 1)); mkdir -p "$OUT/$name"
    s="$(basename "$f" .msav)"
    { echo "$s = slow:40; save:$f; world:5"; for t in "${ticks[@]}"; do echo "+$s.$t = tick:+$t; world:5"; done; } >> "$OUT/$name/steps.txt"
  done
  for ((g = 0; g < n; g++)); do [ -d "$OUT/saves-$g" ] && names+=("saves-$g"); done
else
  # (SPLIT=<n>: the steps are shared between <n> processes of each game; a step called `setup` goes to each of them)
  if [ "${SPLIT:-1}" -gt 1 ]; then
    mkdir -p "$OUT/split"; parts=()
    for f in "$@"; do
      b="$(basename "$f" .txt)"; rm -f "$OUT/split/$b"-*.txt
      awk -v n="$SPLIT" -v base="$OUT/split/$b" '/^#/ || /^ *$/ {next} /^setup/ {for(i = 0; i < n; i++) print > (base "-" i ".txt"); next} !/^\+/ {k++} {print > (base "-" (k % n) ".txt")}' "$f"
      parts+=("$OUT/split/$b"-*.txt)
      [ -d "$(dirname "$f")/scenes" ] && cp -r "$(dirname "$f")/scenes" "$OUT/split/"
    done
    set -- "${parts[@]}"
  fi
  for f in "$@"; do
    name="$(basename "$f" .txt)"; mkdir -p "$OUT/$name"; cp "$f" "$OUT/$name/steps.txt"; names+=("$name")
    rm -rf "$OUT/$name/scenes"; [ -d "$(dirname "$f")/scenes" ] && cp -r "$(dirname "$f")/scenes" "$OUT/$name/scenes"
  done
fi
for name in "${names[@]}"; do compare "$name"; done
wait
for name in "${names[@]}"; do
  echo "== $name"
  # a game that did not reach the end (LIMIT, crash)
  j="$(grep -c "^===" "$OUT/$name/java/dump.txt")" r="$(grep -c "^===" "$OUT/$name/rust/dump.txt")"
  [ "$j" = "$r" ] || echo "WARNING: the original game wrote $j screens, the port $r: one of them stopped (or reached the limit of $LIMIT s)"
  # (the scenarios sim-* and bench-* are only about the simulation)
  case "$name" in saves-*|sim-*|bench-*) ;; *) python3 "$RS/tools/ui-diff.py" "$OUT/$name/java/dump.txt" "$OUT/$name/rust/dump.txt" || true;; esac
  grep -q "^# " "$OUT/$name/java/dump.txt" && { python3 "$RS/tools/sim-diff.py" "$OUT/$name/java/dump.txt" "$OUT/$name/rust/dump.txt" ${SIMDIFF:--1} || true; }
done
