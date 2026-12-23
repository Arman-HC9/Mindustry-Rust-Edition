#!/usr/bin/env python3
"""Heuristic audit: what a Java file mentions and its port does not. For each ported file it compares

- the texts (bundle keys, settings, names of sprites…): `"@mods.initfailed"`;
- the constants of the big registries: `Sounds.x`, `Fx.x`, `Icon.x`, `Tex.x`, `Styles.x`, `Pal.x`, `Layer.x`, `Stat.x`, `StatusEffects.x`, `Binding.x`, `KeyCode.x`…;
- the events that are fired and heard, and the remote calls;
- how many times it asks about the state of the game (`flag`): `mobile`, `headless`, `net.client()`, `state.isCampaign()`, `state.rules.x`…: a condition that is missing;
- the methods that are called (`call`, longer list: the collections of Java have other names in Rust).

Usage: python3 tools/literal-audit.py [path prefix of the Java files] [-c text const event flag call]   (run from mindustry-rs/)
The output is a list to review: a text can be built in another way, or live in another file.
"""
import argparse, os, re, sys
from collections import Counter
from pathlib import Path

RS = Path(__file__).resolve().parent.parent
P = RS.parent

REGISTRIES = "Sounds Musics Fx Icon Iconc Tex Styles Pal Layer Stat StatUnit StatusEffects Binding KeyCode Blocks Items Liquids UnitTypes Bullets Weathers Planets SectorPresets Color Interp Trigger Cursor SystemCursor CacheLayer BuildVisibility Category BlockFlag Env Fonts Shaders Lines Fill Drawf Align Touchable Scaling Blending LAccess ContentType GameStateState Gamemode Team Attribute Units Damage Geometry PlanetDialog Call".split()


# (words of the language, methods of the collections and of the classes of Java)
COLLECTIONS = set("""if for while switch catch synchronized super this return throw new assert yield
size isEmpty any contains containsKey remove removeAll removeValue removeIndex indexOf addAll addUnique clear each eachFilter select selectFrom map mapInt mapFloat flatMap sort sortComparing reverse copy peek pop first firstOpt
random find toArray toSeq asSet asMap keys values entries keySet entrySet iterator hasNext next with withArrays insert swap set get put getOrDefault getNull increment ensureCapacity truncate shrink resize as cast equals hashCode compare compareTo
toString valueOf ordinal name charAt substring length startsWith endsWith replace replaceAll split trim toLowerCase toUpperCase equalsIgnoreCase format join append toCharArray getBytes parseInt parseFloat parseDouble parseLong intValue floatValue
getClass getSimpleName getName getSuperclass isAnonymousClass isInstance isAssignableFrom getDeclaredField getField getFields getType newInstance getModifiers printStackTrace getMessage getCause run accept apply test call close flush
min max abs sqrt pow floor ceil round signum clone finalize wait notify start setDaemon interrupt arraycopy fill asList of stream filter collect forEach currentTimeMillis nanoTime isNaN isInfinite floatToIntBits intBitsToFloat doubleValue longValue
booleanValue byteValue asFloat asInt asString asBoolean obtain free self""".split())


def strip_java(s):
    """Without comments; the strings stay."""
    return re.sub(r'"(?:\\.|[^"\\\n])*"|\'(?:\\.|[^\'\\])\'|//[^\n]*|/\*.*?\*/', lambda m: m.group(0) if m.group(0)[0] in "\"'" else " ", s, flags=re.S)


def strip_rust(s):
    # (the comments of the port quote the Java code)
    return re.sub(r'r(#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|//[^\n]*|/\*.*?\*/', lambda m: " " if m.group(0).startswith(("//", "/*")) else m.group(0), s, flags=re.S)


def unescape(t):
    return t.replace('\\n', '\n').replace('\\t', '\t').replace('\\"', '"').replace("\\'", "'").replace('\\\\', '\\')


def texts(s, rust=False):
    out = []
    for m in re.finditer(r'r(#*)"(.*?)"\1|"((?:\\.|[^"\\])*)"' if rust else r'"((?:\\.|[^"\\\n])*)"', s, flags=re.S):
        if rust: out.append(m.group(2) if m.group(2) is not None else unescape(re.sub(r'\\\n\s*', '', m.group(3))))
        else: out.append(unescape(m.group(1)))
    return out


