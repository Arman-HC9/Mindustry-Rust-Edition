#!/usr/bin/env python3
"""Rough Java -> Rust draft translator, to be finished by hand.

It turns the mechanical parts of a class into Rust-looking text: doc comments, constants, fields, method headers (with
overloads suffixed `_2`, `_3`… to be renamed), local declarations, `for` loops over an int range, `if`/`else`/`while`,
float/int literals, `this.`/field access through `self`, `return this;` -> `self`. Everything it does not understand is
left as is, so the compiler points at it. The output is a draft: review every method against the Java.

Usage: tools/java2rs.py File.java > draft.rs
"""
import re
import sys

PRIMS = {'float': 'f32', 'int': 'i32', 'boolean': 'bool', 'long': 'i64', 'double': 'f64', 'byte': 'i8', 'short': 'i16',
         'char': 'u16', 'void': None, 'String': 'String'}


def snake(name):
    s = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', name)
    s = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', s)
    return s.lower()


def rtype(t, param=False):
    t = t.strip()
    arr = t.endswith('[]')
    base = t[:-2] if arr else t
    rb = PRIMS.get(base, base)
    if arr:
        return f'&mut [{rb}]' if param else f'Vec<{rb}>'
    if param and rb not in ('f32', 'i32', 'bool', 'i64', 'f64', 'i8', 'i16', 'u16'):
        return '&str' if rb == 'String' else f'&{rb}'
    return rb


def float_literals(expr):
    """`1f` -> `1.0`, `2.5f` -> `2.5`, `0.f` -> `0.0`, `1e-6f` -> `1e-6`."""
    expr = re.sub(r'\b(\d+)\.f\b', r'\1.0', expr)
    expr = re.sub(r'\b(\d+\.\d*|\d*\.\d+|\d+(?:\.\d*)?[eE][-+]?\d+)[fF]\b', r'\1', expr)
    expr = re.sub(r'\b(\d+)[fF]\b', r'\1.0', expr)
    expr = re.sub(r'\b(\d+\.\d*|\d+)[dD]\b', lambda m: m.group(1) if '.' in m.group(1) else m.group(1) + '.0', expr)
    expr = re.sub(r'\b(\d+)L\b', r'\1i64', expr)
    return expr


def convert_expr(e, fields, statics):
    e = float_literals(e)
    e = re.sub(r'\bthis\.', 'self.', e)
    e = re.sub(r'\bnull\b', 'None', e)
    e = re.sub(r'\bMath\.(abs|sqrt|min|max|floor|ceil)\(', r'Math::\1(', e)
    e = re.sub(r'\(float\)\s*', '(as f32) ', e)
    e = re.sub(r'\(int\)\s*', '(as i32) ', e)
    e = re.sub(r'\(double\)\s*', '(as f64) ', e)
    # field access without `this.`
    def field(m):
        name = m.group(1)
        prev = e[max(0, m.start() - 1):m.start()]
        if prev in ('.', ':'):
            return name
        return f'self.{snake(name)}' if name in fields else name
    e = re.sub(r'(?<![\w.])([a-zA-Z_]\w*)\b(?!\s*\()', field, e)
    e = re.sub(r'self\.self\.', 'self.', e)
    # method calls on self: name(  -> self.name(
    return e


def convert_statement(s, fields, statics, indent):
    s = s.strip()
    pad = '    ' * indent
    if s == 'return this;':
        return pad + 'self'
    m = re.match(r'^(final\s+)?(float|int|boolean|long|double|byte|short|char|[A-Z]\w*(?:\[\])?)\s+(\w+\s*=.*);$', s)
    if m and not s.startswith('return'):
        t = rtype(m.group(2))
        parts = split_top(m.group(3), ',')
        out = []
        for p in parts:
            name, _, val = p.partition('=')
            out.append(f'{pad}let mut {snake(name.strip())}: {t} = {convert_expr(val.strip(), fields, statics)};')
        return '\n'.join(out)
    if s.startswith('return '):
        return pad + convert_expr(s[len('return '):-1], fields, statics)
    return pad + convert_expr(s, fields, statics)


def split_top(s, sep):
    depth = 0
    out, cur = [], ''
    for c in s:
        if c in '([{':
            depth += 1
        elif c in ')]}':
            depth -= 1
        if c == sep and depth == 0:
            out.append(cur)
            cur = ''
        else:
            cur += c
    out.append(cur)
    return out


