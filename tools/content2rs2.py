#!/usr/bin/env python3
"""Translator of Mindustry content definitions (UnitTypes.java, Blocks.java...) to Rust: the `load()` body, whose
statements create content objects with Java double-brace initializers, nested at any depth:

    dagger = new UnitType("dagger"){{ speed = 0.5f; weapons.add(new Weapon("large-weapon"){{ bullet = new
        BasicBulletType(2.5f, 9){{ width = 7f; }}; }}); }};

The Java evaluation order is kept (content ids depend on it: every `new BulletType` registers a content object).
Each `new T(args){{ body }}` becomes `let vN = T::new_*(args);` followed by the body's statements on `vN`; a field
assignment uses the field's Rust storage (`Cell` `.set`, `RefCell` `*borrow_mut() =`), known from the Rust sources;
unqualified names resolve against the innermost object, then the enclosing ones (anonymous classes see the fields
of the outer instances), then the locals. What cannot be translated becomes `// PORT-INCOMPLETE: <java>`.

Usage: tools/content2rs2.py File.java Holder [--out file.rs]   (prints the body of `load()`)"""
import os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import block2rs

RS = block2rs.RS
JAVA = block2rs.JAVA
RUST = block2rs.RUST
snake = block2rs.snake


class Unsupported(Exception):
    pass


# ---------------------------------------------------------------- tokens

TOK = re.compile(r'''
    (?P<ws>\s+|//[^\n]*|/\*.*?\*/)
  | (?P<tblock>\"\"\"[ \t]*\n.*?\"\"\")
  | (?P<str>"(?:\\.|[^"\\])*")
  | (?P<chr>'(?:\\.|[^'\\])')
  | (?P<num>(?:0[xX][0-9a-fA-F_]+[lL]?)|(?:\d[\d_]*\.?\d*(?:[eE][+-]?\d+)?[fFdDlL]?)|(?:\.\d+(?:[eE][+-]?\d+)?[fFdD]?))
  | (?P<id>[A-Za-z_$][\w$]*)
  | (?P<op>>>>=|<<=|>>=|>>>|->|::|\+\+|--|&&|\|\||==|!=|<=|>=|\+=|-=|\*=|/=|%=|&=|\|=|\^=|<<|>>|[{}()\[\];,.?:=<>+\-*/%!~&|^@])
''', re.S | re.X)


def tokenize(src):
    out = []
    pos = 0
    while pos < len(src):
        m = TOK.match(src, pos)
        if not m:
            raise ValueError(f'token at {src[pos:pos + 30]!r}')
        pos = m.end()
        if m.lastgroup == 'ws':
            continue
        if m.lastgroup == 'tblock':
            out.append(('str', text_block(m.group('tblock'))))
            continue
        out.append((m.lastgroup, m.group(m.lastgroup)))
    return out


def text_block(tb):
    """A Java text block as a Rust string literal (incidental indentation stripped, like String.stripIndent)."""
    body = tb[3:-3]
    body = body[body.index('\n') + 1:]
    lines = body.split('\n')
    # the closing delimiter's line counts for the indentation (it is the last line)
    sig = [l for l in lines[:-1] if l.strip()] + [lines[-1]]
    ind = min(len(l) - len(l.lstrip()) for l in sig) if sig else 0
    out = [l[ind:].rstrip() for l in lines]
    text = '\n'.join(out)
    return '"' + text.replace('\\', '\\\\').replace('"', '\\"').replace('\n', '\\n') + '"'


def java_text(toks):
    s = ''
    for k, v in toks:
        if s and (s[-1].isalnum() or s[-1] in '_"') and (v[0].isalnum() or v[0] in '_"'):
            s += ' '
        s += v
    return s


# ---------------------------------------------------------------- classes and fields

_class_cache = {}


def java_class(name):
    """(path, superclass name, [field names declared]) of a Java class by simple name."""
    if name in _class_cache:
        return _class_cache[name]
    path = block2rs.java_file_of(name)
    if path is None:
        _class_cache[name] = None
        return None
    src = open(path, encoding='utf-8').read()
    m = re.search(r'class ' + name + r'(?:<[^>]*>)?\s+extends\s+(\w+)', src)
    parent = m.group(1) if m else None
    _class_cache[name] = (path, parent)
    return _class_cache[name]


def class_chain(name):
    out = []
    c = name
    while c:
        out.append(c)
        info = java_class(c)
        if not info:
            break
        c = info[1]
    return out


KINDS = None


def kinds():
    global KINDS
    if KINDS is None:
        KINDS = block2rs.field_kinds()
    return KINDS


_fields_cache = {}


def rust_fields(cls):
    """{rust field name: (Cell|RefCell, type)} of a Rust class and its superclasses (from the Rust sources)."""
    if cls in _fields_cache:
        return _fields_cache[cls]
    out = {}
    for c in class_chain(cls):
        info = java_class(c)
        if not info:
            continue
        rp = block2rs.rust_path(info[0])
        if not os.path.exists(rp):
            continue
        src = open(rp).read()
        m = re.search(r'pub struct ' + c + r'\s*\{(.*?)\n\}', src, re.S)
        if not m:
            continue
        for fm in re.finditer(r'pub (\w+): (Cell|RefCell)<([^\n]*)>,', m.group(1)):
            out.setdefault(fm.group(1), (fm.group(2), fm.group(3)))
    # content base parts
    for p in ('ctype/unlockable_content.rs', 'ctype/mappable_content.rs'):
        for fm in re.finditer(r'pub (\w+): (Cell|RefCell)<([^\n]*)>,', open(os.path.join(RUST, p)).read()):
            out.setdefault(fm.group(1), (fm.group(2), fm.group(3)))
    _fields_cache[cls] = out
    return out


def rust_module(cls):
    info = java_class(cls)
    if not info:
        raise Unsupported(f'unknown class {cls}')
    return block2rs.rust_module(info[0])


def constructors(cls):
    """[(fn name, [param types])] of the `pub fn new*` functions returning the leaked object."""
    info = java_class(cls)
    if not info:
        raise Unsupported(f'unknown class {cls}')
    rp = block2rs.rust_path(info[0])
    if not os.path.exists(rp):
        raise Unsupported(f'class {cls} not ported')
    src = open(rp).read()
    out = []
    for m in re.finditer(r'(?:///[^\n]*\n\s*)*pub fn (new\w*)\(([^{]*?)\) -> &\'static ' + cls + r'\b', src):
        if m.group(1).startswith('new_part'):
            continue
        ps = [p.split(':', 1)[1].strip() for p in split_params(m.group(2))]
        varargs = '...' in m.group(0).split('pub fn')[0]
        out.append((m.group(1), ps, varargs))
    return out


_methods_cache = {}


def _parse_methods(src, out, module=''):
    impls = [(im.start(), im.group(1)) for im in re.finditer(r'(?m)^impl(?:<[^>]*>)? (dyn \w+|[^{\n]+?) \{', src)]
    for m in re.finditer(r'((?:[ ]*///[^\n]*\n)+)(?:[ ]*#\[[^\n]*\n)*[ ]*pub fn (\w+)(?:<[^>]*>)?\(&(?:\'static )?(?:mut )?self(?:, ([^{]*?))?\)(?: -> ([^{]+?))?\s*(?:where[^{]*)?\{', src):
        docs = m.group(1)
        sig = re.findall(r'`(\w+)\(([^)`]*)\)`', docs)
        if not sig:
            continue
        jname, jparams = sig[-1]
        jps = [x.strip() for x in jparams.split(',') if x.strip()]
        varargs = bool(jps and '...' in jps[-1])
        rps = [x.split(':', 1)[1].strip() for x in split_params(m.group(3) or '')]
        enclosing = [h for pos, h in impls if pos < m.start()]
        fn = m.group(2)
        if enclosing and enclosing[-1].startswith('dyn '):
            # a method of `impl dyn Trait`: called on the trait object
            fn = f'@{module}::{enclosing[-1][4:]}@{fn}'
        out.setdefault((jname, len(jps)), []).append((fn, rps, varargs, [j.rsplit(' ', 1)[0] for j in jps], (m.group(4) or '').strip()))


