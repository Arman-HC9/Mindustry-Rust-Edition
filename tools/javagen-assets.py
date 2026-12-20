#!/usr/bin/env python3
"""Extracts what AssetsProcess generated in Java (target/javagen, see tools/java-gen.sh) into
oracle/golden/AssetsGen.txt: sounds (name id path), musics, Tex regions, Iconc constants, Icon glyphs and Iconc.all.
The Rust test mindustry/macros/tests/oracle_assets.rs prints the same summary from the Rust processor."""
import os, re, sys
RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
G = os.path.join(RS, "target/javagen/gen/mindustry/gen")
def read(n): return open(os.path.join(G, n + ".java"), encoding="utf-8").read()
out = []
s = read("Sounds")
for m in re.finditer(r'load\("([^"]+)", arc\.audio\.Sound\.class\)\.loaded = a -> \{ (\w+) = \(arc\.audio\.Sound\)a; soundToId\.put\(a, (\d+)\)', s):
    out.append(f"sound {m.group(2)} {m.group(3)} {m.group(1)}")
s = read("Musics")
for m in re.finditer(r'load\("([^"]+)", arc\.audio\.Music\.class\)\.loaded = a -> \{ (\w+) = ', s):
    out.append(f"music {m.group(2)} {m.group(1)}")
s = read("Tex")
tex = sorted(re.findall(r'(\w+) = arc\.Core\.atlas\.drawable\("([^"]+)"\)', s))
out += [f"tex {a} {b}" for a, b in tex]
s = read("Iconc")
for m in re.finditer(r'\\u([0-9a-f]{4})\s*\n\s*\*/\s*\n\s*public static final char (\w+) =', s):
    out.append(f"iconc {m.group(2)} {int(m.group(1), 16)}")
s = read("Icon")
for m in re.finditer(r'(\w+)Small = mindustry\.ui\.Fonts\.getGlyph\(mindustry\.ui\.Fonts\.def, \(char\)(\d+)\)', s):
    out.append(f"glyph {m.group(1)} {m.group(2)}")
s = read("Iconc")
lit = s[s.index('all = "') + 7:]
lit = lit[:lit.index('";')]
lit = re.sub(r'\\u([0-9a-fA-F]{4})', lambda m: chr(int(m.group(1), 16)), lit).replace('\\"', '"').replace('\\\\', '\\')
out.append("all " + ",".join(str(ord(c)) for c in lit))
with open(os.path.join(RS, "oracle/golden/AssetsGen.txt"), "w") as f:
    f.write("\n".join(out) + "\n")
print(f"golden: oracle/golden/AssetsGen.txt ({len(out)} lines)")