def convert_body(body, fields, statics, indent):
    """Line-oriented: joins statements, converts control flow headers."""
    # join continuation lines into statements
    lines = []
    buf = ''
    for raw in body.split('\n'):
        t = raw.strip()
        if not t:
            if buf:
                buf += ' '
            continue
        if t.startswith('//'):
            if not buf:
                lines.append(t)
            continue
        buf = (buf + ' ' + t).strip() if buf else t
        if buf.endswith(';') or buf.endswith('{') or buf.endswith('}'):
            lines.append(buf)
            buf = ''
    if buf:
        lines.append(buf)

    out = []
    level = indent
    for l in lines:
        if l.startswith('//'):
            out.append('    ' * level + l)
            continue
        m = re.match(r'^\}?\s*(else\s+)?if\s*\((.*)\)\s*\{$', l)
        if m:
            if l.startswith('}'):
                level -= 1
                out.append('    ' * level + '} else if ' + convert_expr(m.group(2), fields, statics) + ' {')
            else:
                out.append('    ' * level + 'if ' + convert_expr(m.group(2), fields, statics) + ' {')
            level += 1
            continue
        if re.match(r'^\}\s*else\s*\{$', l):
            out.append('    ' * (level - 1) + '} else {')
            continue
        m = re.match(r'^if\s*\((.*)\)\s*(return .*;|throw .*;|[^{].*;)$', l)
        if m:
            inner = m.group(2)
            if inner.startswith('throw '):
                inner_rs = 'panic!("' + inner[6:-1].replace('"', "'") + '");'
            else:
                inner_rs = convert_statement(inner, fields, statics, 0).strip()
                if inner.startswith('return '):
                    inner_rs = 'return ' + inner_rs + ';'
                elif not inner_rs.endswith(';'):
                    inner_rs += ';'
            out.append('    ' * level + f'if {convert_expr(m.group(1), fields, statics)} {{ {inner_rs} }}')
            continue
        m = re.match(r'^for\s*\(int\s+(\w+)\s*=\s*([^;]+);\s*\1\s*<\s*([^;]+);\s*\1\+\+\)\s*\{?$', l)
        if m:
            out.append('    ' * level + f'for {m.group(1)} in {convert_expr(m.group(2), fields, statics)}..{convert_expr(m.group(3), fields, statics)} {{')
            level += 1
            if not l.endswith('{'):
                out.append('    ' * level + '// (single-statement loop body follows)')
            continue
        m = re.match(r'^while\s*\((.*)\)\s*\{$', l)
        if m:
            out.append('    ' * level + f'while {convert_expr(m.group(1), fields, statics)} {{')
            level += 1
            continue
        if l == '}':
            level -= 1
            out.append('    ' * level + '}')
            continue
        if l.startswith('throw new '):
            out.append('    ' * level + 'panic!("' + l[len('throw new '):-1].replace('"', "'") + '");')
            continue
        out.append(convert_statement(l, fields, statics, level) + ('' if l.startswith('return') else ''))
    return '\n'.join(out)


def main(path):
    src = open(path).read()
    src = re.sub(r'^(package|import) .*\n', '', src, flags=re.M)
    cls = re.search(r'class (\w+)', src).group(1)
    out = [f'// port of: {path}', '']

    # fields
    # class-level declarations: exactly one indentation level (4 spaces)
    fields = set(re.findall(r'^ {4}(?:public |private |protected )?(?:final )?(?:float|int|boolean|long|double)(?:\[\])?\s+(\w+)\s*[=;,]', src, re.M))
    statics = set(re.findall(r'static\s+(?:final\s+)?\w+(?:\[\])?\s+(\w+)', src))
    fields -= statics

    counts = {}
    pos = 0
    pattern = re.compile(r'((?:[ \t]*/\*\*.*?\*/\s*)?)[ \t]*(?:@\w+\s*)*(public|protected|private)?\s*(static\s+)?(final\s+)?([\w<>\[\], ]+?)\s+(\w+)\s*\(([^)]*)\)\s*(?:throws [\w, ]+)?\{', re.S)
    while True:
        m = pattern.search(src, pos)
        if not m:
            break
        if m.group(6) in ('if', 'for', 'while', 'switch', 'catch'):
            pos = m.end()
            continue
        # match braces
        i = m.end()
        depth = 1
        while depth:
            if src[i] == '{':
                depth += 1
            elif src[i] == '}':
                depth -= 1
            i += 1
        body = src[m.end():i - 1]
        doc = m.group(1)
        for d in re.findall(r'^\s*\*?\s?(.*)$', re.sub(r'/\*\*|\*/', '', doc), re.M):
            if d.strip():
                out.append('    /// ' + d.strip())
        ret, name, params = m.group(5).strip(), m.group(6), m.group(7)
        is_static = bool(m.group(3))
        is_ctor = name == cls and ret in ('public', 'private', 'protected', '')
        rname = snake(name)
        counts[rname] = counts.get(rname, 0) + 1
        if counts[rname] > 1:
            rname = f'{rname}_{counts[rname]}'
        ps = []
        for p in split_top(params, ','):
            p = re.sub(r'\bfinal\s+', '', p.strip())
            if not p:
                continue
            t, n = p.rsplit(None, 1)
            ps.append(f'{snake(n)}: {rtype(t, True)}')
        r = rtype(ret) if ret != cls else '&mut Self'
        recv = [] if is_static else ['&mut self']
        sig = ', '.join(recv + ps)
        out.append(f'    /// `{ret} {name}({re.sub(r"\\s+", " ", params.strip())})`')
        out.append(f'    pub fn {rname}({sig}){" -> " + r if r else ""} {{')
        out.append(convert_body(body, fields, statics, 2))
        out.append('    }')
        out.append('')
        pos = i
    print('\n'.join(out))


if __name__ == '__main__':
    main(sys.argv[1])