def split_params(s):
    out, cur, depth = [], '', 0
    for ch in s:
        if ch in '<([':
            depth += 1
        elif ch in '>)]':
            depth -= 1
        if ch == ',' and depth == 0:
            out.append(cur)
            cur = ''
        else:
            cur += ch
    if cur.strip():
        out.append(cur)
    return [x for x in out if ':' in x]


def rust_methods(cls):
    """{(java name, n params): [(rust fn, [rust param types], varargs, [java param types], return type)]} of the
    `&self` methods of a class and its superclasses, from the Java signature in their doc comments (nearest class
    first)."""
    if cls in _methods_cache:
        return _methods_cache[cls]
    out = {}
    for c in class_chain(cls):
        info = java_class(c)
        if not info:
            continue
        rp = block2rs.rust_path(info[0])
        if not os.path.exists(rp):
            continue
        _parse_methods(open(rp).read(), out, block2rs.rust_module(info[0]))
    _methods_cache[cls] = out
    return out


ARG_FIT = {
    'float': ('float', 'int'), 'int': ('int',), 'boolean': ('bool',), 'String': ('str', 'string'),
}


def pick_overload(cands, args):
    def score(c):
        sc = 0
        for a, jt in zip(args, c[3]):
            jt = jt.replace('...', '').replace('final ', '').strip()
            if jt in ARG_FIT:
                if a.ty in ARG_FIT[jt]:
                    sc += 3 if a.ty == ARG_FIT[jt][0] else 1
                else:
                    sc -= 5
            elif jt == 'BuildVisibility':
                sc += 3 if 'BuildVisibility' in a.code else -5
            elif jt.startswith('ItemStack'):
                sc += 3 if a.ty == 'stacks' else -5
            elif jt.startswith('LiquidStack'):
                sc += 3 if a.ty == 'lstacks' else (1 if a.ty == 'obj:LiquidStack' else -5)
            elif a.ty in ('float', 'int', 'bool'):
                sc -= 5
        return sc
    return max(cands, key=score)


def ret_type(rt):
    """The expression type of a Rust return type."""
    m = re.fullmatch(r"&'static (?:dyn )?(?:[\w:]+::)?(\w+)", rt)
    if m:
        n = m.group(1)
        if n.endswith('T') and java_class(n[:-1]):
            n = n[:-1]
        return 'obj:' + n
    return 'other'


FAMILY_DYN = {
    'DrawBlock': "&'static dyn crate::world::draw::draw_block::DrawBlockT",
    'DrawPart': "&'static dyn crate::entities::part::draw_part::DrawPartT",
    'Effect': "&'static dyn crate::entities::effect_class::EffectT",
    'Block': "&'static dyn crate::world::block::BlockT",
    'BulletType': "&'static dyn crate::entities::bullet::bullet_type::BulletTypeT",
    'Weapon': "&'static dyn crate::type_::weapon::WeaponT",
    'Ability': "&'static dyn crate::entities::abilities::ability::AbilityT",
    'UnitType': "&'static dyn crate::type_::unit_type::UnitTypeT",
    'ShootPattern': "&'static dyn crate::entities::pattern::shoot_pattern::ShootPatternT",
}


def family_cast(a):
    """An object as the trait object of its family (elements of a Vec of mixed classes)."""
    if a.ty.startswith('obj:'):
        fam = block2rs.family_of(a.ty[4:]) or ('ShootPattern' if a.ty[4:].startswith('Shoot') else None)
        if fam in FAMILY_DYN:
            return f'{a.code} as {FAMILY_DYN[fam]}'
    return a.code


def convert_arg(a, t):
    if t == 'f32':
        return as_float(a).code
    if t.startswith("&'static dyn ") and a.ty.startswith('obj:'):
        fc = family_cast(a)
        return fc if fc != a.code else f'{a.code} as {t}'
    if t.startswith('&') and not t.startswith("&'static") and a.ty in ('obj:Attribute',):
        return a.code
    if t.startswith('Option<') and a.ty != 'null' and not a.ty.startswith('opt:'):
        if a.code.endswith('()') and a.ty in ('status', 'item', 'liquid', 'bullet', 'unit', 'block'):
            return a.code[:-2] + '_opt()'
        return f'Some({a.code})'
    if t == '&str' and a.ty == 'string':
        return f'&{a.code}'
    return a.code


def call_method(var, cls, name, args, ctx):
    ms = rust_methods(cls)
    if name == 'setAmmoParts':
        m = next(iter(ms.get(('setAmmoParts', 1), [])), None)
        if m:
            pairs = []
            for i in range(0, len(args), 2):
                pairs.append(f'({args[i].code} as &\'static dyn crate::ctype::unlockable_content::UnlockableT, {args[i + 1].code})')
            return Expr(f'{var}.{m[0]}(vec![' + ', '.join(pairs) + '])', 'unit')
    if name == 'ammo':
        m = next(iter(ms.get(('ammo', 1), [])), None)
        if m and m[2]:
            pairs = []
            for i in range(0, len(args), 2):
                pairs.append(f'({args[i].code}, {args[i + 1].code} as &\'static dyn crate::entities::bullet::bullet_type::BulletTypeT)')
            return Expr(f'{var}.{m[0]}(vec![' + ', '.join(pairs) + '])', 'unit')
    cands = list(ms.get((name, len(args)), []))
    # varargs: any number of trailing arguments
    for (jn, n), lst in ms.items():
        if jn == name:
            for c in lst:
                if c[2] and len(args) >= n - 1 and c not in cands:
                    cands.append(c)
    if not cands:
        return None
    fn, rps, varargs, jps, rt = pick_overload(cands, args) if len(cands) > 1 else cands[0]
    if varargs:
        n = len(rps)
        fixed = [convert_arg(a, t) for a, t in zip(args[:n - 1], rps)]
        rest = args[n - 1:]
        if len(rest) == 1 and (rest[0].ty in ('stacks', 'lstacks') or rest[0].ty.startswith('array:')):
            fixed.append(rest[0].code)
        else:
            elem = re.fullmatch(r'Vec<(.*)>', rps[-1])
            et = elem.group(1) if elem else ''
            fixed.append('vec![' + ', '.join(convert_arg(a, et) for a in rest) + ']')
        codes = fixed
    else:
        codes = [convert_arg(a, t) for a, t in zip(args, rps)]
    if fn.startswith('@'):
        _, trait, fname = fn.split('@')
        return Expr(f'({var} as &\'static dyn {trait}).{fname}({", ".join(codes)})', ret_type(rt))
    return Expr(f'{var}.{fn}({", ".join(codes)})', ret_type(rt))


def implicit_call(name, args, ctx):
    """`name(args)` inside an initializer: a method of the innermost object that has it, or a static import."""
    if name == 'with':
        pairs = []
        for i in range(0, len(args), 2):
            amount = args[i + 1].code if args[i + 1].ty == 'int' else f'({args[i + 1].code}) as i32'
            pairs.append(f'crate::type_::item_stack::ItemStack::new({args[i].code}, {amount})')
        return Expr('vec![' + ', '.join(pairs) + ']', 'stacks')
    for var, cls in reversed(ctx.scopes):
        e = call_method(var, cls, name, args, ctx)
        if e is not None:
            return e
    raise Unsupported(f'method {name}/{len(args)}')


# ---------------------------------------------------------------- expressions

HOLDERS = {
    'Fx': ('crate::content::fx::Fx', 'effect'),
    'Sounds': ('crate::gen_::Sounds', 'sound'),
    'StatusEffects': ('crate::content::status_effects::StatusEffects', 'status'),
    'Items': ('crate::content::items::Items', 'item'),
    'Liquids': ('crate::content::liquids::Liquids', 'liquid'),
    'Bullets': ('crate::content::bullets::Bullets', 'bullet'),
    'UnitTypes': ('crate::content::unit_types::UnitTypes', 'unit'),
    'Blocks': ('crate::content::blocks::Blocks', 'block'),
    'Weathers': ('crate::content::weathers::Weathers', 'weather'),
}


class Ctx:
    def __init__(self, holder):
        self.holder = holder
        self.out = []
        self.n = 0
        self.scopes = []  # [(rust var, java class)]
        self.locals = {}  # java name -> (rust name, kind)
        self.indent = '        '
        self.notes = []  # members of anonymous classes (overridden methods): not translated
        self.local_depth = {}  # local name -> number of enclosing objects at its declaration
        self.statics = set()

    def tmp(self, base):
        self.n += 1
        return f'{snake(base)}{self.n}'

    def emit(self, line):
        self.out.append(self.indent + line)


