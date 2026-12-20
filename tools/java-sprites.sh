#!/usr/bin/env bash
# Runs Mindustry's sprite pipeline (tools/build.gradle `pack`: ImagePacker, antialiasing, TexturePacker) with the original Java
# code, in a scratch tree (target/spritegen/work), and writes the atlas to target/spritegen/work/core/assets/sprites. Nothing is
# written in the Java tree. Reference for the Rust port of mindustry/tools; `tools/java-sprites.sh --install` also copies the atlas to
# resources/sprites (what the Rust client reads until the Rust pipeline produces it).
# Needs tools/java-gen.sh and tools/oracle.sh to have run once (target/javagen/core, target/oracle/ext).
set -euo pipefail
RS="$(cd "$(dirname "$0")/.." && pwd)"
P="$(dirname "$RS")"
M="$P/Mindustry-160.8"
OUT="$RS/target/spritegen"
W="$OUT/work"
G=~/.gradle/caches/modules-2/files-2.1
RHINO=$(find "$G/com.github.Anuken/rhino" -name 'rhino-*.jar' | head -1)
LZ4=$(find "$G/at.yawk.lz4/lz4-java/1.12.0" -name 'lz4-java-1.12.0.jar' | head -1)
CP="$RS/target/javagen/core:$RS/target/javagen/proc:$RS/target/javagen/arc:$RHINO:$LZ4:$P/Arc-160.8/arc-core/unsafe/unsafe.jar:$RS/target/oracle/ext:$P/Arc-160.8/natives/natives-desktop/libs"
mkdir -p "$OUT/classes"
T="$M/tools/src/mindustry/tools"
javac -nowarn -cp "$CP" -d "$OUT/classes" "$T/ImagePacker.java" "$T/Generators.java" "$T/ImageTileGenerator.java" "$T/IconConverter.java" "$RS/oracle/java/SpriteFinish.java" 2>&1 | grep -v "^Note:" || true

rm -rf "$W"; mkdir -p "$W/core/assets-raw" "$W/core/assets/icons" "$W/core/assets/sprites"
cp -r "$M/core/assets-raw/sprites" "$W/core/assets-raw/sprites_out"
cp "$M/core/assets/icons/icons.properties" "$W/core/assets/icons/"
mkdir -p "$W/core/assets-raw/sprites_out/generated"
(cd "$W/core/assets-raw/sprites_out/generated" && java -Duser.language=en -Duser.country=US -cp "$OUT/classes:$CP" mindustry.tools.ImagePacker)
# the rest of the `pack` task: icons move, antialiasing, packing
java -cp "$OUT/classes:$CP" SpriteFinish "$W/core/assets-raw/sprites_out" "$W/core/assets/sprites"
echo "atlas: $W/core/assets/sprites"
if [ "${1:-}" = "--install" ]; then
  mkdir -p "$RS/resources/sprites"
  cp "$W/core/assets/sprites/"* "$RS/resources/sprites/"
  cp "$W/core/assets/icons/icons.properties" "$RS/resources/icons.properties" || true
  echo "installed to resources/sprites"
fi
