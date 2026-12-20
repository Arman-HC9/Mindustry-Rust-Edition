#!/usr/bin/env python3
"""Adds `#[load(..)]` attributes (the port of Java's `@Load` fields, see mindustry/macros load_region_process.rs) to the Rust
classes: for every `@Load(...) TextureRegion[...] name;` of the given Java files (default: all of Mindustry core), the matching
`pub name: RefCell<..>` field of the Rust struct gets the attribute (the field is declared when missing) and the struct gets
`#[mindustry_attrs::loads]`. Fields whose `length` is not a literal are listed and left alone.

Usage: tools/add-loads.py [File.java ...]   (run from mindustry-rs/)"""
import os, re, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PROJ = os.path.dirname(ROOT)
sys.path.insert(0, os.path.join(ROOT, 'tools'))
add_field = __import__('add-field'.replace('-', '_'), fromlist=['x']) if False else None

def snake(n):
    s = re.sub(r'(?<=[a-z0-9])([A-Z])', r'_\1', n)
    s = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', s)
    return s.lower()

def rust_path(java):
    out = subprocess.run(['python3', os.path.join(ROOT, 'tools/port-status.py'), '--map', os.path.relpath(java, PROJ)], capture_output=True, text=True, cwd=ROOT).stdout
    m = re.search(r'-> (\S+\.rs)', out) or re.search(r'(mindustry/\S+\.rs)', out)
    return os.path.join(ROOT, m.group(1)) if m else None

LOAD = re.compile(r'@Load\(([^)]*)\)\s*(?:public |protected |private )?\s*(TextureRegion(?:\[\])*)\s+([A-Za-z0-9_]+(?:\s*,\s*[A-Za-z0-9_]+)*)\s*;')
SIMPLE = re.compile(r'@Load\("([^"]*)"\)')

def parse_args(a):
    a = a.strip()
    if a.startswith('"') and a.count('"') == 2 and ',' not in a:
        return {'value': a.strip('"')}
    d = {}
    for m in re.finditer(r'(\w+)\s*=\s*("[^"]*"|\{[^}]*\}|[^,]+)', a):
        d[m.group(1)] = m.group(2).strip()
    if 'value' in d: d['value'] = d['value'].strip('"')
    if 'fallback' in d: d['fallback'] = d['fallback'].strip('"')
    return d

def process(java):
    src = open(java).read()
    # the top-level class
    cm = re.search(r'(?m)^public (?:abstract )?class (\w+)', src)
    if not cm: return
    cls = cm.group(1)
    entries = []
    for m in LOAD.finditer(src):
        args = parse_args(m.group(1)); typ = m.group(2); names = [n.strip() for n in m.group(3).split(',')]
        for n in names: entries.append((n, typ, args))
    if not entries: return
    rs = rust_path(java)
    if not rs or not os.path.exists(rs):
        print('no rust file for', java); return
    s = open(rs).read()
    if not re.search(r'pub struct ' + cls + r'\b', s):
        print(rs, ': struct', cls, 'not found'); return
    changed = False
    for name, typ, args in entries:
        dims = typ.count('[]')
        rn = snake(name)
        parts = []
        parts.append('"%s"' % args['value'])
        if 'fallback' in args: parts.append('fallback = "%s"' % args['fallback'])
        if 'length' in args:
            if not re.fullmatch(r'\d+', args['length']):
                print(f'{java}: {name}: non-literal length {args["length"]}'); continue
            parts.append('length = ' + args['length'])
        if 'lengths' in args:
            nums = re.findall(r'\d+', args['lengths'])
            if not nums: print(f'{java}: {name}: non-literal lengths'); continue
            parts.append('lengths = [' + ', '.join(nums) + ']')
        attr = '    #[load(' + ', '.join(parts) + ')]\n'
        if re.search(r'#\[load\([^\n]*\)\]\n    pub ' + rn + ':', s):
            continue
        rty = 'RefCell<' + 'Vec<' * dims + 'TextureRegion' + '>' * dims + '>'
        m = re.search(r'(?m)^    pub ' + rn + r': ', s)
        if m:
            s = s[:m.start()] + attr + s[m.start():]
        else:
            ms = re.search(r'pub struct ' + cls + r' \{\n(.*?)\n\}', s, re.S)
            s = s[:ms.end() - 2] + '\n' + attr + f'    pub {rn}: {rty},' + s[ms.end() - 2:]
            # initializer in every constructor literal
            out = []; pos = 0
            for lm in re.finditer(r'(?m)^(\s*)(?:let this = )?' + cls + r' \{\n', s):
                indent = lm.group(1)
                end = s.index('\n' + indent + '}', lm.end())
                out.append(s[pos:end]); out.append(f'\n{indent}    {rn}: RefCell::new(Default::default()),'); pos = end
            out.append(s[pos:]); s = ''.join(out)
        changed = True
    if changed:
        if '#[mindustry_attrs::loads]' not in s.split('pub struct ' + cls)[0][-200:]:
            s = re.sub(r'(?m)^(pub struct ' + cls + r'\b)', '#[mindustry_attrs::loads]\n\\1', s, count=1)
        if 'use std::cell::' in s and 'RefCell' not in s.split('use std::cell::')[1].split(';')[0]:
            s = re.sub(r'use std::cell::\{?([^;}]*)\}?;', lambda m: 'use std::cell::{' + m.group(1).strip() + ', RefCell};', s, count=1)
        elif 'use std::cell::' not in s:
            s = s.replace('\nuse ', '\nuse std::cell::RefCell;\nuse ', 1)
        if 'TextureRegion' in s and 'texture_region::TextureRegion' not in s:
            s = s.replace('\nuse ', '\nuse arc_core::graphics::g2d::texture_region::TextureRegion;\nuse ', 1)
        open(rs, 'w').write(s)
        print('updated', os.path.relpath(rs, ROOT))

def main():
    files = sys.argv[1:]
    if not files:
        for d, _, fs in os.walk(os.path.join(PROJ, 'Mindustry-160.8/core/src')):
            for f in fs:
                if f.endswith('.java') and '@Load' in open(os.path.join(d, f)).read():
                    files.append(os.path.join(d, f))
    for f in sorted(files):
        process(f)

main()