def anon_members(inner):
    """The initializer blocks of an anonymous class body (concatenated) and the text of its other members."""
    body, members = [], []
    i = 0
    while i < len(inner):
        if inner[i][1] == '{':
            depth = 0
            j = i
            while True:
                if inner[j][1] == '{':
                    depth += 1
                elif inner[j][1] == '}':
                    depth -= 1
                    if depth == 0:
                        break
                j += 1
            body += inner[i + 1:j]
            i = j + 1
            continue
        # a member: a field (up to ';') or a method (up to the end of its body)
        j = i
        depth = 0
        while j < len(inner):
            v = inner[j][1]
            if v == ';' and depth == 0:
                break
            if v in ('(', '['):
                depth += 1
            elif v in (')', ']'):
                depth -= 1
            elif v == '{' and depth == 0:
                d = 0
                while True:
                    if inner[j][1] == '{':
                        d += 1
                    elif inner[j][1] == '}':
                        d -= 1
                        if d == 0:
                            break
                    j += 1
                break
            j += 1
        members.append(java_text(inner[i:j + 1]))
        i = j + 1
    return body, members


class Expr:
    def __init__(self, code, ty):
        self.code = code
        self.ty = ty  # 'int', 'float', 'bool', 'str', 'obj:<Class>', 'effect', 'sound', 'status', 'item', 'liquid', 'color', 'interp', 'other'


class Parser:
    def __init__(self, toks, ctx):
        self.t = toks
        self.i = 0
        self.ctx = ctx

    def peek(self, k=0):
        return self.t[self.i + k] if self.i + k < len(self.t) else (None, None)

    def next(self):
        tok = self.t[self.i]
        self.i += 1
        return tok

    def expect(self, v):
        tok = self.next()
        if tok[1] != v:
            raise Unsupported(f'expected {v} got {tok[1]}')
        return tok

    def at(self, v):
        return self.peek()[1] == v

    # precedence climbing
    BIN = [('||',), ('&&',), ('|',), ('^',), ('&',), ('==', '!='), ('<', '>', '<=', '>='), ('<<', '>>', '>>>'), ('+', '-'), ('*', '/', '%')]

    def expr(self):
        e = self.binary(0)
        if self.at('?'):
            self.next()
            a = self.expr()
            self.expect(':')
            b = self.expr()
            return Expr(f'if {e.code} {{ {a.code} }} else {{ {b.code} }}', a.ty)
        return e

    def binary(self, lvl):
        if lvl == len(self.BIN):
            return self.unary()
        left = self.binary(lvl + 1)
        while self.peek()[0] == 'op' and self.peek()[1] in self.BIN[lvl]:
            op = self.next()[1]
            right = self.binary(lvl + 1)
            left = combine(left, op, right)
        return left

    def unary(self):
        k, v = self.peek()
        if v == '-':
            self.next()
            e = self.unary()
            return Expr(f'-{e.code}', e.ty)
        if v == '!':
            self.next()
            e = self.unary()
            return Expr(f'!{e.code}', 'bool')
        if v == '(':
            # cast?
            k1, v1 = self.peek(1)
            k2, v2 = self.peek(2)
            if k1 == 'id' and v1 in ('int', 'float', 'short', 'byte', 'long', 'double') and v2 == ')':
                self.i += 3
                e = self.unary()
                rt = {'int': 'i32', 'float': 'f32', 'short': 'i16', 'byte': 'i8', 'long': 'i64', 'double': 'f64'}[v1]
                return Expr(f'({e.code} as {rt})', 'int' if v1 in ('int', 'short', 'byte', 'long') else 'float')
        return self.postfix()

    def postfix(self):
        e = self.primary()
        while True:
            if self.at('.'):
                self.next()
                k, name = self.next()
                if self.at('('):
                    args = self.args()
                    e = method_call(e, name, args, self.ctx)
                else:
                    e = field_access(e, name, self.ctx)
            elif self.at('++') or self.at('--'):
                op = self.next()[1]
                if e.ty not in ('int', 'float') or not re.fullmatch(r'[a-z_][a-z0-9_]*', e.code):
                    raise Unsupported('postfix on non-local')
                one = '1' if e.ty == 'int' else '1.0'
                sign = '+' if op == '++' else '-'
                e = Expr(f'{{ let t = {e.code}; {e.code} {sign}= {one}; t }}', e.ty)
            elif self.at('['):
                self.next()
                idx = self.expr()
                self.expect(']')
                e = Expr(f'{e.code}[{idx.code} as usize]', 'other')
            else:
                return e

    def args(self):
        self.expect('(')
        out = []
        if self.at(')'):
            self.next()
            return out
        while True:
            out.append(self.expr())
            if self.at(','):
                self.next()
                continue
            self.expect(')')
            return out

    def primary(self):
        k, v = self.next()
        if k == 'num':
            return number(v)
        if k == 'str':
            return Expr(v, 'str')
        if k == 'chr':
            raise Unsupported('char literal')
        if v == '(':
            e = self.expr()
            self.expect(')')
            return Expr(f'({e.code})', e.ty)
        if v in ('true', 'false'):
            return Expr(v, 'bool')
        if v == 'null':
            return Expr('None', 'null')
        if v == 'new':
            return self.new_expr()
        if v == 'this':
            if not self.ctx.scopes:
                raise Unsupported('this')
            var, cls = self.ctx.scopes[-1]
            return Expr(var, f'obj:{cls}')
        if k == 'id':
            if self.at('->'):
                self.next()
                saved = dict(self.ctx.locals)
                saved_lp = getattr(self.ctx, 'lambda_param', None)
                self.ctx.locals[v] = (snake(v), 'float')
                self.ctx.local_depth[v] = len(self.ctx.scopes)
                self.ctx.lambda_param = snake(v)
                self.ctx.lambda_fields = False
                try:
                    body = self.expr()
                finally:
                    self.ctx.locals = saved
                    self.ctx.lambda_param = saved_lp
                if self.ctx.lambda_fields:
                    return Expr(f'crate::entities::part::draw_part::PartProgress::of(move |{snake(v)}: &crate::entities::part::draw_part::PartParams| {as_float(body).code})', 'progress')
                # a float -> float lambda: an Interp
                return Expr(f'Box::leak(Box::new(arc_core::math::interp::InterpFn(|{snake(v)}: f32| {as_float(body).code}))) as &\'static dyn arc_core::math::interp::Interp', 'interp')
            if self.at('(') and not v[0].isupper():
                args = self.args()
                return implicit_call(v, args, self.ctx)
            return name_ref(v, self)
        raise Unsupported(f'primary {v}')

    def new_expr(self):
        k, cls = self.next()
        if k != 'id':
            raise Unsupported('new')
        while self.at('.'):
            self.next()
            cls = self.next()[1]
        if self.at('['):
            return self.new_array(cls)
        if self.at('<'):
            # generics: new Seq<>()
            depth = 0
            while True:
                t = self.next()[1]
                if t == '<':
                    depth += 1
                elif t == '>':
                    depth -= 1
                    if depth == 0:
                        break
                elif t == '>>':
                    depth -= 2
                    if depth <= 0:
                        break
        args = self.args()
        body = None
        if self.at('{'):
            # anonymous class: {{ ... }} = an initializer block in a class body
            start = self.i
            depth = 0
            while True:
                t = self.next()[1]
                if t == '{':
                    depth += 1
                elif t == '}':
                    depth -= 1
                    if depth == 0:
                        break
            inner = self.t[start + 1:self.i - 1]
            body, members = anon_members(inner)
            for m in members:
                self.ctx.notes.append(m)
        return construct(cls, args, body, self.ctx)

    def new_array(self, elem):
        self.expect('[')
        if not self.at(']'):
            raise Unsupported('sized array')
        self.next()
        while self.at('['):
            raise Unsupported('2d array')
        self.expect('{')
        items = []
        while not self.at('}'):
            items.append(self.expr())
            if self.at(','):
                self.next()
        self.next()
        ty = {'float': 'float', 'int': 'int'}.get(elem, 'other')
        codes = [as_float(x).code if elem == 'float' else x.code for x in items]
        return Expr('vec![' + ', '.join(codes) + ']', f'array:{elem}')


