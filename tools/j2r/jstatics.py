#!/usr/bin/env python3
r"""Converts a Java class of `public static final T a = ..., b = ...;` constants built at class initialization (Fx,
the effect list) to a Rust draft: every constant is created in declaration order at the first access to any of them,
like the Java class initializer (an `Effect` takes its id from its creation order), and has an accessor `Fx::name()`.

Initializers are translated with j2r (lambdas get the parameter types of the Rust constructor); a chained call
(`new Effect(...).layer(...)`) runs on the created object. Constants whose initializer uses a class listed with
`--missing` keep their place (so ids stay identical) but get `todo!()` renderers: `|_| todo!("PORT-INCOMPLETE ...")`.
Private static temporaries become `thread_temp!` accessors.
Usage: jstatics.py File.java --type Effect [--imports Draw,Lines,...] [--missing Unit,Bullet,...] > draft.rs"""
import os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import api as apimod
import j2r
from jclass import find_body

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def split_top(s):
    out, depth, cur, i = [], 0, '', 0
    while i < len(s):
        c = s[i]
        if c == '"':
            j = i + 1
            while s[j] != '"':
                if s[j] == '\\': j += 1
                j += 1
            cur += s[i:j + 1]; i = j + 1; continue
        if s.startswith('//', i):
            j = s.index('\n', i)
            cur += s[i:j]; i = j; continue
        if c in '([{': depth += 1
        if c in ')]}': depth -= 1
        if c == ',' and depth == 0:
            out.append(cur); cur = ''
        else:
            cur += c
        i += 1
    if cur.strip(): out.append(cur)
    return out


