#!/usr/bin/env python3
"""Draft converter for Mindustry content lists (Items.java, Liquids.java, Blocks.java...):
   name = new Type("id", args){{ field = value; ... }};
becomes
   let name = Type::new(args...); name.field.set(value); ... Items::set_name(name);
Statements it cannot convert are kept as `//JAVA: ...` lines to port by hand. Output goes to stdout.
Usage: tools/content2rs.py File.java Holder"""
import re, sys

def snake(n):
    return re.sub(r'(?<=[a-z0-9])([A-Z])', r'_\1', n).lower()

def expr(e):
    e = e.strip()
    e = re.sub(r'(?<![\w.])(\d+\.\d*|\d*\.\d+|\d+)[fF]\b', lambda m: m.group(1) if '.' in m.group(1) else m.group(1) + '.0', e)
    e = re.sub(r'Color\.valueOf\(', 'Color::value_of(', e)
    e = re.sub(r'\bColor\.(\w+)\.cpy\(\)', r'Color::\1', e)
    e = re.sub(r'\bColor\.(\w+)\b', r'Color::\1', e)
    e = re.sub(r'\bPal\.(\w+)\b', r'Pal::\1', e)
    e = re.sub(r'\b(Items|Liquids|StatusEffects|Fx|Bullets|UnitTypes|Blocks|Planets|Weathers)\.(\w+)\b', lambda m: m.group(1) + '::' + snake(m.group(2)) + '()', e)
    e = re.sub(r'\bnew Color\(([^)]*)\)', r'Color::rgbaf(\1)', e)
    return e

def balanced(src, j, open_c, close_c):
    """index after the bracket closing the one at src[j]"""
    depth = 0
    while True:
        c = src[j]
        if c == '"':
            j = src.index('"', j + 1)
        elif c == open_c:
            depth += 1
        elif c == close_c:
            depth -= 1
            if depth == 0:
                return j + 1
        j += 1

def split_args(a):
    out, depth, cur = [], 0, ''
    for c in a:
        if c in '([{': depth += 1
        if c in ')]}': depth -= 1
        if c == ',' and depth == 0:
            out.append(cur); cur = ''
        else:
            cur += c
    if cur.strip(): out.append(cur)
    return out

def convert(src, holder):
    out = []
    for m in re.finditer(r'(\w+)\s*=\s*new\s+(\w+)\(', src):
        name, ty = m.group(1), m.group(2)
        end = balanced(src, m.end() - 1, '(', ')')
        args = [expr(a) for a in split_args(src[m.end():end - 1])]
        ctor = 'new' if len(args) <= 1 else 'new_args'
        out.append(f'        let {snake(name)} = {ty}::{ctor}({", ".join(args)});')
        rest = src[end:]
        if re.match(r'\s*\{\{', rest):
            start = end + rest.index('{{')
            close = balanced(src, start, '{', '}')
            body = src[start + 2:close - 2]
            for st in re.split(r';\s*\n|;\s*$', body):
                st = st.strip()
                if not st: continue
                lines = [l for l in st.splitlines()]
                while lines and lines[0].strip().startswith('//'):
                    out.append('        ' + lines.pop(0).strip())
                st = '\n'.join(lines).strip()
                if not st: continue
                a = re.fullmatch(r'(\w+)\s*=\s*([^=].*)', st, re.S)
                if a:
                    out.append(f'        {snake(name)}.{snake(a.group(1))}.set({expr(a.group(2))});')
                else:
                    for l in st.splitlines():
                        out.append('        //JAVA: ' + l.strip())
        out.append(f'        {holder}::set_{snake(name)}({snake(name)});')
        out.append('')
    return '\n'.join(out)

if __name__ == '__main__':
    print(convert(open(sys.argv[1]).read(), sys.argv[2]))