def number(v):
    v = v.replace('_', '')
    if re.fullmatch(r'0[xX][0-9a-fA-F]+[lL]?', v):
        return Expr(v.rstrip('lL'), 'int')
    if v[-1] in 'lL':
        return Expr(v[:-1], 'int')
    if v[-1] in 'fFdD' or '.' in v or 'e' in v.lower():
        body = v.rstrip('fFdD')
        if body.startswith('.'):
            body = '0' + body
        if body.endswith('.'):
            body += '0'
        if '.' not in body and 'e' not in body.lower():
            body += '.0'
        return Expr(body, 'float')
    return Expr(v, 'int')


def as_float(e):
    if e.ty == 'float':
        return e
    if e.ty == 'int':
        if re.fullmatch(r'-?\d+', e.code):
            return Expr(e.code + '.0', 'float')
        return Expr(f'({e.code}) as f32', 'float')
    return e


def combine(a, op, b):
    if op in ('&&', '||'):
        return Expr(f'{a.code} {op} {b.code}', 'bool')
    if op in ('==', '!=', '<', '>', '<=', '>='):
        if a.ty == 'float' or b.ty == 'float':
            a, b = as_float(a), as_float(b)
        return Expr(f'{a.code} {op} {b.code}', 'bool')
    if a.ty in ('int', 'float') and b.ty in ('int', 'float'):
        if a.ty == 'float' or b.ty == 'float':
            return Expr(f'{as_float(a).code} {op} {as_float(b).code}', 'float')
        if op == '/':
            return Expr(f'({a.code} / {b.code})', 'int')
        return Expr(f'{a.code} {op} {b.code}', 'int')
    if op == '+' and (a.ty == 'str' or b.ty == 'str'):
        return Expr(f'format!("{{}}{{}}", {a.code}, {b.code})', 'string')
    raise Unsupported(f'binary {op} on {a.ty}/{b.ty}')


STATIC_CONSTS = {
    ('Mathf', 'PI'): ('arc_core::math::mathf::PI', 'float'),
    ('Mathf', 'PI2'): ('arc_core::math::mathf::PI2', 'float'),
    ('Mathf', 'pi'): ('arc_core::math::mathf::PI', 'float'),
    ('Float', 'MAX_VALUE'): ('f32::MAX', 'float'),
    ('Float', 'POSITIVE_INFINITY'): ('f32::INFINITY', 'float'),
    ('Integer', 'MAX_VALUE'): ('i32::MAX', 'int'),
    ('Vars', 'tilesize'): ('(crate::vars::Vars::tilesize as f32)', 'float'),
    ('Vars', 'itemSize'): ('crate::vars::Vars::itemSize', 'float'),
    ('Time', 'toMinutes'): ('arc_core::util::time::toMinutes', 'float'),
    ('Time', 'toSeconds'): ('arc_core::util::time::toSeconds', 'float'),
    ('Time', 'toHours'): ('arc_core::util::time::toHours', 'float'),
    ('Mathf', 'signs'): ('arc_core::math::mathf::Mathf::signs', 'array:int'),
    ('Mathf', 'zeroOne'): ('arc_core::math::mathf::Mathf::zeroOne', 'array:int'),
}


def name_ref(v, p):
    ctx = p.ctx
    # a qualified static: Holder.name / Class.CONST
    if p.at('.') and p.peek(1)[0] == 'id' and v[0].isupper() and not p.peek(2)[1] == '(':
        name = p.peek(1)[1]
        if v in HOLDERS:
            p.i += 2
            path, kind = HOLDERS[v]
            if kind == 'effect':
                return Expr(f'{path}::{snake(name)}().this()', 'effect')
            if kind == 'sound':
                return Expr(f'{path}::{name}()', 'sound')
            return Expr(f'{path}::{snake(name)}()', kind)
        if (v, name) in STATIC_CONSTS:
            p.i += 2
            c, t = STATIC_CONSTS[(v, name)]
            return Expr(c, t)
        if v == 'Color':
            p.i += 2
            return Expr(f'arc_core::graphics::color::Color::{name}', 'color')
        if v == 'Pal':
            p.i += 2
            return Expr(f'crate::graphics::pal::Pal::{name}', 'color')
        if v == 'Layer':
            p.i += 2
            return Expr(f'crate::graphics::layer::Layer::{name}', 'float')
        if v == 'Interp':
            p.i += 2
            return Expr(f'&arc_core::math::interp::{name}', 'interp')
        if v == 'Env':
            p.i += 2
            return Expr(f'crate::world::meta::env::Env::{name}', 'int')
        if v == 'BlockFlag':
            p.i += 2
            return Expr(f'crate::world::meta::block_flag::BlockFlag::{name}', 'other')
        if v == 'Stat':
            p.i += 2
            return Expr(f'crate::world::meta::stat::Stat::{name}()', 'other')
        if v == 'Category':
            p.i += 2
            return Expr(f'crate::type_::category::Category::{name}', 'category')
        if v == 'BuildVisibility':
            p.i += 2
            return Expr(f'crate::world::meta::build_visibility::BuildVisibility::{name}()', 'other')
        if v == 'BlockGroup':
            p.i += 2
            return Expr(f'crate::world::meta::block_group::BlockGroup::{name}', 'other')
        if v == 'Team':
            p.i += 2
            return Expr(f'crate::game::team::Team::{name}()', 'team')
        if v in ('UnitCommand', 'UnitStance'):
            p.i += 2
            mod = 'unit_command' if v == 'UnitCommand' else 'unit_stance'
            return Expr(f'crate::ai::{mod}::{v}::{snake(name)}()', 'obj:' + v)
        if v == 'Attribute':
            p.i += 2
            return Expr(f'crate::world::meta::attribute::Attribute::{name}()', 'obj:Attribute')
        if v == 'PartProgress':
            p.i += 2
            return Expr(f'crate::entities::part::draw_part::PartProgress::{snake(name)}()', 'progress')
        if v == 'Blending':
            p.i += 2
            return Expr(f'arc_core::graphics::blending::Blending::{name}', 'other')
        if v == 'CacheLayer':
            p.i += 2
            return Expr(f'crate::graphics::cache_layer::CacheLayer::{name}_opt()', 'other')
        raise Unsupported(f'static {v}.{name}')
    if v in ('Mathf', 'Color', 'Pal', 'Tmp', 'Math', 'Core', 'Vars', 'Seq', 'PayloadStack', 'ItemStack', 'LiquidStack', 'Structs', 'Strings', 'EnumSet', 'Interp', 'ObjectSet', 'PartProgress'):
        return Expr(v, f'class:{v}')
    # Java scoping, innermost first: the locals declared in an object's initializer, then its fields; the locals of
    # an enclosing block shadow the fields of the enclosing objects
    local_depth = ctx.local_depth.get(v, 0) if v in ctx.locals else -1
    for i in range(len(ctx.scopes) - 1, -1, -1):
        if local_depth > i:
            break
        var, cls = ctx.scopes[i]
        f = rust_fields(cls).get(snake(v))
        if f:
            return field_value(var, cls, snake(v), f)
    if v in ctx.locals:
        rn, ty = ctx.locals[v]
        if ty in ('progress', 'string', 'stacks', 'lstacks'):
            return Expr(f'{rn}.clone()', ty)
        return Expr(rn, ty)
    if v in ctx.statics:
        kind = HOLDERS.get(ctx.holder, ('', 'other'))[1]
        return Expr(f'{ctx.holder}::{snake(v)}()', kind)
    # static imports of Vars
    if v == 'tilesize':
        return Expr('crate::vars::Vars::tilesize', 'int')
    if v == 'tilePayload':
        return Expr('crate::vars::Vars::tilePayload', 'float')
    if v[0].isupper():
        return Expr(v, f'class:{v}')
    raise Unsupported(f'name {v}')


