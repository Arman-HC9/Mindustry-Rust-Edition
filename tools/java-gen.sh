#!/usr/bin/env bash
# Runs Mindustry's Java annotation processors (annotations/) over core/src with javac -proc:only and writes the
# generated sources (mindustry.gen.*) to target/javagen/gen: the reference for the Rust code generators of
# mindustry/macros. Nothing is written in the Java tree (resources are copied to the processor classpath).
set -euo pipefail
RS="$(cd "$(dirname "$0")/.." && pwd)"
P="$(dirname "$RS")"
M="$P/Mindustry-160.8"
OUT="$RS/target/javagen"
G=~/.gradle/caches/modules-2/files-2.1
jar(){ find "$G/$1" -name "$2" | head -1; }
JAVAPOET=$(jar com.squareup/javapoet/1.13.0 'javapoet-1.13.0.jar')
RHINO=$(jar com.github.Anuken/rhino 'rhino-*.jar')
LZ4=$(jar at.yawk.lz4/lz4-java/1.12.0 'lz4-java-1.12.0.jar')
UNSAFE="$P/Arc-160.8/arc-core/unsafe/unsafe.jar"
mkdir -p "$OUT"
EXPORTS=()
for pk in code api model processing parser util tree file main jvm comp; do
  EXPORTS+=(--add-exports "jdk.compiler/com.sun.tools.javac.$pk=ALL-UNNAMED")
done
EXPORTS+=(--add-exports "java.base/sun.reflect.annotation=ALL-UNNAMED")
JEXPORTS=()
for a in "${EXPORTS[@]}"; do [ "$a" = --add-exports ] && JEXPORTS+=(-J--add-opens) || JEXPORTS+=("-J${a/=ALL-UNNAMED/=ALL-UNNAMED}"); done

# Arc core + every extension core needs.
if [ ! -f "$OUT/arc/.stamp" ]; then
  rm -rf "$OUT/arc"; mkdir -p "$OUT/arc"
  { find "$P/Arc-160.8/arc-core/src" -name "*.java"
    for e in flabel freetype g3d fx arcnet packer; do find "$P/Arc-160.8/extensions/$e/src" -name "*.java"; done
  } > "$OUT/arc-src.txt"
  javac -nowarn -proc:none -cp "$UNSAFE" -d "$OUT/arc" @"$OUT/arc-src.txt" 2>&1 | grep -v "^Note:" || true
  touch "$OUT/arc/.stamp"
fi

# The processors.
if [ ! -f "$OUT/proc/.stamp" ]; then
  rm -rf "$OUT/proc"; mkdir -p "$OUT/proc"
  find "$M/annotations/src/main/java" -name "*.java" > "$OUT/proc-src.txt"
  javac -nowarn -proc:none "${EXPORTS[@]}" -cp "$OUT/arc:$UNSAFE:$JAVAPOET" -d "$OUT/proc" @"$OUT/proc-src.txt" 2>&1 | grep -v "^Note:" || true
  cp -r "$M/annotations/src/main/resources/." "$OUT/proc/"
  [ -f "$OUT/proc/mindustry/annotations/entity/EntityProcess.class" ] && touch "$OUT/proc/.stamp"
fi
PROCS=$(cd "$M/annotations/src/main/java" && grep -rlE " extends BaseProcessor| extends AbstractProcessor" --include=*.java . \
  | xargs grep -L "abstract class" | sed 's#^\./##; s#\.java$##; s#/#.#g' | paste -sd, -)

# BaseProcessor.rootDirectory = class output dir 8 levels up: a fake root with core/ linked (read only) and a writable
# copy of annotations/src/main/resources (the entity processor adds revisions there when serialized fields change).
ROOT="$OUT/root"
rm -rf "$OUT/gen" "$ROOT"; mkdir -p "$OUT/gen" "$ROOT/annotations/src/main"
ln -s "$M/core" "$ROOT/core"
cp -r "$M/annotations/src/main/resources" "$ROOT/annotations/src/main/resources"
CLASSES="$ROOT/a/b/c/d/e/f"; mkdir -p "$CLASSES"
find "$M/core/src" -name "*.java" > "$OUT/core-src.txt"
javac -nowarn -proc:only "${JEXPORTS[@]}" -processor "$PROCS" -processorpath "$OUT/proc:$OUT/arc:$UNSAFE:$JAVAPOET" \
  -cp "$OUT/proc:$OUT/arc:$UNSAFE:$RHINO:$LZ4:$JAVAPOET" -s "$OUT/gen" -d "$CLASSES" \
  -Xmaxerrs 5 @"$OUT/core-src.txt" 2>&1 | grep -v "^Note:" | tail -30 || true
diff -r "$M/annotations/src/main/resources" "$ROOT/annotations/src/main/resources" && echo "revisions/classids unchanged"
echo "generated: $(find "$OUT/gen" -name '*.java' | wc -l) files in $OUT/gen"

# Compile Mindustry core (sources + generated) for oracles that need Mindustry classes (tools/oracle.sh adds it to the
# classpath when present).
rm -rf "$OUT/core"; mkdir -p "$OUT/core"
{ cat "$OUT/core-src.txt"; find "$OUT/gen" -name "*.java"; } > "$OUT/core-all.txt"
javac -nowarn -proc:none -cp "$OUT/proc:$OUT/arc:$UNSAFE:$RHINO:$LZ4" -d "$OUT/core" @"$OUT/core-all.txt" 2>&1 | grep -v "^Note:" | tail -5 || true
echo "core classes: $(find "$OUT/core" -name '*.class' | wc -l)"
