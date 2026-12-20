r"""API tables of the Rust port, read from its sources: for each Rust type (impl target), its methods with the Java
name and parameter types (from the `/// \`javaName(Type a, ...)\`` doc comments of overloads, otherwise derived from the
Rust signature), whether they are static, their return type; struct fields and their types; associated consts.
Used by j2r.py to resolve Java calls to the right Rust overload."""
import os, re, json

RUST_TO_JAVA = {'f32': 'float', 'f64': 'double', 'i32': 'int', 'i64': 'long', 'i16': 'short', 'i8': 'byte', 'u16': 'char',
                'bool': 'boolean', 'str': 'String', 'String': 'String', 'Self': 'Self'}


def camel(rust):
    parts = rust.split('_')
    return parts[0] + ''.join(p[:1].upper() + p[1:] for p in parts[1:])


def java_type_of_rust(t, self_ty):
    t = t.strip()
    t = re.sub(r"&'static\s+", '', t)
    t = re.sub(r"&\s*(mut\s+)?", '', t)
    t = re.sub(r"\bdyn\s+", '', t)
    t = t.replace('impl ', '')
    if t.startswith('Option<') and t.endswith('>'):
        t = t[7:-1]
    if t in ('Self', 'self'):
        return self_ty
    if t.startswith('Vec<') or t.startswith('[') or t.endswith(']'):
        inner = re.sub(r'^Vec<|>$|^\[|\]$|;.*$', '', t)
        return java_type_of_rust(inner, self_ty) + '[]'
    if t.startswith('Fn') or t.startswith('FnMut') or t.startswith('FnOnce'):
        return 'lambda'
    t = t.split('<')[0].split('::')[-1]
    return RUST_TO_JAVA.get(t, t)


def split_params(s):
    out, depth, cur = [], 0, ''
    for c in s:
        if c in '<([': depth += 1
        if c in '>)]': depth -= 1
        if c == ',' and depth == 0:
            out.append(cur); cur = ''
        else:
            cur += c
    if cur.strip(): out.append(cur)
    return [p.strip() for p in out if p.strip()]