def type_kind(rty):
    t = rty
    if t in ('f32', 'f64'):
        return 'float'
    if t in ('i32', 'i16', 'i8', 'i64'):
        return 'int'
    if t == 'bool':
        return 'bool'
    if t == 'Color':
        return 'color'
    if 'EffectT' in t:
        return 'effect'
    if 'Sound' in t:
        return 'sound'
    if 'StatusEffect' in t:
        return 'status'
    if 'Interp' in t:
        return 'interp'
    if 'LiquidT' in t:
        return 'liquid'
    if 'Item>' in t or t.endswith('Item'):
        return 'item'
    if 'BulletTypeT' in t:
        return 'bullet'
    if 'ShootPatternT' in t:
        return 'pattern'
    if t == 'String' or t == 'Option<String>':
        return 'string'
    return 'other'


def field_value(var, cls, rname, f):
    cell, rty = f
    if cell == 'Cell':
        kind = type_kind(rty)
        if kind == 'pattern':
            return Expr(f'{var}.{rname}.get()', 'obj:ShootPattern')
        return Expr(f'{var}.{rname}.get()', kind if not rty.startswith('Option') else 'opt:' + kind)
    return Expr(f'{var}.{rname}.borrow()', 'ref:' + rty)


OPT_CLASS = {'bullet': 'BulletType', 'unit': 'UnitType', 'status': 'StatusEffect', 'item': 'Item', 'liquid': 'Liquid'}


CONTENT_KIND_CLASS = {'block': 'Block', 'liquid': 'Liquid', 'item': 'Item', 'unit': 'UnitType', 'status': 'StatusEffect', 'bullet': 'BulletType'}


def field_access(e, name, ctx):
    if e.ty in CONTENT_KIND_CLASS:
        f = rust_fields(CONTENT_KIND_CLASS[e.ty]).get(snake(name))
        if f:
            v = field_value(e.code, CONTENT_KIND_CLASS[e.ty], snake(name), f)
            if f[1].startswith('Vec<crate::type_::item_stack::ItemStack>') or f[1] == 'Vec<ItemStack>':
                return Expr(f'{v.code}.clone()', 'stacks')
            return v
    if e.ty.startswith('opt:') and e.ty[4:] in OPT_CLASS:
        e = Expr(f'{e.code}.expect("NullPointerException")', 'obj:' + OPT_CLASS[e.ty[4:]])
    if e.ty == 'obj:ShootPattern':
        f = {'shots': ('Cell', 'i32'), 'firstShotDelay': ('Cell', 'f32'), 'shotDelay': ('Cell', 'f32')}.get(name)
        if f:
            return field_value(e.code, 'ShootPattern', snake(name), f)
    if e.ty.startswith('class:'):
        raise Unsupported(f'static {e.code}.{name}')
    if e.ty.startswith('obj:'):
        cls = e.ty[4:]
        f = rust_fields(cls).get(snake(name))
        if not f:
            raise Unsupported(f'field {cls}.{name}')
        return field_value(e.code, cls, snake(name), f)
    if e.ty == 'partparams' or (e.ty == 'float' and e.code == getattr(ctx, 'lambda_param', None)):
        ctx.lambda_fields = True
        return Expr(f'{e.code}.{snake(name)}', 'float' if name not in ('sideOverride', 'sideMultiplier') else 'int')
    if e.ty == 'effect' and name == 'lifetime':
        return Expr(f'{e.code}.lifetime.get()', 'float')
    if e.ty == 'color' and name in ('r', 'g', 'b', 'a'):
        return Expr(f'{e.code}.{name}', 'float')
    raise Unsupported(f'access .{name} on {e.ty}')


def method_call(e, name, args, ctx):
    if e.ty == 'class:Color' and name == 'valueOf' and len(args) == 1:
        return Expr(f'arc_core::graphics::color::Color::value_of({args[0].code})', 'color')
    if e.ty == 'color' and name == 'cpy' and not args:
        return Expr(e.code, 'color')
    if e.ty == 'color' and name == 'a' and len(args) == 1:
        return Expr(f'{{ let mut c = {e.code}; c.set_a({as_float(args[0]).code}); c }}', 'color')
    if e.ty == 'color' and name == 'add' and len(args) == 3:
        return Expr(f'{{ let mut c = {e.code}; c.add_rgb({", ".join(as_float(a).code for a in args)}); c }}', 'color')
    if e.ty == 'color' and name == 'add' and len(args) == 4:
        return Expr(f'{{ let mut c = {e.code}; c.add_rgba({", ".join(as_float(a).code for a in args)}); c }}', 'color')
    if e.ty == 'effect' and name == 'wrap' and len(args) == 1:
        return Expr(f'crate::entities::effect::wrap_effect::WrapEffect::new_effect_color({e.code}, {args[0].code}) as &\'static dyn crate::entities::effect_class::EffectT', 'effect')
    if e.ty == 'effect' and name == 'wrap' and len(args) == 2:
        return Expr(f'crate::entities::effect::wrap_effect::WrapEffect::new_effect_color_rotation({e.code}, {args[0].code}, {as_float(args[1]).code}) as &\'static dyn crate::entities::effect_class::EffectT', 'effect')
    if e.ty == 'color' and name == 'mul' and len(args) == 1:
        return Expr(f'{{ let mut c = {e.code}; c.mul_f({as_float(args[0]).code}); c }}', 'color')
    if e.ty == 'color' and name == 'lerp' and len(args) == 2:
        return Expr(f'{{ let mut c = {e.code}; c.lerp(&{args[0].code}, {as_float(args[1]).code}); c }}', 'color')
    if e.ty == 'class:Mathf' and name in ('sin', 'absin', 'cos') and len(args) == 2:
        return Expr(f'arc_core::math::mathf::Mathf::{name}_time({as_float(args[0]).code}, {as_float(args[1]).code})', 'float')
    if e.ty == 'class:Mathf' and name == 'lerp' and len(args) == 3:
        return Expr(f'arc_core::math::mathf::Mathf::lerp({", ".join(as_float(a).code for a in args)})', 'float')
    if e.ty == 'class:Mathf' and name == 'clamp' and len(args) == 3:
        return Expr(f'arc_core::math::mathf::Mathf::clamp({", ".join(as_float(a).code for a in args)})', 'float')
    if e.ty == 'class:Math' and name in ('max', 'min') and len(args) == 2:
        if args[0].ty == 'float' or args[1].ty == 'float':
            return Expr(f'arc_core::math::mathf::java_f{name}({as_float(args[0]).code}, {as_float(args[1]).code})', 'float')
        return Expr(f'{args[0].code}.{name}({args[1].code})', 'int')
    if e.ty == 'class:Mathf' and name == 'sqr' and len(args) == 1:
        a = args[0]
        return Expr(f'({a.code} * {a.code})', a.ty)
    if e.ty == 'class:ObjectSet' and name == 'with':
        adds = ''.join(f' s.add({a.code});' for a in args)
        return Expr(f'{{ let mut s = arc_core::struct_::object_set::ObjectSet::new();{adds} s }}', 'set')
    if e.ty == 'class:Mathf' and name in ('sqrt',) and len(args) == 1:
        return Expr(f'arc_core::math::mathf::Mathf::sqrt({as_float(args[0]).code})', 'float')
    if e.ty == 'class:ItemStack' and name == 'with':
        pairs = []
        for i in range(0, len(args), 2):
            pairs.append(f'crate::type_::item_stack::ItemStack::new({args[i].code}, {args[i + 1].code})')
        return Expr('vec![' + ', '.join(pairs) + ']', 'stacks')
    if e.ty == 'class:Interp' and name in ('pow', 'exp'):
        raise Unsupported('Interp instance')
    raise Unsupported(f'call {name} on {e.ty}')


