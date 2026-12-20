"""Generate the GL20/GL30 trait impls of ext-profiling's GL20Interceptor / GL30Interceptor from the Java sources.

Each Java method is matched to the Rust trait method whose doc comment carries the same Java signature; the counters the
Java body bumps (calls, textureBindings, stateChanges, drawCalls, shaderSwitches, vertexCount.put(count)) and whether it
calls check() are reproduced. Usage: gen-gl-interceptor.py 20|30 (prints the impl blocks)."""
import os, re, sys
root = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), '')
rs = root + 'mindustry-rs/arc/arc-core/src/graphics/'


def norm(sig):
    sig = re.sub(r'\s+', ' ', sig).strip()
    # drop parameter names: "int target, Buffer data" -> "int,Buffer"
    m = re.match(r'(\S+) (\w+)\((.*)\)$', sig)
    ret, name, params = m.groups()
    types = [p.strip().rsplit(' ', 1)[0] for p in params.split(',') if p.strip()]
    return name + '(' + ','.join(types) + ')'


def trait_methods(f):
    src = open(rs + f).read()
    out = {}
    for m in re.finditer(r'/// `([^`]+)`\n    fn (gl_\w+)\(&mut self(?:, )?([^)]*)\)( -> [^{]+)? \{', src):
        out[norm(m.group(1))] = (m.group(2), m.group(3), (m.group(4) or '').strip())
    return out


def java_methods(f):
    src = open(f).read()
    out = []
    for m in re.finditer(r'@Override\s*public (\S+) (gl\w+)\(([^)]*)\)\{(.*?)\n    \}', src, re.S):
        ret, name, params, body = m.groups()
        out.append((norm(f'{ret} {name}({params})'), name, body))
    return out


def gen(which):
    java = java_methods(root + f'Arc-160.8/extensions/profiling/src/arc/profiling/GL{which}Interceptor.java')
    traits = {'20': trait_methods('gl20.rs')}
    if which == '30':
        traits['30'] = trait_methods('gl30.rs')
    blocks = {k: [] for k in traits}
    for key, jname, body in java:
        trait = next((t for t in traits if key in traits[t]), None)
        if trait is None:
            sys.exit(f'no trait method for {key}')
        rname, params, ret = traits[trait][key]
        args = ', '.join(p.split(':')[0].strip() for p in params.split(',') if p.strip())
        lines = []
        for stmt in re.findall(r'(textureBindings\+\+|stateChanges\+\+|drawCalls\+\+|shaderSwitches\+\+|calls\+\+|vertexCount\.put\(count\))', body):
            field = {'textureBindings++': 'texture_bindings', 'stateChanges++': 'state_changes', 'drawCalls++': 'draw_calls',
                     'shaderSwitches++': 'shader_switches', 'calls++': 'calls'}.get(stmt)
            if field:
                lines.append(f'self.base.{field}.set(self.base.{field}.get() + 1);')
            else:
                lines.append('self.base.vertex_count.borrow_mut().put(count as f32);')
        target = 'self.inner()' if trait == '20' else 'self.inner().as_gl30().expect("GL30Interceptor: wrapped GL is not a GL30")'
        call = f'{target}.{rname}({args})'
        if '//Errors by glGetError are undetectable' in body:
            comment = '//Errors by glGetError are undetectable\n'
        else:
            comment = ''
        checks = 'check();' in body
        r = f' {ret}' if ret else ''
        out = [f'    fn {rname}(&mut self{", " if params.strip() else ""}{params}){r} {{']
        out += ['        ' + l for l in lines]
        if ret:
            out.append(f'        let result = {call};')
        else:
            out.append(f'        {call};')
        if comment:
            out.append('        ' + comment.strip())
        if checks:
            out.append(f'        self.check("{jname}");')
        if ret:
            out.append('        result')
        out.append('    }')
        blocks[trait].append('\n'.join(out))
    return blocks


blocks = gen(sys.argv[1])
for t, b in blocks.items():
    print(f'@@{t}')
    print('\n\n'.join(b))
