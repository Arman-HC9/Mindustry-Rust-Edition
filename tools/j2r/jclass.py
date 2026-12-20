#!/usr/bin/env python3
r"""Converts the static methods of a Java class to a Rust `impl` draft with j2r.Translator.

- Each method keeps its Java signature as a doc comment (`/// \`text(String text, float x, ...)\``), which is how the
  API tables resolve calls to overloads. Overloads: the one with the fewest parameters keeps the snake_case name, the
  others get the names of their extra parameters appended (`text_scale_align`).
- `static final` temporaries become `thread_temp!` accessors; other static fields are listed for hand porting.
- The class is registered in the API table before translation, so its methods call each other correctly.
Usage: jclass.py File.java [--class Name] [--imports Draw,Lines,...] > draft.rs
"""
import os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import api as apimod
import j2r

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

COPY_TYPES = {'Color', 'Vec2', 'Rect'}


def rust_param(jt):
    jt = jt.strip()
    if jt in j2r.PRIM_RUST:
        return j2r.PRIM_RUST[jt]
    if jt == 'String':
        return '&str'
    if jt.endswith('...'):
        return '&[' + rust_param(jt[:-3]) + ']'
    if jt.endswith('[]'):
        inner = rust_param(jt[:-2])
        return '&[' + inner.lstrip('&') + ']'
    if jt in COPY_TYPES:
        return jt
    if jt in ('Runnable',):
        return 'impl Fn()'
    if jt in ('Position',):
        return '&dyn Position'
    if jt == 'Object':
        return 'Option<arc_core::rt::java::AnyObj>'
    return '&' + jt.split('<')[0]


def rust_ret(jt):
    if jt == 'void':
        return ''
    if jt in j2r.PRIM_RUST:
        return ' -> ' + j2r.PRIM_RUST[jt]
    if jt == 'String':
        return ' -> String'
    return ' -> ' + jt.split('<')[0]


def split_params(s):
    out, depth, cur = [], 0, ''
    for c in s:
        if c in '<': depth += 1
        if c in '>': depth -= 1
        if c == ',' and depth == 0:
            out.append(cur); cur = ''
        else:
            cur += c
    if cur.strip(): out.append(cur)
    res = []
    for p in out:
        p = re.sub(r'@\w+\s+', '', p.strip()).replace('final ', '')
        m = re.match(r'(.+?)\s+(\w+)$', p)
        res.append((m.group(1).strip(), m.group(2)))
    return res


def find_body(src, i):
    """index just after the '}' closing the '{' at src[i]"""
    depth = 0
    j = i
    while True:
        c = src[j]
        if c == '"':
            j += 1
            while src[j] != '"':
                if src[j] == '\\': j += 1
                j += 1
        elif c == "'":
            j += 1
            while src[j] != "'":
                if src[j] == '\\': j += 1
                j += 1
        elif src.startswith('//', j):
            j = src.index('\n', j)
        elif src.startswith('/*', j):
            j = src.index('*/', j) + 1
        elif c == '{':
            depth += 1
        elif c == '}':
            depth -= 1
            if depth == 0:
                return j + 1
        j += 1


def parse_methods(src, cls):
    """[(doc, mods, ret, name, params, body)] of the class's methods at member depth (4 spaces)"""
    out = []
    for m in re.finditer(r'((?:^    /\*\*.*?\*/\s*\n)?)^    ((?:public |protected |private |static |final |synchronized |@\w+ )*)(?:<[^>]+>\s+)?([\w<>\[\], ?.]+?)\s+(\w+)\(([^)]*)\)\s*(?:throws [\w, .]+)?\s*\{', src, re.M | re.S):
        doc, mods, ret, name, params = m.group(1), m.group(2), m.group(3), m.group(4), m.group(5)
        if name in ('if', 'for', 'while', 'switch') or ret in ('new', 'return') or not mods.strip():
            continue
        bstart = m.end() - 1
        bend = find_body(src, bstart)
        out.append((doc, mods, ret, name, split_params(params), src[bstart + 1:bend - 1]))
    return out


def rust_names(methods):
    by = {}
    for mm in methods:
        by.setdefault(mm[3], []).append(mm)
    names = {}
    for name, ms in by.items():
        base = j2r.snake(name)
        shortest = min(ms, key=lambda x: len(x[4]))
        used = set()
        for mm in sorted(ms, key=lambda x: len(x[4])):
            if mm is shortest:
                n = base
            else:
                extra = [p for _, p in mm[4] if p not in [q for _, q in shortest[4]]]
                if not extra:
                    extra = [t.split('<')[0].replace('[]', 's') for t, _ in mm[4]]
                n = base + '_' + '_'.join(j2r.snake(x).replace('r#', '') for x in extra)
            k = 2
            while n in used:
                n = f'{n}{k}'; k += 1
            used.add(n)
            names[id(mm)] = n
    return names