SPECIAL_NEW = {
    'ItemStack': lambda a: Expr(f'crate::type_::item_stack::ItemStack::new({a[0].code}, {a[1].code})', 'obj:ItemStack'),
    'LiquidStack': lambda a: Expr(f'crate::type_::liquid_stack::LiquidStack::new({a[0].code}, {as_float(a[1]).code})', 'obj:LiquidStack'),
    'UnitPlan': lambda a: Expr(f'crate::world::blocks::units::unit_factory::UnitPlan::new({a[0].code}, {as_float(a[1]).code}, {a[2].code})', 'obj:UnitPlan'),
    'Color': lambda a: Expr(f'arc_core::graphics::color::Color::rgbaf({", ".join(as_float(x).code for x in a)})', 'color') if len(a) == 4 else
             Expr(f'arc_core::graphics::color::Color::rgbf({", ".join(as_float(x).code for x in a)})', 'color') if len(a) == 3 else
             Expr(a[0].code, 'color') if a[0].ty == 'color' else Expr(f'arc_core::graphics::color::Color::from_rgba8888({a[0].code})', 'color'),
    'PartMove': lambda a: Expr(f'crate::entities::part::draw_part::PartMove::new_rot({a[0].code}, {", ".join(as_float(x).code for x in a[1:])})', 'obj:PartMove') if len(a) == 4 else
                Expr(f'crate::entities::part::draw_part::PartMove::new_full({a[0].code}, {", ".join(as_float(x).code for x in a[1:])})', 'obj:PartMove'),
    'AssemblerUnitPlan': lambda a: Expr(f'crate::world::blocks::units::unit_assembler::AssemblerUnitPlan::new({a[0].code}, {as_float(a[1]).code}, {a[2].code})', 'obj:AssemblerUnitPlan'),
    'Vec2': lambda a: Expr(f'arc_core::math::geom::vec2::Vec2::new({as_float(a[0]).code}, {as_float(a[1]).code})', 'other'),
}


def construct(cls, args, body, ctx):
    if cls in SPECIAL_NEW and body is None:
        return SPECIAL_NEW[cls](args)
    if cls.startswith('Consume') and body is None:
        # consumers: `new` builds the struct, leaked like every consumer
        info = java_class(cls)
        src = open(block2rs.rust_path(info[0])).read()
        for m in re.finditer(r'pub fn (new\w*)\(([^{]*?)\) -> ' + cls + r'\b', src):
            ps = [p.split(':', 1)[1].strip() for p in split_params(m.group(2))]
            if len(ps) == len(args):
                codes = [convert_arg(a, t) for a, t in zip(args, ps)]
                return Expr(f'crate::world::consumers::consume::leak({rust_module(cls)}::{cls}::{m.group(1)}({", ".join(codes)}))', f'obj:{cls}')
    ctors = constructors(cls)
    cands = [c for c in ctors if len(c[1]) == len(args) and not (c[2] and not (args and args[-1].ty.startswith('array:')))]
    if not cands:
        # varargs constructor: the last parameter is a Vec
        va = [c for c in ctors if c[1] and c[1][-1].startswith('Vec<') and len(args) >= len(c[1]) - 1]
        if va:
            fn, ptypes, _ = va[0]
            n = len(ptypes)
            codes = [convert_arg(a, t) for a, t in zip(args[:n - 1], ptypes)]
            rest = args[n - 1:]
            et = re.fullmatch(r'Vec<(.*)>', ptypes[-1]).group(1)
            if len(rest) == 1 and rest[0].ty.startswith('array:'):
                codes.append(rest[0].code)
            else:
                codes.append('vec![' + ', '.join(convert_arg(a, et) for a in rest) + ']')
            var = ctx.tmp(cls)
            ctx.emit(f'let {var} = {rust_module(cls)}::{cls}::{fn}({", ".join(codes)});')
            if body is not None:
                ctx.scopes.append((var, cls))
                try:
                    statements(body, ctx)
                finally:
                    ctx.scopes.pop()
            return Expr(var, f'obj:{cls}')
        raise Unsupported(f'no {cls} constructor with {len(args)} args')
    # prefer by argument kinds
    def score(c):
        sc = 0
        for a, t in zip(args, c[1]):
            if t == 'f32' and a.ty in ('float', 'int'):
                sc += 1
            elif t == 'i32' and a.ty == 'int':
                sc += 2
            elif t == '&str' and a.ty in ('str', 'string'):
                sc += 2
        return sc
    fn, ptypes, _ = max(cands, key=score)
    codes = []
    for a, t in zip(args, ptypes):
        if t == 'f32':
            codes.append(as_float(a).code)
        elif t.startswith('Option<') and a.ty != 'null':
            codes.append(f'Some({a.code})')
        elif t == '&str' and a.ty == 'string':
            codes.append(f'&{a.code}')
        else:
            codes.append(a.code)
    var = ctx.tmp(cls)
    ctx.emit(f'let {var} = {rust_module(cls)}::{cls}::{fn}({", ".join(codes)});')
    if body is not None:
        ctx.scopes.append((var, cls))
        try:
            statements(body, ctx)
        finally:
            ctx.scopes.pop()
    return Expr(var, f'obj:{cls}')


# ---------------------------------------------------------------- statements

def split_stmts(toks):
    out, cur, depth = [], [], 0
    i = 0
    while i < len(toks):
        k, v = toks[i]
        cur.append(toks[i])
        if v in ('(', '{', '['):
            depth += 1
        elif v in (')', '}', ']'):
            depth -= 1
            # a block statement (if/for) ends at its closing brace
            if depth == 0 and v == '}' and cur[0][1] in ('if', 'for', 'while', 'else'):
                if not (i + 1 < len(toks) and toks[i + 1][1] == 'else'):
                    out.append(cur)
                    cur = []
        elif v == ';' and depth == 0:
            out.append(cur[:-1])
            cur = []
        i += 1
    if cur:
        out.append(cur)
    return [s for s in out if s]


def assign_code(target_var, cls, rname, f, value, op='='):
    cell, rty = f
    kind = type_kind(rty)
    opt = rty.startswith('Option<')
    v = value
    if kind == 'float' and op == '=':
        v = as_float(v)
    if op != '=':
        if cell != 'Cell':
            raise Unsupported('compound on RefCell')
        bop = op[0]
        cur = Expr(f'{target_var}.{rname}.get()', kind)
        v = combine(cur, bop, v)
        if kind == 'float':
            v = as_float(v)
        return f'{target_var}.{rname}.set({v.code});'
    code = v.code
    if kind == 'int' and v.ty == 'float':
        raise Unsupported('float to int field')
    if opt and v.ty == 'null':
        code = 'None'
    elif opt and not v.ty.startswith('opt:') and v.ty != 'null':
        if v.ty in ('status', 'item', 'liquid', 'bullet', 'unit', 'block') and v.code.endswith('()'):
            code = v.code[:-2] + '_opt()'
        elif re.fullmatch(r"Option<&'static dyn [\w:]+>", rty) and v.ty.startswith('obj:'):
            code = f'Some({code} as {rty[7:-1]})'
        else:
            code = f'Some({code})'
    elif not opt and v.ty in ('status', 'item', 'liquid', 'bullet', 'unit', 'block') and v.code.endswith('()'):
        pass
    elif not opt and v.ty.startswith('opt:'):
        code = f'{code}.expect("NullPointerException")'
    if kind == 'string':
        code = f'{code}.to_string()' if v.ty == 'str' else code
        if opt and v.ty == 'str':
            code = f'Some({v.code}.to_string())'
    if kind == 'pattern' and v.ty.startswith('obj:'):
        code = v.code
    if cell == 'Cell':
        return f'{target_var}.{rname}.set({code});'
    return f'*{target_var}.{rname}.borrow_mut() = {code};'