def convert(path, ty, imports, missing):
    src = open(path, encoding='utf-8').read()
    cls = os.path.basename(path)[:-5]
    A = apimod.build([(os.path.join(ROOT, 'arc/arc-core/src'), 'arc_core'), (os.path.join(ROOT, 'mindustry/core/src'), 'crate')])
    entry = A.setdefault(cls, {'module': 'crate', 'methods': [], 'fields': {}, 'consts': {}})
    temps = []
    for fm in re.finditer(r'^    (?:private |protected |public )?static final ([\w<>\[\]]+) (\w+) = new (\w+)\(\);', src, re.M):
        temps.append(fm.groups())
        entry['methods'].append({'rust': j2r.snake(fm.group(2)), 'java': fm.group(2), 'params': [], 'rparams': [],
                                 'static': True, 'ret': fm.group(1), 'rret': '&mut ' + fm.group(1)})
    m = re.search(r'public static final ' + ty + r'\s', src)
    start = m.end()
    end = start
    depth = 0
    # the declaration ends at the first ';' at depth 0
    i = start
    while True:
        c = src[i]
        if c == '"':
            i += 1
            while src[i] != '"':
                if src[i] == '\\': i += 1
                i += 1
        elif src.startswith('//', i):
            i = src.index('\n', i)
        elif c in '([{':
            depth += 1
        elif c in ')]}':
            depth -= 1
        elif c == ';' and depth == 0:
            end = i
            break
        i += 1
    decls = []
    for d in split_top(src[start:end]):
        d = d.strip()
        # leading comments
        lines = d.splitlines()
        docs = []
        while lines and (lines[0].strip().startswith('//') or lines[0].strip().startswith('/*') or lines[0].strip().startswith('*')):
            docs.append(lines.pop(0).strip())
        d = '\n'.join(lines).strip()
        mm = re.match(r'(\w+)\s*=\s*(.*)$', d, re.S)
        decls.append((docs, mm.group(1), mm.group(2)))
    names = [n for _, n, _ in decls]
    for n in names:
        entry['methods'].append({'rust': j2r.snake(n), 'java': n, 'params': [], 'rparams': [], 'static': True,
                                 'ret': ty, 'rret': "&'static " + ty})
    T = j2r.Translator(A, [cls] + list(imports), {})
    missing_re = re.compile(r'\b(' + '|'.join(m.replace('.', r'\.') for m in missing) + r')\b') if missing else None
    body = []
    incomplete = []
    for docs, name, init in decls:
        for dl in docs:
            body.append('        ' + dl)
        rn = j2r.snake(name)
        expr = init
        try:
            p = j2r.Parser(expr)
            e = p.expr()
            chain = []
            while e[0] == 'call' and e[1] is not None and e[1][0] != 'name':
                chain.insert(0, (e[2], e[3]))
                e = e[1]
            if missing_re and missing_re.search(init):
                incomplete.append(name)
                if e[0] == 'new':
                    args = [a for a in e[2] if a[0] != 'lambda']
                    fake = ('new', e[1], args + [('lambda', [(None, '_e')], ('call', None, 'TODO', []))], None)
                    base = T.ex(fake, j2r.Scope())
                    base = base.replace('|_e: &mut EffectContainer| todo()', f'|_e: &mut EffectContainer| todo!("PORT-INCOMPLETE: {name} needs {", ".join(sorted(set(missing_re.findall(init))))}")')
                else:
                    base = f'todo!("PORT-INCOMPLETE: {name}")'
            else:
                base = T.ex(e, j2r.Scope())
            if chain:
                body.append(f'        let {rn} = {base};')
                for cname, cargs in chain:
                    call = ('call', ('name', '__self'), cname, cargs)
                    sc = j2r.Scope()
                    sc.vars['__self'] = ty
                    body.append('        ' + T.ex(call, sc).replace('__self', rn) + ';')
            else:
                body.append(f'        let {rn} = {base};')
        except Exception as ex:
            incomplete.append(name)
            body.append(f'        //J2R-FAILED {name}: {str(ex)[:150]}')
            for l in init.splitlines():
                body.append('        //JAVA: ' + l)
            body.append(f'        let {rn}: &\'static {ty} = todo!("PORT-INCOMPLETE: {name} (translation failed)");')
    out = []
    out.append(f'pub struct {cls};\n')
    out.append(f'struct Statics {{\n' + ''.join(f"    {j2r.snake(n)}: &'static {ty},\n" for n in names) + '}\n')
    out.append('static STATICS: arc_core::rt::global::Global<Statics> = arc_core::rt::global::Global::lazy(|| {\n' +
               '\n'.join(body) + '\n        Statics { ' + ', '.join(j2r.snake(n) for n in names) + ' }\n});\n')
    out.append(f'#[allow(non_snake_case)]\nimpl {cls} {{')
    for t, n, c in temps:
        out.append(f'    arc_core::thread_temp!(fn {j2r.snake(n)}() -> {t} = {c}::new());')
    for n in names:
        out.append(f"    pub fn {j2r.snake(n)}() -> &'static {ty} {{\n        STATICS.get().{j2r.snake(n)}\n    }}\n")
    out.append('    /// The field names, in declaration order (reflection on the Java class).')
    out.append('    pub const NAMES: &\'static [&\'static str] = &[' + ', '.join(f'"{n}"' for n in names) + '];\n')
    out.append(f"    /// The value of the static field `name` (reflection).\n    pub fn by_name(name: &str) -> Option<&'static {ty}> {{\n        let s = STATICS.get();\n        Some(match name {{\n" +
               ''.join(f'            "{n}" => s.{j2r.snake(n)},\n' for n in names) + '            _ => return None,\n        })\n    }\n')
    out.append('}')
    uses = []
    for u in sorted(T.uses):
        if u == cls or u not in A:
            continue
        mod = A[u].get('module') or ''
        if mod.split('::')[-1] == j2r.snake(u).replace('r#', '') or A[u].get('is_trait'):
            uses.append(f'use {mod}::{u};')
    return '\n'.join(uses) + '\n\n' + '\n'.join(out), T.unresolved, incomplete


if __name__ == '__main__':
    args = sys.argv[1:]
    ty = args[args.index('--type') + 1]
    imports = args[args.index('--imports') + 1].split(',') if '--imports' in args else []
    missing = args[args.index('--missing') + 1].split(',') if '--missing' in args else []
    text, unresolved, incomplete = convert(args[0], ty, imports, missing)
    import subprocess
    r = subprocess.run(['rustfmt', '--edition', '2024', '--emit', 'stdout', '--quiet'], input=text, capture_output=True, text=True)
    print(r.stdout if r.returncode == 0 and r.stdout.strip() else text)
    print('// unresolved: ' + ', '.join(sorted(set(unresolved))), file=sys.stderr)
    print('// incomplete: ' + ', '.join(incomplete), file=sys.stderr)
