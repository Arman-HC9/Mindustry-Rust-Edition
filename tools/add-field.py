#!/usr/bin/env python3
"""Adds a field to a generated class (tools/block2rs.py output): the declaration at the end of `pub struct X`, and
its initializer at the end of every `X { ... }` struct literal of the `new_part*` constructors.

Usage: tools/add-field.py file.rs Struct 'doc' 'name: Type' 'init expr'"""
import re, sys


def add_field(path, struct, doc, decl, init):
    s = open(path).read()
    name = decl.split(':', 1)[0].strip()
    if re.search(r'\n    pub ' + name + r': ', s):
        print(f'{path}: {name} already declared')
        return
    m = re.search(r'pub struct ' + struct + r' \{\n(.*?)\n\}', s, re.S)
    docs = ''.join(f'    /// {d}\n' for d in doc.split('\n') if d) if doc else ''
    s = s[:m.end() - 2] + '\n' + docs + f'    pub {decl},' + s[m.end() - 2:]
    out = []
    pos = 0
    for lm in re.finditer(r'(?m)^(\s*)(?:let this = )?' + struct + r' \{\n', s):
        indent = lm.group(1)
        end = s.index('\n' + indent + '}', lm.end())
        out.append(s[pos:end])
        out.append(f'\n{indent}    {name}: {init},')
        pos = end
    out.append(s[pos:])
    s = ''.join(out)
    open(path, 'w').write(s)


if __name__ == '__main__':
    add_field(*sys.argv[1:6])