def statement(st, ctx):
    p = Parser(st, ctx)
    k, v = st[0]
    if v == 'for':
        return for_statement(st, ctx)
    if v == 'if':
        return if_statement(st, ctx)
    if v in ('while', 'return', 'switch', 'try'):
        raise Unsupported('control flow')
    # local declaration: Type name = expr
    if k == 'id' and len(st) > 2 and st[1][0] == 'id' and st[2][1] == '=' and v[0].isupper() or (k == 'id' and v in ('float', 'int', 'boolean', 'var') and len(st) > 2 and st[2][1] == '='):
        p.i = 1
        while True:
            name = p.next()[1]
            p.expect('=')
            # `float r = range = 130f`: the assignment to the field, then the local
            j = p.i
            if j + 1 < len(st) and st[j][0] == 'id' and st[j + 1][1] == '=':
                statement(st[j:], ctx)
                tvar, tcls, trn, tf = resolve_target(st[j:j + 1], ctx)
                e = field_value(tvar, tcls, trn, tf)
                p.i = len(st)
            else:
                e = p.expr()
            rn = snake(name)
            if v == 'float' or v == 'int':
                e = as_float(e) if v == 'float' else e
                e = Expr(e.code, 'float' if v == 'float' else e.ty)
            ctx.emit(f'let mut {rn} = {e.code};')
            ctx.locals[name] = (rn, e.ty)
            ctx.local_depth[name] = len(ctx.scopes)
            if p.at(','):
                p.next()
                continue
            if p.i != len(st):
                raise Unsupported('declaration trailing')
            return
    # assignment chains: a = b = expr (lhs: name or obj.name)
    eq = None
    depth = 0
    for i, (tk, tv) in enumerate(st):
        if tv in ('(', '[', '{'):
            depth += 1
        elif tv in (')', ']', '}'):
            depth -= 1
        elif depth == 0 and tv in ('=', '+=', '-=', '*=', '/=', '|=', '&=', '^='):
            eq = i
            break
    if eq is not None:
        lhs = st[:eq]
        op = st[eq][1]
        rest = st[eq + 1:]
        # chained: x = y = value
        targets = [lhs]
        while True:
            d = 0
            nxt = None
            for i, (tk, tv) in enumerate(rest):
                if tv in ('(', '[', '{'):
                    d += 1
                elif tv in (')', ']', '}'):
                    d -= 1
                elif d == 0 and tv == '=':
                    nxt = i
                    break
            if nxt is None or op != '=':
                break
            targets.append(rest[:nxt])
            rest = rest[nxt + 1:]
        rp = Parser(rest, ctx)
        value = rp.expr()
        if rp.i != len(rest):
            raise Unsupported('trailing tokens')
        for t in reversed(targets):
            names = [v for k, v in t if k == 'id' and v != 'this']
            if len(names) == 2 and names[1] in ('r', 'g', 'b', 'a') and op == '=':
                var, cls, rname, f = resolve_target(t[:1], ctx)
                if f[0] == 'Cell' and f[1] == 'Color':
                    ctx.emit(f'{{ let mut c = {var}.{rname}.get(); c.{names[1]} = {as_float(value).code}; {var}.{rname}.set(c); }}')
                    continue
            var, cls, rname, f = resolve_target(t, ctx)
            ctx.emit(assign_code(var, cls, rname, f, value, op))
        return
    # method call statements: weapons.add(...), immunities.add(...), x.y.add(...)
    e = p.expr()
    if p.i != len(st):
        raise Unsupported('trailing tokens')
    if re.fullmatch(r'[a-z_][a-z0-9_]*', e.code or ''):
        return  # `new X("name");` kept only for its constructor
    m = re.fullmatch(r'\{ (.*;) ([a-z_][a-z0-9_]*)\.clone\(\) \}', e.code or '')
    if m and e.ty == 'array:obj':
        ctx.emit(m.group(1))
        return
    if e.code:
        ctx.emit(f'{e.code};')


def block_of(toks, i):
    """(tokens inside the block or the single statement starting at i, index after it)"""
    if toks[i][1] == '{':
        depth = 0
        j = i
        while True:
            if toks[j][1] == '{':
                depth += 1
            elif toks[j][1] == '}':
                depth -= 1
                if depth == 0:
                    return toks[i + 1:j], j + 1
            j += 1
    return toks[i:], len(toks)


def paren_of(toks, i):
    depth = 0
    j = i
    while True:
        if toks[j][1] == '(':
            depth += 1
        elif toks[j][1] == ')':
            depth -= 1
            if depth == 0:
                return toks[i + 1:j], j + 1
        j += 1


def sub_block(body, ctx, locals_add):
    saved = dict(ctx.locals)
    ctx.locals.update(locals_add)
    for k in locals_add:
        ctx.local_depth[k] = len(ctx.scopes)
    ctx.indent += '    '
    try:
        statements(body, ctx)
    finally:
        ctx.indent = ctx.indent[:-4]
        ctx.locals = saved


def for_statement(st, ctx):
    head, j = paren_of(st, 1)
    body, k = block_of(st, j)
    if k != len(st):
        raise Unsupported('for trailing')
    hv = [v for _, v in head]
    if ':' in hv:
        c = hv.index(':')
        name = hv[c - 1]
        ty = hv[c - 2]
        p = Parser(head[c + 1:], ctx)
        arr = p.expr()
        rn = snake(name)
        kind = {'float': 'float', 'int': 'int'}.get(ty, 'other')
        code = arr.code
        if code.startswith('vec!['):
            code = '[' + code[5:]
        if kind == 'float' and arr.ty == 'array:int':
            code = f'{code}.map(|v| v as f32)'
        ctx.emit(f'for {rn} in {code} {{')
        sub_block(body, ctx, {name: (rn, kind)})
        ctx.emit('}')
        return
    # for(int i = a; i < b; i++)
    parts = []
    cur = []
    for t in head:
        if t[1] == ';':
            parts.append(cur)
            cur = []
        else:
            cur.append(t)
    parts.append(cur)
    if len(parts) != 3:
        raise Unsupported('for form')
    init, cond, step = parts
    if not (len(init) >= 4 and init[0][1] == 'int' and init[2][1] == '='):
        raise Unsupported('for init')
    name = init[1][1]
    start = Parser(init[3:], ctx).expr()
    if not (len(cond) >= 3 and cond[0][1] == name and cond[1][1] in ('<', '<=', '>', '>=')):
        raise Unsupported('for cond')
    end = Parser(cond[2:], ctx).expr()
    rn = snake(name)
    if cond[1][1] in ('>', '>='):
        if [v for _, v in step] not in ([name, '--'], ['--', name]):
            raise Unsupported('for step')
        lo = end.code if cond[1][1] == '>=' else f'{end.code} + 1'
        ctx.emit(f'for {rn} in ({lo}..={start.code}).rev() {{')
    else:
        if [v for _, v in step] not in ([name, '++'], ['++', name]):
            raise Unsupported('for step')
        rng = '..=' if cond[1][1] == '<=' else '..'
        ctx.emit(f'for {rn} in {start.code}{rng}{end.code} {{')
    sub_block(body, ctx, {name: (rn, 'int')})
    ctx.emit('}')


def if_statement(st, ctx):
    head, j = paren_of(st, 1)
    cond = Parser(head, ctx).expr()
    body, k = block_of(st, j)
    ctx.emit(f'if {cond.code} {{')
    sub_block(body, ctx, {})
    if k < len(st) and st[k][1] == 'else':
        rest = st[k + 1:]
        if rest and rest[0][1] == 'if':
            ctx.emit('} else {')
            ctx.indent += '    '
            try:
                if_statement(rest, ctx)
            finally:
                ctx.indent = ctx.indent[:-4]
            ctx.emit('}')
            return
        body2, k2 = block_of(st, k + 1)
        ctx.emit('} else {')
        sub_block(body2, ctx, {})
        k = k2
    ctx.emit('}')
    if k != len(st):
        raise Unsupported('if trailing')


def resolve_target(t, ctx):
    """(rust var, class, rust field, (cell, type)) of an assignment target."""
    names = [v for k, v in t if k == 'id' and v != 'this']
    if any(v not in ('.', 'this') and k != 'id' for k, v in t):
        raise Unsupported('target')
    if len(names) == 1:
        name = names[0]
        for var, cls in reversed(ctx.scopes):
            f = rust_fields(cls).get(snake(name))
            if f:
                return var, cls, snake(name), f
        raise Unsupported(f'field {name}')
    if len(names) == 2:
        # obj.field where obj is a field holding an object or a local
        p = Parser([('id', names[0])], ctx)
        o = name_ref(names[0], p)
        if o.ty == 'obj:ShootPattern':
            f = {'shots': ('Cell', 'i32'), 'firstShotDelay': ('Cell', 'f32'), 'shotDelay': ('Cell', 'f32')}.get(names[1])
            if f:
                return o.code, 'ShootPattern', snake(names[1]), f
            raise Unsupported(f'pattern field {names[1]}')
        if o.ty.startswith('obj:'):
            cls = o.ty[4:]
            f = rust_fields(cls).get(snake(names[1]))
            if f:
                return o.code, cls, snake(names[1]), f
        if o.ty == 'opt:bullet':
            raise Unsupported('field of a bullet field')
        raise Unsupported(f'target {names}')
    raise Unsupported(f'target {names}')


def statements(toks, ctx):
    for st in split_stmts(toks):
        save = len(ctx.out)
        save_n = ctx.n
        try:
            statement(st, ctx)
        except Unsupported as e:
            # an untranslatable statement: no partial output (but content created before the failure would be lost:
            # report the statement)
            del ctx.out[save:]
            ctx.n = save_n
            ctx.emit(f'// PORT-INCOMPLETE ({e}): ' + re.sub(r'\s+', ' ', java_text(st)))