def convert(path, cls=None, imports=()):
    src = open(path, encoding='utf-8').read()
    cls = cls or os.path.basename(path)[:-5]
    A = apimod.build([(os.path.join(ROOT, 'arc/arc-core/src'), 'arc_core'), (os.path.join(ROOT, 'mindustry/core/src'), 'crate')])
    methods = parse_methods(src, cls)
    names = rust_names(methods)
    entry = A.setdefault(cls, {'module': 'crate', 'methods': [], 'fields': {}, 'consts': {}})
    entry['methods'] = [m for m in entry['methods'] if not any(m['java'] == mm[3] for mm in methods)]
    for mm in methods:
        entry['methods'].append({'rust': names[id(mm)], 'java': mm[3], 'params': [t for t, _ in mm[4]],
                                 'rparams': [rust_param(t) for t, _ in mm[4]], 'static': 'static' in mm[1],
                                 'ret': mm[2], 'rret': rust_ret(mm[2])})
    # static temporaries
    temps = []
    for fm in re.finditer(r'^    (?:public |private |protected )?static final ([\w<>\[\]]+) (\w+) = (.+?);\s*$', src, re.M):
        temps.append(fm.groups())
        entry['methods'].append({'rust': j2r.snake(fm.group(2)), 'java': fm.group(2), 'params': [], 'rparams': [],
                                 'static': True, 'ret': fm.group(1), 'rret': '&mut ' + fm.group(1)})
    T = j2r.Translator(A, [cls] + list(imports), {})
    out = [f'pub struct {cls};', '', f'impl {cls} {{']
    for ty, name, init in temps:
        out.append(f'    arc_core::thread_temp!(fn {j2r.snake(name)}() -> {ty} = {init});  //JAVA-INIT')
    for mm in methods:
        doc, mods, ret, name, params, body = mm
        for line in doc.strip().splitlines():
            t = line.strip().strip('/*').strip()
            if t:
                out.append(f'    /// {t}')
        sig = f'{name}(' + ', '.join(f'{t} {n}' for t, n in params) + ')'
        out.append(f'    /// `{sig}`')
        vis = 'pub ' if 'private' not in mods else ''
        try:
            assigned = T.assigned_names(j2r.Parser(body).block_body())
        except Exception:
            assigned = set()
        rparams = ', '.join(f'{"mut " if n in assigned else ""}{j2r.snake(n)}: {rust_param(t)}' for t, n in params)
        selfp = '' if 'static' in mods else ('&self, ' if params else '&self')
        T.ref_vars = {n for t, n in params if rust_param(t).startswith('&') or rust_param(t).startswith('impl')}
        try:
            bodyrs = T.stmts(body, {n: t.replace('...', '[]') for t, n in params}, 2)
        except Exception as ex:  # keep going: the method is left for hand porting
            bodyrs = '        //J2R-FAILED: ' + str(ex).replace('\n', ' ')[:200] + '\n' + '\n'.join('        //JAVA: ' + l for l in body.strip().splitlines()) + '\n    '
        out.append(f'    {vis}fn {names[id(mm)]}({selfp}{rparams}){rust_ret(ret)} {{\n{bodyrs}}}')
        out.append('')
    out.append('}')
    for mm in methods:
        for t, _ in mm[4]:
            b = t.replace('...', '').replace('[]', '').split('<')[0]
            if b in A:
                T.uses.add(b)
    for ty, _, _ in temps:
        b = ty.replace('[]', '').split('<')[0]
        if b in A:
            T.uses.add(b)
    uses = []
    for u in sorted(T.uses):
        if u == cls or u not in A:
            continue
        mod = A[u].get('module') or ''
        if mod.split('::')[-1] == j2r.snake(u).replace('r#', '') or A[u].get('is_trait'):
            uses.append(f'use {mod}::{u};')
    return '\n'.join(uses) + '\n\n' + '\n'.join(out), T.unresolved


if __name__ == '__main__':
    args = sys.argv[1:]
    cls, imports = None, []
    if '--class' in args:
        cls = args[args.index('--class') + 1]
    if '--imports' in args:
        imports = args[args.index('--imports') + 1].split(',')
    text, unresolved = convert(args[0], cls, imports)
    import subprocess
    r = subprocess.run(['rustfmt', '--edition', '2024', '--emit', 'stdout', '--quiet'], input=text, capture_output=True, text=True)
    print(r.stdout if r.returncode == 0 and r.stdout.strip() else text)
    print('// unresolved: ' + ', '.join(sorted(set(unresolved))), file=sys.stderr)