def scan_file(path, module, api):
    src = open(path, encoding='utf-8').read()
    # impl blocks
    for m in re.finditer(r'^(?:impl(?:<[^>]*>)?\s+(?:([\w:]+)(?:<[^>]*>)?\s+for\s+)?|pub trait\s+)([\w]+)(?:<[^>]*>)?(?:\s*:\s*[^{]+)?\s*\{', src, re.M):
        trait, ty = m.group(1), m.group(2)
        start = m.end()
        depth, j = 1, start
        while depth and j < len(src):
            if src[j] == '{': depth += 1
            elif src[j] == '}': depth -= 1
            j += 1
        body = src[start:j - 1]
        entry = api.setdefault(ty, {'module': module, 'methods': [], 'fields': {}, 'consts': {}})
        if m.group(0).startswith('pub trait'):
            entry['is_trait'] = True
            entry['module'] = module
        if not entry.get('module'):
            entry['module'] = module
        if trait:
            tname = trait.split('::')[-1]
            entry.setdefault('traits', [])
            if tname not in entry['traits']:
                entry['traits'].append(tname)
        for fm in re.finditer(r'((?:[ \t]*(?:///[^\n]*|#\[[^\n]*\])\n)*)[ \t]*(?:pub(?:\(crate\))? )?(?:const )?fn (\w+)(?:<[^>]*>)?\(', body):
            doc, name = fm.group(1), fm.group(2)
            # balanced parameter list (closure types contain parentheses)
            depth, k = 1, fm.end()
            while depth and k < len(body):
                if body[k] == '(':
                    depth += 1
                elif body[k] == ')':
                    depth -= 1
                k += 1
            params = body[fm.end():k - 1]
            rest = body[k:k + 300]
            rm = re.match(r'\s*(?:->\s*(.+?))?\s*(?:where\b[^{]*)?[{;]', rest, re.S)
            ret = (rm.group(1) or '').strip() if rm else ''
            if '=' in ret:
                continue
            ps = split_params(params)
            static = not (ps and re.match(r"&?(?:'\w+\s+)?(mut\s+)?self\b|self\b|mut self\b", ps[0]))
            if not static: ps = ps[1:]
            rust_params = []
            for p in ps:
                if ':' in p:
                    pn, pt = p.split(':', 1)
                    rust_params.append((pn.strip(), pt.strip()))
            jsig = re.search(r'`(\w+)\(([^`]*)\)`', doc)
            if jsig and len(split_params(jsig.group(2))) == len(rust_params) or jsig and jsig.group(2).strip() == '' and not rust_params:
                jname = jsig.group(1)
                jtypes = [re.sub(r'\s+\w+$', '', x).strip() for x in split_params(jsig.group(2))]
                jtypes = [re.sub(r'@\w+\s+', '', x) for x in jtypes]
            else:
                jname = camel(name)
                jtypes = [java_type_of_rust(t, ty) for _, t in rust_params]
            entry['methods'].append({'rust': name, 'java': jname, 'params': jtypes,
                                     'rparams': [t for _, t in rust_params], 'static': static,
                                     'ret': java_type_of_rust(ret, ty) if ret else 'void', 'rret': ret})
        for tm in re.finditer(r'thread_temp!\(\s*(?:#\[[^\]]*\]\s*)*pub fn (\w+)\(\)\s*->\s*([\w:<>]+)', body):
            entry['methods'].append({'rust': tm.group(1), 'java': camel(tm.group(1)), 'params': [], 'rparams': [],
                                     'static': True, 'ret': java_type_of_rust(tm.group(2), ty), 'rret': '&mut ' + tm.group(2)})
        for cm in re.finditer(r'pub const (\w+):\s*([^=]+?)\s*=', body):
            entry['consts'][cm.group(1)] = java_type_of_rust(cm.group(2), ty)
    # type aliases (closure parameter types) and Deref targets (fields of the embedded superclass)
    for am in re.finditer(r'^pub type (\w+)(?:<[^>]*>)?\s*=\s*([^;]+);', src, re.M):
        api.setdefault('__aliases__', {})[am.group(1)] = am.group(2).strip()
    for dm in re.finditer(r'impl(?:<[^>]*>)?\s+(?:std::ops::)?Deref\s+for\s+(\w+)\s*\{\s*type Target\s*=\s*(\w+)', src):
        api.setdefault(dm.group(1), {'module': module, 'methods': [], 'fields': {}, 'consts': {}})['deref'] = dm.group(2)
    # module-level statics/consts: members of the Java class named after the file (`interp.rs` -> `Interp`)
    cname = ''.join(p[:1].upper() + p[1:] for p in module.split('::')[-1].split('_'))
    for sm in re.finditer(r'^pub (?:static|const) (\w+):\s*([^=]+?)\s*=', src, re.M):
        entry = api.setdefault(cname, {'module': module, 'methods': [], 'fields': {}, 'consts': {}})
        entry.setdefault('mod_statics', {})[sm.group(1)] = {'type': java_type_of_rust(sm.group(2), cname), 'path': module + '::' + sm.group(1)}
    # struct fields
    for m in re.finditer(r'^pub struct (\w+)(?:<[^>]*>)?\s*\{(.*?)^\}', src, re.M | re.S):
        entry = api.setdefault(m.group(1), {'module': module, 'methods': [], 'fields': {}, 'consts': {}})
        entry['module'] = module
        for fm in re.finditer(r'^\s*pub (\w+):\s*([^,\n]+),', m.group(2), re.M):
            rt = fm.group(2).strip()
            cell = None
            cm = re.match(r'(Cell|RefCell)<(.*)>$', rt)
            if cm:
                cell, rt = cm.group(1), cm.group(2)
            entry['fields'][fm.group(1)] = {'type': java_type_of_rust(rt, m.group(1)), 'cell': cell, 'rtype': rt}
    for m in re.finditer(r'^pub struct (\w+);', src, re.M):
        api.setdefault(m.group(1), {'module': module, 'methods': [], 'fields': {}, 'consts': {}})['module'] = module


def build(roots):
    """roots: [(src_dir, crate_path)] e.g. ('arc/arc-core/src', 'arc_core')"""
    api = {}
    for src_dir, crate in roots:
        for d, _, files in os.walk(src_dir):
            for f in sorted(files):
                if not f.endswith('.rs'): continue
                p = os.path.join(d, f)
                rel = os.path.relpath(p, src_dir)[:-3].split(os.sep)
                if rel[-1] in ('mod', 'lib'): rel = rel[:-1]
                scan_file(p, '::'.join([crate] + rel), api)
    return api


if __name__ == '__main__':
    import sys
    here = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    a = build([(os.path.join(here, 'arc/arc-core/src'), 'arc_core'), (os.path.join(here, 'mindustry/core/src'), 'crate')])
    for t in sys.argv[1:]:
        print(json.dumps(a.get(t), indent=1)[:4000])