# collection adders on the object being initialized
def _add_call(e, name, args, ctx):
    return None


_orig_method_call = method_call


def method_call(e, name, args, ctx):  # noqa: F811
    if e.ty.startswith('obj:') and e.ty[4:] not in ('ItemStack', 'LiquidStack', 'UnitPlan', 'Attribute') and name not in ('copy',):
        r = call_method(e.code, e.ty[4:], name, args, ctx)
        if r is not None:
            return r
    if e.ty == 'progress':
        m = {('delay', 1): 'delay', ('inv', 0): 'inv', ('slope', 0): 'slope', ('clamp', 0): 'clamp', ('add', 1): 'add',
             ('curve', 2): 'curve', ('sustain', 3): 'sustain', ('shorten', 1): 'shorten', ('compress', 2): 'compress',
             ('blend', 2): 'blend', ('mul', 1): 'mul', ('min', 1): 'min', ('sin', 3): 'sin_offset', ('sin', 2): 'sin',
             ('absin', 2): 'absin', ('mod', 1): 'mod_', ('loop', 1): 'loop_'}.get((name, len(args)))
        if name == 'add' and args and args[0].ty == 'progress':
            m = 'add_progress'
        if name == 'mul' and args and args[0].ty == 'progress':
            m = 'mul_progress'
        if name == 'curve' and len(args) == 1:
            m = 'curve_interp'
        if m:
            codes = [a.code if a.ty in ('progress', 'interp') else as_float(a).code for a in args]
            return Expr(f'{e.code}.{m}({", ".join(codes)})', 'progress')
    if e.ty == 'class:PartProgress' and name == 'constant':
        return Expr(f'crate::entities::part::draw_part::PartProgress::constant({as_float(args[0]).code})', 'progress')
    if e.ty == 'class:Color' and name == 'grays':
        return Expr(f'arc_core::graphics::color::Color::grays({as_float(args[0]).code})', 'color')
    if e.ty == 'class:EnumSet' and name == 'of':
        return Expr('arc_core::struct_::enum_set::EnumSet::of(&[' + ', '.join(a.code for a in args) + '])', 'other')
    if e.ty == 'class:ItemStack' and name == 'mult' and len(args) == 2:
        return Expr(f'crate::type_::item_stack::ItemStack::mult(&{args[0].code}, {as_float(args[1]).code})', 'stacks')
    if e.ty == 'class:LiquidStack' and name == 'with':
        pairs = []
        for i in range(0, len(args), 2):
            pairs.append(f'crate::type_::liquid_stack::LiquidStack::new({args[i].code}, {as_float(args[i + 1]).code})')
        return Expr('vec![' + ', '.join(pairs) + ']', 'lstacks')
    if e.ty == 'class:PayloadStack' and name in ('list', 'with'):
        pairs = []
        for i in range(0, len(args), 2):
            amount = args[i + 1].code if args[i + 1].ty == 'int' else f'({args[i + 1].code}) as i32'
            pairs.append(f'({args[i].code} as &\'static dyn crate::ctype::unlockable_content::UnlockableT, {amount})')
        return Expr(f'crate::type_::payload_stack::PayloadStack::{name}(&[' + ', '.join(pairs) + '])', 'array:obj')
    if e.ty == 'class:Mathf' and name in ('slope',) and len(args) == 1:
        return Expr(f'arc_core::math::mathf::Mathf::slope({as_float(args[0]).code})', 'float')
    if e.ty == 'class:Seq' and name == 'with':
        return Expr('vec![' + ', '.join(family_cast(a) for a in args) + ']', 'array:obj')
    if e.ty.startswith('ref:') and name == 'put' and len(args) == 2 and 'ObjectFloatMap' in e.ty:
        base = e.code[:-len('.borrow()')]
        return Expr(f'{base}.borrow_mut().put({args[0].code}, {as_float(args[1]).code})', 'unit')
    if e.ty == 'ref:Attributes' and name == 'set' and len(args) == 2:
        base = e.code[:-len('.borrow()')]
        return Expr(f'{base}.borrow_mut().set({args[0].code}, {as_float(args[1]).code})', 'unit')
    if e.ty.startswith('ref:') and name == 'add':
        rty = e.ty[4:]
        base = e.code[:-len('.borrow()')] if e.code.endswith('.borrow()') else None
        if base is None:
            raise Unsupported('add on value')
        if rty.startswith('Vec<'):
            return Expr('; '.join(f'{base}.borrow_mut().push({family_cast(a)})' for a in args), 'unit')
        if rty.startswith('ObjectSet<'):
            return Expr('; '.join(f'{base}.borrow_mut().add({a.code})' for a in args), 'unit')
        raise Unsupported(f'add on {rty}')
    if e.ty == 'array:obj' and name == 'add' and re.fullmatch(r'[a-z_][a-z0-9_]*', e.code):
        # Seq.add returns the Seq
        pushes = ' '.join(f'{e.code}.push({family_cast(a)});' for a in args)
        return Expr(f'{{ {pushes} {e.code}.clone() }}', 'array:obj')
    if e.ty.startswith('ref:') and name == 'addAll':
        base = e.code[:-len('.borrow()')]
        rty = e.ty[4:]
        if rty.startswith('ObjectSet<'):
            return Expr('; '.join(f'{base}.borrow_mut().add({a.code})' for a in args), 'unit')
        if rty.startswith('Vec<'):
            return Expr('; '.join(f'{base}.borrow_mut().push({a.code})' for a in args), 'unit')
        raise Unsupported(f'addAll on {rty}')
    if e.ty.startswith('obj:') and name == 'copy' and not args:
        cls = e.ty[4:]
        return Expr(f'{e.code}.copy()', f'obj:{cls}')
    if e.ty.startswith('class:') and e.ty[6:] in HOLDERS:
        raise Unsupported('holder call')
    return _orig_method_call(e, name, args, ctx)


# ---------------------------------------------------------------- top level

def convert(path, holder, start=None, end=None):
    src = open(path, encoding='utf-8').read()
    m = re.search(r'public static void load\(\)\s*\{', src)
    body, _ = block2rs.body_of(src, m.end() - 1)
    if start:
        # only the statements after a marker comment (e.g. `//region ore`)
        body = body[body.index(start) + len(start):]
    if end:
        body = body[:body.index(end)]
    toks = tokenize(body)
    ctx = Ctx(holder)
    hmod = 'crate::content::' + snake(holder)
    statics = set(re.findall(r'\b(\w+)\s*[,;]', src[src.index('public static'):m.start()]))
    ctx.statics = statics
    for st in split_stmts(toks):
        # name = new X(...){{...}};
        if len(st) > 2 and st[0][0] == 'id' and st[1][1] == '=' and st[0][1] in statics:
            name = st[0][1]
            save = len(ctx.out)
            try:
                p = Parser(st[2:], ctx)
                e = p.expr()
                if p.i != len(st) - 2:
                    raise Unsupported('trailing')
                for note in ctx.notes:
                    ctx.emit('// PORT-INCOMPLETE (overridden method of an anonymous class): ' + re.sub(r'\s+', ' ', note)[:200])
                ctx.notes = []
                ctx.emit(f'{holder}::set_{snake(name)}({e.code});')
                ctx.out.append('')
            except Unsupported as ex:
                del ctx.out[save:]
                ctx.emit(f'// PORT-INCOMPLETE ({ex}): ' + re.sub(r'\s+', ' ', java_text(st))[:300])
                ctx.out.append('')
            continue
        save = len(ctx.out)
        try:
            statement(st, ctx)
        except Unsupported as ex:
            del ctx.out[save:]
            ctx.emit(f'// PORT-INCOMPLETE ({ex}): ' + re.sub(r'\s+', ' ', java_text(st))[:300])
    return '\n'.join(ctx.out)


if __name__ == '__main__':
    out = convert(sys.argv[1], sys.argv[2], sys.argv[sys.argv.index('--start') + 1] if '--start' in sys.argv else None)
    if '--out' in sys.argv:
        open(sys.argv[sys.argv.index('--out') + 1], 'w').write(out + '\n')
    else:
        print(out)