def norm(name):
    return name.replace("_", "").lower()


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("prefix", nargs="?", default="")
    p.add_argument("-c", nargs="+", default=["text", "const", "event"], choices=["text", "const", "event", "flag", "call"])
    args = p.parse_args()
    ported = {}
    for path in RS.rglob("*.rs"):
        rel = path.relative_to(RS)
        if rel.parts[0] in ("target", "tools"): continue
        s = path.read_text(errors="replace")
        for j in re.findall(r"^// port of: (\S+\.java)", s, flags=re.M): ported.setdefault(j, []).append(s)
    total = Counter()
    for j in sorted(ported):
        if not j.startswith(args.prefix) or "/test/" in j or not (P / j).exists(): continue
        java = strip_java((P / j).read_text(errors="replace"))
        java = re.sub(r"^\s*(?:import|package)\b[^\n]*|@\w+\([^)]*\)", " ", java, flags=re.M)
        rust = strip_rust("\n".join(ported[j]))
        lines = []
        if "text" in args.c:
            have = "\0".join(texts(rust, True)).lower()
            missing = [t for t in dict.fromkeys(texts(java)) if len(t.strip()) > 1 and t.lower() not in have and t.strip().lower() not in have]
            if missing: lines.append(("text", missing))
        if "const" in args.c:
            used = {(r, n) for r, n in re.findall(r"\b(" + "|".join(REGISTRIES) + r")\.(\w+)\b", re.sub(r'"(?:\\.|[^"\\\n])*"', '""', java)) if n not in ("class", "this")}
            code = re.sub(r'"(?:\\.|[^"\\])*"', '""', rust)
            names = {norm(n) for n in re.findall(r"[A-Za-z_]\w*", code)}
            # (the overloads have a suffix: `Units.nearby` is `Units::nearby_rect`; some values have a getter: `Shaders::get_shield`)
            missing = sorted(f"{r}.{n}" for r, n in used if not any(x.startswith((norm(n), "get" + norm(n))) for x in names))
            if missing: lines.append(("const", missing))
        if "event" in args.c:
            def count(s, java_code):
                c = Counter()
                pat = (r"Events\.on\((\w+)\.class", r"Events\.run\((?:EventType\.)?Trigger\.(\w+)", r"Events\.fire\(\s*(?:new\s+)?(?:EventType\.)?(?:Trigger\.)?(\w+)") if java_code else \
                    (r"Events::on\w*\(\s*(?:move\s*)?\|\s*\w+\s*:\s*&\s*(?:[\w]+::)*(\w+)", r"Events::run\w*\(\s*(?:[\w]+::)*Trigger::(\w+)", r"Events::fire\w*\(\s*&?\s*(?:[\w]+::)*(\w+)")
                for kind, r in zip(("on", "run", "fire"), pat):
                    for n in re.findall(r, s): c[(kind, norm(n))] += 1
                return c
            a, b = count(java, True), count(rust, False)
            missing = [f"{k[0]} {k[1]} {a[k]}/{b[k]}" for k in a if a[k] > b[k]]
            if missing: lines.append(("event", missing))
        if "flag" in args.c:
            code, names = re.sub(r'"(?:\\.|[^"\\\n])*"', '""', java), re.sub(r'"(?:\\.|[^"\\])*"', '""', rust)
            a = Counter(norm(n) for n in re.findall(r"\b(mobile|ios|android|steam|headless|isAndroid|isIos|isMac|isWindows|isLinux)\b", code))
            a.update("net." + n for n in re.findall(r"\bnet\.(client|server|active)\(\)", code))
            a.update(norm(n) for n in re.findall(r"\bstate\.(is\w+)\(|\b(?:state\.)?rules\.(\w+)|\bstate\.(?!rules|is)(\w+)", code) for n in n if n)
            a.update("player." + norm(n) for n in re.findall(r"\bplayer\.(dead|isBuilder|isLocal|admin|shooting|boosting)\b", code))
            b = Counter(norm(n) for n in re.findall(r"[A-Za-z_]\w*", names))
            b.update("net." + n for n in re.findall(r"\bnet(?:\(\))?\s*\.(client|server|active)\(\)|\bnet\w*\.(client|server|active)\(\)", names) for n in n if n)
            b.update("player." + norm(n) for n in re.findall(r"\.(dead|is_builder|is_local|admin|shooting|boosting)\b", names))
            missing = [f"{k} {a[k]}/{b[k]}" for k in a if a[k] > b[k]]
            if missing: lines.append(("flag", missing))
        if "call" in args.c:
            called = set(re.findall(r"(?<![\w])\.?([a-z]\w*)\(", re.sub(r'"(?:\\.|[^"\\\n])*"', '""', java)))
            names = {norm(n) for n in re.findall(r"[A-Za-z_]\w*", re.sub(r'"(?:\\.|[^"\\])*"', '""', rust))}
            missing = sorted(n for n in called - COLLECTIONS if not any(x.startswith((norm(n), "get" + norm(n), re.sub("^(get|set|is)", "", norm(n)))) for x in names))
            if missing: lines.append(("call", missing))
        if lines:
            print(j.split("/src/", 1)[-1])
            for kind, missing in lines:
                total[kind] += len(missing)
                print(f"   {kind}: " + " | ".join(repr(m)[1:-1] if kind == "text" else m for m in missing))
    print(f"TOTAL {dict(total)}", file=sys.stderr)


if __name__ == "__main__":
    main()
