#!/usr/bin/env python3
"""Translates the tech tree DSL of SerpuloTechTree.java / ErekirTechTree.java (node(...) calls with lambdas) to Rust.

usage: techtree2rs.py <java file> --root-var <Planets.serpulo> > body.rs
Identifiers are resolved against the Rust content lists (Blocks, SectorPresets, UnitTypes, Items, Liquids)."""
import re, sys, os

ROOT = os.path.join(os.path.dirname(__file__), '..', 'mindustry', 'core', 'src', 'content')

def statics(path):
    s = open(os.path.join(ROOT, path)).read()
    return set(re.findall(r'^\s+(\w+) \w+_opt set_\w+:', s, re.M))

BLOCKS = statics('blocks.rs'); PRESETS = statics('sector_presets.rs'); UNITS = statics('unit_types.rs')

def snake(n):
    return re.sub(r'([A-Z])', lambda m: '_' + m.group(1).lower(), n)

def tokenize(src):
    src = re.sub(r'//[^\n]*', '', src)
    src = re.sub(r'/\*.*?\*/', '', src, flags=re.S)
    return re.findall(r'->|\w+(?:\.\w+)*|[(){},;=<>]|"[^"]*"|-?\d+\.?\d*f?', src)

class P:
    def __init__(s, toks): s.t = toks; s.i = 0
    def peek(s): return s.t[s.i] if s.i < len(s.t) else None
    def next(s): v = s.t[s.i]; s.i += 1; return v
    def expect(s, v):
        n = s.next()
        assert n == v, f"expected {v} got {n} at {s.i}: {s.t[s.i-8:s.i+4]}"

def ident(name):
    if '.' in name:
        cls, member = name.split('.', 1)
        if cls in ('Items', 'Liquids', 'UnitTypes', 'Blocks', 'SectorPresets', 'Planets'):
            return f"{cls}::{snake(member)}()"
        raise Exception('?' + name)
    n = snake(name)
    if n in BLOCKS: return f"Blocks::{n}()"
    if n in PRESETS: return f"SectorPresets::{n}()"
    if n in UNITS: return f"UnitTypes::{n}()"
    raise Exception('unknown identifier ' + name)

def parse_arg(p):
    t = p.peek()
    if t == '(':   # lambda: () -> { ... }
        p.next(); p.expect(')'); p.expect('->'); p.expect('{')
        return ('lambda', parse_stmts(p))
    if t == 'Seq.with':
        p.next(); p.expect('(')
        items = []
        while p.peek() != ')':
            items.append(parse_arg(p))
            if p.peek() == ',': p.next()
        p.expect(')')
        return ('objectives', items)
    if t == 'ItemStack.with':
        p.next(); p.expect('(')
        pairs = []
        while p.peek() != ')':
            item = p.next(); p.expect(','); amount = p.next()
            pairs.append((item, amount))
            if p.peek() == ',': p.next()
        p.expect(')')
        return ('stacks', pairs)
    if t == 'new':
        p.next(); cls = p.next(); p.expect('(')
        args = []
        while p.peek() != ')':
            args.append(parse_arg(p))
            if p.peek() == ',': p.next()
        p.expect(')')
        return ('new', cls, args)
    if t in ('true', 'false'):
        return ('lit', p.next())
    if re.match(r'^"', t):
        return ('lit', p.next())
    if t == 'erekirSector':
        p.next(); return ('var', 'erekir_sector')
    return ('id', p.next())

def parse_stmts(p):
    stmts = []
    while p.peek() != '}':
        name = p.next()
        if name in ('node', 'nodeProduce', 'nodeRoot'):
            p.expect('(')
            args = []
            while p.peek() != ')':
                args.append(parse_arg(p))
                if p.peek() == ',': p.next()
            p.expect(')'); p.expect(';')
            stmts.append(('call', name, args))
        else:
            # other statements: skip to ';' (handled by caller specially)
            raise Exception('unsupported statement ' + name)
    p.expect('}')
    return stmts

def obj(a):
    kind = a[0]
    if kind == 'new':
        cls, args = a[1], a[2]
        inner = ', '.join(ident(x[1]) if x[0] == 'id' else ident('Planets.' + x[1].split('.')[1]) for x in args)
        return f"Rc::new({cls}::new({inner})) as Rc<dyn Objective>"
    raise Exception(a)

def expr(a):
    k = a[0]
    if k == 'id': return ident(a[1])
    if k == 'lit': return a[1]
    if k == 'var': return a[1] + '.clone()'
    if k == 'stacks':
        return 'ItemStack::with(&[' + ', '.join(f"({ident(i)}, {n})" for i, n in a[1]) + '])'
    if k == 'objectives':
        return 'Seq::with(vec![' + ', '.join(obj(x) for x in a[1]) + '])'
    raise Exception(a)

def emit(stmt, ind):
    pad = '    ' * ind
    _, name, args = stmt
    lam = None
    if args and args[-1][0] == 'lambda':
        lam = args[-1][1]; args = args[:-1]
    if name == 'nodeRoot':
        raise Exception('root handled by caller')
    fn = {'node': 'node', 'nodeProduce': 'node_produce'}[name]
    has_obj = len(args) > 1
    if lam is None:
        assert name == 'node' and len(args) == 1, stmt
        return f"{pad}TechTree::node_leaf({expr(args[0])});\n"
    if has_obj and args[1][0] == 'stacks':
        reqs = expr(args[1])
        objs = expr(args[2]) if len(args) > 2 else None
        if name != 'node': raise Exception('stacks in nodeProduce')
        call = f"TechTree::node_req_obj({expr(args[0])}, {reqs}, {('Some(' + objs + ')') if objs else 'None'}, "
        out = f"{pad}{call}|| {{\n"
        for st in lam:
            out += emit(st, ind + 1)
        return out + f"{pad}}});\n"
    obj_expr = expr(args[1]) if has_obj else None
    if name == 'node':
        call = f"TechTree::node_obj({expr(args[0])}, {obj_expr}, " if has_obj else f"TechTree::node({expr(args[0])}, "
    else:
        call = f"TechTree::node_produce_obj({expr(args[0])}, {obj_expr}, " if has_obj else f"TechTree::node_produce({expr(args[0])}, "
    out = f"{pad}{call}|| {{\n"
    for s in lam:
        out += emit(s, ind + 1)
    out += f"{pad}}});\n"
    return out

def main():
    src = open(sys.argv[1]).read()
    body = src.split('public static void load(){')[1]
    # find the root call
    m = re.search(r'nodeRoot\(([^,]+),\s*(\w+),\s*(true,\s*)?\(\)\s*->\s*\{', body)
    rest = body[m.end():]
    toks = tokenize(rest)
    p = P(toks)
    stmts_root = []
    # context().researchCostMultipliers = costMultipliers;  (Erekir)
    pre = ''
    if toks[:6] == ['context', '(', ')', 'researchCostMultipliers', '=', 'costMultipliers'] or 'context().researchCostMultipliers' in rest[:200]:
        # skip the statement
        while p.next() != ';': pass
        pre = 'cost'
    stmts = parse_stmts(p)
    out = ''
    for s in stmts:
        out += emit(s, 3)
    sys.stdout.write(f"@@NAME@@={m.group(1)}\n@@CONTENT@@={m.group(2)}\n@@REQ@@={'true' if m.group(3) else 'false'}\n@@PRE@@={pre}\n" + out)

main()
