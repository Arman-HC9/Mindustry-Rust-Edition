#!/usr/bin/env python3
"""Compares how every network packet is written and read by the original (target/javagen, made by tools/java-gen.sh) and by the port (the generated
`call.rs` of the last build): same functions of `TypeIO`, same order, same conditions; same senders, priority and reliability.

    tools/packet-audit.py [<call.rs>]
"""
import pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
builds = sorted(ROOT.glob("target/*/build/mindustry-core/*/out/gen/call.rs"), key=lambda p: p.stat().st_mtime)
if len(sys.argv) < 2 and not builds: sys.exit("build mindustry-core first")
rust = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else builds[-1]).read_text()


def body(text, start):
    """the block that starts at the first brace after `start`"""
    i = text.index("{", start); depth = 0
    for j in range(i, len(text)):
        depth += {"{": 1, "}": -1}.get(text[j], 0)
        if depth == 0: return text[i:j + 1]


snake = lambda s: re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", s).lower().replace("vec_2", "vec2")
bad = count = 0
for f in sorted((ROOT / "target/javagen/gen/mindustry/gen").glob("*CallPacket*.java")):
    java = f.read_text(); name = f.stem; count += 1
    m = re.search(r"\bimpl crate::net::packet::Packet for " + name + r"\b", rust)
    if not m: print(f"{name}: missing"); bad += 1; continue
    text = body(rust, m.start())
    # (an empty packet does not have the methods)
    part = lambda s, sig: body(s, s.index(sig)) if sig in s else ""
    for what, jsig, rsig in ("write", "void write(Writes", "fn write("), ("read", "void handled()", "fn handled("):
        j = [snake(a or b or ("server" if c == "server" else "client")) for a, b, c in re.findall(r"TypeIO\.(\w+)\(|\b(?:WRITE|READ)\.(\w+)\(|if\(mindustry\.Vars\.net\.(\w+)\(\)", part(java, jsig))]
        r = [snake(a or b or c) for a, b, c in re.findall(r"TypeIO::(\w+)\(|\b(?:write|read)\s*\.(\w+)\(|if crate::vars::Vars::net\(\)\.(\w+)\(\)", part(text, rsig))]
        norm = lambda l: [{"str": "string", "write_vec2_nullable": "write_vec_nullable", "read_vec2_nullable": "read_vec_nullable"}.get(x, x) for x in l]
        if norm(j) != norm(r):
            print(f"{name}.{what}:\n   java {' '.join(j)}\n   rust {' '.join(r)}"); bad += 1
    # who can send it, the priority
    j = (int(m[1]) if (m := re.search(r"getPriority\(\) \{\s*return (\d+)", java)) else None, "void handleServer" in java, "void handleClient" in java, "__forward(" in part(java, "void handleServer"))
    r = (int(m[1]) if (m := re.search(r"fn get_priority\(&self\) -> i32 \{\s*(\d+)", text)) else None, "fn handle_server" in text, "fn handle_client" in text, "_forward(" in part(text, "fn handle_server"))
    if j != r: print(f"{name}: (priority, from a client, from the server, forwarded)\n   java {j}\n   rust {r}"); bad += 1


def calls(text, method, packet, net, send):
    """packet -> for each method of `Call` that sends it: when the game runs it itself, when and how it is sent"""
    out = {}
    for m in re.finditer(method, text):
        b = body(text, m.end())
        p = re.search(packet, b)
        if not p: continue
        # (the parameters of a remote method are not in its conditions)
        conditions = [" ".join(re.findall(r"!|\|\||&&|server|client|active", c)) for c in re.findall(net, b[:p.start()])]
        sends = [(k.lower().replace("_", ""), r) for k, r in re.findall(send, b)]
        out.setdefault(p[1], []).append((conditions, sends))
    return {k: sorted(map(str, v)) for k, v in out.items()}


java = calls((ROOT / "target/javagen/gen/mindustry/gen/Call.java").read_text(), r"\bstatic void \w+\(", r"new (\w+CallPacket\d*)\(\)", r"if\((.*)\) \{", r"\.(send|sendExcept)\((?:\w+, )?packet, (true|false)\)")
rust = calls(rust[rust.index("impl Call {"):], r"\bpub fn \w+\(", r"= (\w+CallPacket\d*)::default\(\)", r"if (.*?) \{", r"\.(send|send_except)\(\s*(?:\w+,\s*)?std::sync::Arc::new\(packet\),\s*(true|false),?\s*\)")
for name in sorted(java):
    if java[name] != rust.get(name): print(f"Call -> {name}:\n   java {java[name]}\n   rust {rust.get(name)}"); bad += 1
print(f"{count} packets, {bad} differences")
sys.exit(bad > 0)
