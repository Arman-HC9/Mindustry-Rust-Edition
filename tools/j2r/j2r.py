#!/usr/bin/env python3
"""Java -> Rust translator for method bodies and lambdas (drafts checked by the compiler).

It parses Java expressions and statements, infers the Java type of expressions from the API tables of the Rust port
(api.py: Rust types, methods with their Java names and parameter types, fields, consts) and emits Rust:
- static calls and static imports resolve to the Rust overload whose Java signature matches the argument count and
  types (`color(Pal.accent)` -> `Draw::color_c(Pal::accent)`); `int` arguments to `float` parameters get `as f32`,
  reference parameters get `&`;
- static fields: consts (`Pal::accent`) or getter/setter functions (`Draw.scl *= s` -> `Draw::set_scl(Draw::scl() * s)`),
  `Tmp.v1` -> `Tmp::v1()`;
- instance fields through `Cell`/`RefCell` accessors (`.get()`/`.set()`/`.borrow()`);
- locals, if/else, for (int ranges become `for i in a..b` when simple), for-each, while, return, break/continue;
- lambdas become closures.
Whatever it cannot resolve is emitted as-is (Java name in snake_case) so the compiler points at it.

Usage (library): j2r.Translator(api, imports).stmts(java_source_of_a_block) -> rust text
"""
import re

KEYWORDS_RUST = {'as', 'break', 'const', 'continue', 'crate', 'else', 'enum', 'extern', 'false', 'fn', 'for', 'if', 'impl', 'in',
                 'let', 'loop', 'match', 'mod', 'move', 'mut', 'pub', 'ref', 'return', 'self', 'Self', 'static', 'struct',
                 'super', 'trait', 'true', 'type', 'unsafe', 'use', 'where', 'while', 'async', 'await', 'dyn', 'gen'}

PRIM_RUST = {'float': 'f32', 'int': 'i32', 'boolean': 'bool', 'long': 'i64', 'double': 'f64', 'byte': 'i8', 'short': 'i16',
             'char': 'u16'}
NUMERIC = ('byte', 'short', 'char', 'int', 'long', 'float', 'double')


def snake(n):
    s = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', n)
    s = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', s)
    s = s.lower()
    return 'r#' + s if s in KEYWORDS_RUST else s


# ---------------------------------------------------------------- lexer

TOKEN = re.compile(r'''
 (?P<ws>\s+|//[^\n]*|/\*.*?\*/)
|(?P<num>0[xX][0-9a-fA-F_]+[lL]?|(?:\d[\d_]*\.?\d*(?:[eE][-+]?\d+)?|\.\d+(?:[eE][-+]?\d+)?)[fFdDlL]?)
|(?P<str>"(?:\\.|[^"\\])*")
|(?P<chr>'(?:\\.|[^'\\])+')
|(?P<id>[A-Za-z_$][\w$]*)
|(?P<op>>>>=|<<=|>>=|>>>|\.\.\.|::|->|\+\+|--|&&|\|\||[-+*/%&|^!=<>]=|<<|[-+*/%&|^!~=<>?:;,.(){}\[\]@])
''', re.S | re.X)


def lex(src):
    out = []
    for m in TOKEN.finditer(src):
        k = m.lastgroup
        if k == 'ws':
            continue
        out.append((k, m.group(k)))
    out.append(('eof', ''))
    return out


# ---------------------------------------------------------------- parser

class Parser:
    BIN = [('||',), ('&&',), ('|',), ('^',), ('&',), ('==', '!='), ('<', '>', '<=', '>=', 'instanceof'), ('<<', '>>', '>>>'),
           ('+', '-'), ('*', '/', '%')]
    ASSIGN = {'=', '+=', '-=', '*=', '/=', '%=', '&=', '|=', '^=', '<<=', '>>=', '>>>='}

    def __init__(self, src):
        self.t = lex(src)
        self.i = 0

    def peek(self, o=0):
        return self.t[self.i + o]

    def next(self):
        tok = self.t[self.i]
        self.i += 1
        return tok

    def at(self, v, o=0):
        return self.t[self.i + o][1] == v and self.t[self.i + o][0] in ('op', 'id')

    def eat(self, v):
        if self.at(v):
            self.i += 1
            return True
        return False

    def expect(self, v):
        if not self.eat(v):
            raise SyntaxError(f'expected {v!r} at token {self.i}: {self.t[self.i]} ... {self.t[self.i:self.i + 8]}')

    # ---- types
    def try_type(self):
        """Parses a type at the current position if one is there (backtracks otherwise)."""
        save = self.i
        try:
            ty = self.type_()
            return ty
        except SyntaxError:
            self.i = save
            return None

    def type_(self):
        k, v = self.peek()
        if k != 'id':
            raise SyntaxError('type')
        self.next()
        name = v
        while self.at('.') and self.peek(1)[0] == 'id':
            self.next()
            name += '.' + self.next()[1]
        if self.at('<'):
            depth = 0
            name += ''
            gen = ''
            while True:
                k2, v2 = self.next()
                if v2 == '<':
                    depth += 1
                elif v2 == '>':
                    depth -= 1
                elif v2 == '>>':
                    depth -= 2
                elif v2 == '>>>':
                    depth -= 3
                gen += v2 if v2 not in (',',) else ', '
                if depth <= 0:
                    break
                if k2 == 'eof':
                    raise SyntaxError('generic')
            name += gen
        while self.at('[') and self.at(']', 1):
            self.next(); self.next()
            name += '[]'
        if self.at('...'):
            self.next()
            name += '[]'
        return name

    # ---- statements
    def block_body(self):
        stmts = []
        while not self.at('}') and self.peek()[0] != 'eof':
            stmts.append(self.statement())
        return stmts

    def block(self):
        self.expect('{')
        b = self.block_body()
        self.expect('}')
        return ('block', b)

    def is_local_decl(self):
        k, v = self.peek()
        if k != 'id' or v in ('return', 'if', 'for', 'while', 'do', 'break', 'continue', 'new', 'this', 'throw', 'switch',
                              'try', 'synchronized', 'super'):
            return False
        save = self.i
        if v == 'final':
            self.next()
        ty = self.try_type()
        ok = ty is not None and self.peek()[0] == 'id' and self.peek(1)[1] in ('=', ';', ',', ':')
        self.i = save
        return ok

    def statement(self):
        k, v = self.peek()
        if self.at('{'):
            return self.block()
        if self.at(';'):
            self.next()
            return ('empty',)
        if k == 'id' and self.at(':', 1) and v not in ('default', 'case'):
            self.next(); self.next()
            return ('label', v, self.statement())
        if v == 'if' and k == 'id':
            self.next(); self.expect('(')
            c = self.expr(); self.expect(')')
            th = self.statement()
            el = None
            if self.at('else'):
                self.next()
                el = self.statement()
            return ('if', c, th, el)
        if v == 'while':
            self.next(); self.expect('(')
            c = self.expr(); self.expect(')')
            return ('while', c, self.statement())
        if v == 'do':
            self.next()
            body = self.statement()
            self.expect('while'); self.expect('(')
            c = self.expr(); self.expect(')'); self.expect(';')
            return ('dowhile', body, c)
        if v == 'for':
            self.next(); self.expect('(')
            save = self.i
            if self.at('final'): self.next()
            ty = self.try_type()
            if ty and self.peek()[0] == 'id' and self.at(':', 1):
                name = self.next()[1]
                self.next()
                it = self.expr(); self.expect(')')
                return ('foreach', ty, name, it, self.statement())
            self.i = save
            init = []
            if not self.at(';'):
                if self.is_local_decl():
                    init = [self.local_decl()]
                else:
                    init = [('expr', self.expr())]
                    while self.eat(','):
                        init.append(('expr', self.expr()))
            self.expect(';')
            cond = None if self.at(';') else self.expr()
            self.expect(';')
            upd = []
            if not self.at(')'):
                upd.append(self.expr())
                while self.eat(','):
                    upd.append(self.expr())
            self.expect(')')
            return ('for', init, cond, upd, self.statement())
        if v == 'return':
            self.next()
            e = None if self.at(';') else self.expr()
            self.expect(';')
            return ('return', e)
        if v in ('break', 'continue'):
            self.next()
            lab = None
            if self.peek()[0] == 'id':
                lab = self.next()[1]
            self.expect(';')
            return (v, lab)
        if v == 'throw':
            self.next()
            e = self.expr(); self.expect(';')
            return ('throw', e)
        if self.is_local_decl():
            d = self.local_decl()
            self.expect(';')
            return d
        e = self.expr()
        self.expect(';')
        return ('expr', e)

    def local_decl(self):
        if self.at('final'): self.next()
        ty = self.type_()
        decls = []
        while True:
            name = self.next()[1]
            dims = ''
            while self.at('[') and self.at(']', 1):
                self.next(); self.next(); dims += '[]'
            init = None
            if self.eat('='):
                init = self.array_init() if self.at('{') else self.expr()
            decls.append((name, init, ty + dims))
            if not self.eat(','):
                break
        return ('local', decls)

    def array_init(self):
        self.expect('{')
        items = []
        while not self.at('}'):
            items.append(self.array_init() if self.at('{') else self.expr())
            if not self.eat(','):
                break
        self.expect('}')
        return ('arrayinit', items)

    # ---- expressions
    def expr(self):
        return self.assign()

    def assign(self):
        # lambda
        if self.is_lambda():
            return self.lambda_()
        left = self.ternary()
        if self.peek()[0] == 'op' and self.peek()[1] in self.ASSIGN:
            op = self.next()[1]
            right = self.array_init() if self.at('{') else self.assign()
            return ('assign', op, left, right)
        return left

    def is_lambda(self):
        k, v = self.peek()
        if k == 'id' and self.at('->', 1):
            return True
        if v == '(':
            depth, j = 0, self.i
            while True:
                kk, vv = self.t[j]
                if vv == '(':
                    depth += 1
                elif vv == ')':
                    depth -= 1
                    if depth == 0:
                        return self.t[j + 1][1] == '->'
                elif kk == 'eof':
                    return False
                j += 1
        return False

    def lambda_(self):
        params = []
        if self.peek()[0] == 'id':
            params.append((None, self.next()[1]))
        else:
            self.expect('(')
            while not self.at(')'):
                if self.peek()[0] == 'id' and self.peek(1)[1] in (',', ')'):
                    params.append((None, self.next()[1]))
                else:
                    ty = self.type_()
                    params.append((ty, self.next()[1]))
                self.eat(',')
            self.expect(')')
        self.expect('->')
        body = self.block() if self.at('{') else self.expr()
        return ('lambda', params, body)

    def ternary(self):
        c = self.binary(0)
        if self.eat('?'):
            a = self.assign() if self.is_lambda() else self.ternary()
            self.expect(':')
            b = self.assign() if self.is_lambda() else self.ternary()
            return ('cond', c, a, b)
        return c

    def binary(self, level):
        if level == len(self.BIN):
            return self.unary()
        left = self.binary(level + 1)
        while True:
            k, v = self.peek()
            if v in self.BIN[level] and k in ('op', 'id'):
                if v == '>' and self.at('>', 1):  # never happens with the lexer (>> is one token)
                    pass
                self.next()
                if v == 'instanceof':
                    ty = self.type_()
                    bind = None
                    if self.peek()[0] == 'id' and self.peek()[1] not in ('instanceof',):
                        bind = self.next()[1]
                    left = ('instanceof', left, ty, bind)
                    continue
                right = self.binary(level + 1)
                left = ('bin', v, left, right)
            else:
                return left

    def unary(self):
        k, v = self.peek()
        if k == 'op' and v in ('!', '-', '+', '~', '++', '--'):
            self.next()
            return ('unary', v, self.unary())
        if v == '(':
            # cast?
            save = self.i
            self.next()
            ty = self.try_type()
            if ty and self.at(')'):
                self.next()
                nk, nv = self.peek()
                prim = ty in PRIM_RUST
                if prim or nk in ('id', 'num', 'str', 'chr') or nv in ('(', '!', '~'):
                    if prim or not (nk == 'op' and nv in ('+', '-')):
                        return ('cast', ty, self.unary())
            self.i = save
        return self.postfix(self.primary())

    def args(self):
        self.expect('(')
        a = []
        while not self.at(')'):
            a.append(self.expr())
            if not self.eat(','):
                break
        self.expect(')')
        return a

    def primary(self):
        k, v = self.next()
        if k == 'num':
            return ('num', v)
        if k == 'str':
            return ('str', v)
        if k == 'chr':
            return ('chr', v)
        if v == '(':
            e = self.expr()
            self.expect(')')
            return ('paren', e)
        if v in ('true', 'false'):
            return ('bool', v)
        if v == 'null':
            return ('null',)
        if v == 'this':
            return ('this',)
        if v == 'new':
            ty = ''
            k2, v2 = self.next()
            ty = v2
            while self.at('.'):
                self.next(); ty += '.' + self.next()[1]
            if self.at('<'):
                depth = 0
                while True:
                    _, vv = self.next()
                    if vv == '<': depth += 1
                    elif vv == '>': depth -= 1
                    elif vv == '>>': depth -= 2
                    if depth <= 0: break
            if self.at('['):
                dims = []
                while self.at('['):
                    self.next()
                    if self.at(']'):
                        self.next(); dims.append(None)
                    else:
                        dims.append(self.expr()); self.expect(']')
                init = self.array_init() if self.at('{') else None
                return ('newarray', ty, dims, init)
            a = self.args()
            body = None
            if self.at('{'):
                body = self.class_body_raw()
            return ('new', ty, a, body)
        if k == 'id':
            if self.at('('):
                return ('call', None, v, self.args())
            return ('name', v)
        raise SyntaxError(f'unexpected {v!r} at {self.i}: {self.t[self.i - 3:self.i + 5]}')

    def class_body_raw(self):
        """anonymous class body: kept as tokens"""
        depth, start = 0, self.i
        while True:
            _, v = self.next()
            if v == '{': depth += 1
            elif v == '}':
                depth -= 1
                if depth == 0: break
        return self.t[start:self.i]

    def postfix(self, e):
        while True:
            if self.at('.'):
                self.next()
                if self.at('<'):  # explicit generic call this.<T>m()
                    while not self.at('>'): self.next()
                    self.next()
                name = self.next()[1]
                if self.at('('):
                    e = ('call', e, name, self.args())
                else:
                    e = ('field', e, name)
            elif self.at('['):
                self.next()
                i = self.expr()
                self.expect(']')
                e = ('index', e, i)
            elif self.at('++') or self.at('--'):
                e = ('post', self.next()[1], e)
            elif self.at('::'):
                self.next()
                e = ('methodref', e, self.next()[1])
            else:
                return e


# ---------------------------------------------------------------- translator

class Scope:
    def __init__(self, parent=None):
        self.vars = {}
        self.parent = parent

    def get(self, n):
        s = self
        while s:
            if n in s.vars:
                return s.vars[n]
            s = s.parent
        return None


def num_type(lit):
    l = lit.lower()
    if l.startswith('0x'):
        return 'long' if l.endswith('l') else 'int'
    if l.endswith('f'):
        return 'float'
    if l.endswith('d') or '.' in l or ('e' in l and not l.startswith('0x')):
        return 'double'
    if l.endswith('l'):
        return 'long'
    return 'int'


def widen(a, b):
    if a not in NUMERIC or b not in NUMERIC:
        return a or b
    order = ['byte', 'short', 'char', 'int', 'long', 'float', 'double']
    r = max(order.index(a), order.index(b), order.index('int'))
    return order[r]


def rtype(jt):
    """Rust spelling of a Java type (for downcasts and annotations)."""
    jt = jt.strip()
    if jt.endswith('[]'):
        return f'Vec<{rtype(jt[:-2])}>'
    if jt in PRIM_RUST:
        return PRIM_RUST[jt]
    if jt == 'String':
        return 'String'
    boxed = {'Float': 'f32', 'Integer': 'i32', 'Boolean': 'bool', 'Double': 'f64', 'Long': 'i64', 'Short': 'i16', 'Byte': 'i8'}
    if jt in boxed:
        return boxed[jt]
    m = re.match(r'(\w+)<(.*)>$', jt)
    if m:
        return f'{m.group(1)}<{", ".join(rtype(x) for x in m.group(2).split(","))}>'
    return jt.split('.')[-1]


class Translator:
    def __init__(self, api, static_imports=(), single_imports=(), self_type=None, fields_self=None):
        """api: tables from api.build; static_imports: classes whose static members are imported (`Draw`, `Lines`...);
        single_imports: {name: class} for `import static a.B.name`; self_type: Java type of `this`."""
        self.api = api
        self.static_imports = list(static_imports)
        self.single = dict(single_imports)
        self.self_type = self_type
        self.unresolved = []
        self.uses = set()
        self.ref_vars = set()

    # ---- api helpers
    def cls(self, name):
        if name is None:
            return None
        base = name.split('<')[0].split('.')[-1].rstrip('[]')
        return self.api.get(base)

    def methods(self, tname, jname, static=None):
        out = []
        seen = set()
        todo = [tname.split('<')[0].split('.')[-1]] if tname else []
        while todo:
            t = todo.pop(0)
            if t in seen:
                continue
            seen.add(t)
            c = self.api.get(t)
            if not c:
                continue
            for m in c['methods']:
                if m['java'] == jname and (static is None or m['static'] == static):
                    out.append((t, m))
            todo.extend(c.get('traits', []))
            if c.get('deref') and static is not True:
                todo.append(c['deref'])
        return out

    def note_trait(self, t):
        c = self.api.get(t)
        if c and c.get('is_trait'):
            self.uses.add(t)

    def _unused(self):
        out = []
        return out

    def field(self, tname, jname):
        if not tname:
            return None
        c = self.cls(tname)
        seen = set()
        while c and id(c) not in seen:
            seen.add(id(c))
            f = c['fields'].get(snake(jname).replace('r#', '')) or c['fields'].get(jname)
            if f:
                return f
            c = self.api.get(c.get('deref')) if c.get('deref') else None
        return None

    def alias(self, rt):
        a = self.api.get('__aliases__', {})
        base = rt.strip()
        return a.get(base.split('<')[0], base)

    def score(self, ptypes, atypes):
        s = 0
        for p, a in zip(ptypes, atypes):
            p = p.split('<')[0].replace('...', '[]')
            if a is None or a == '?':
                s += 1
            elif p == a:
                s += 4
            elif p in NUMERIC and a in NUMERIC:
                order = ['byte', 'short', 'char', 'int', 'long', 'float', 'double']
                if order.index(a) <= order.index(p):
                    s += 2
                else:
                    return -1
            elif p == 'Object' or p == 'T' or len(p) == 1:
                s += 1
            elif p in NUMERIC or a in NUMERIC or p == 'boolean' or a == 'boolean' or p == 'String' or a == 'String':
                return -1
            elif a == 'null':
                s += 1
            else:
                s += 1
        return s

    def pick(self, cands, atypes):
        best, bs = None, -1
        for t, m in cands:
            if len(m['params']) != len(atypes):
                continue
            sc = self.score(m['params'], atypes)
            if sc > bs:
                best, bs = (t, m), sc
        return best

    # ---- types
    def typeof(self, e, sc):
        k = e[0]
        if k == 'num':
            return num_type(e[1])
        if k == 'str':
            return 'String'
        if k == 'chr':
            return 'char'
        if k == 'bool':
            return 'boolean'
        if k == 'null':
            return 'null'
        if k == 'paren':
            return self.typeof(e[1], sc)
        if k == 'cast':
            return e[1]
        if k == 'name':
            v = sc.get(e[1])
            if v:
                return v
            if self.self_type and self.field(self.self_type, e[1]):
                return self.field(self.self_type, e[1])['type']
            st = self.static_field_owner(e[1])
            if st:
                return st[1]
            return None
        if k == 'field':
            obj = e[1]
            if obj[0] == 'name' and sc.get(obj[1]) is None and self.cls(obj[1]):
                c = self.cls(obj[1])
                if e[2] in c['consts']:
                    return c['consts'][e[2]]
                if e[2] in c.get('mod_statics', {}):
                    return c['mod_statics'][e[2]]['type']
                ms = self.methods(obj[1], e[2], True)
                ms = [m for m in ms if not m[1]['params']]
                if ms:
                    return ms[0][1]['ret'].replace('Self', obj[1])
            ot = self.typeof(obj, sc)
            if e[2] == 'length' and ot and ot.endswith('[]'):
                return 'int'
            f = self.field(ot, e[2])
            if f:
                return f['type']
            if ot:
                ms = [m for _, m in self.methods(ot, e[2], False) if not m['params']]
                if ms:
                    return ms[0]['ret']
            return None
        if k == 'call' and e[1] == ('name', 'Math') and sc.get('Math') is None:
            ts = [self.typeof(a, sc) for a in e[3]]
            if e[2] in ('max', 'min', 'abs'):
                return widen(ts[0], ts[1]) if len(ts) > 1 and ts[0] in NUMERIC and ts[1] in NUMERIC else ts[0]
            if e[2] == 'round':
                return 'int' if ts and ts[0] == 'float' else 'long'
            return 'double'
        if k == 'call':
            res = self.resolve_call(e, sc)
            if res:
                t, m = res
                r = m['ret']
                return t if r == 'Self' else r
            return None
        if k == 'index':
            t = self.typeof(e[1], sc)
            return t[:-2] if t and t.endswith('[]') else None
        if k in ('unary', 'post'):
            t = self.typeof(e[2], sc)
            return 'boolean' if e[1] == '!' else t
        if k == 'bin':
            op = e[1]
            if op in ('==', '!=', '<', '>', '<=', '>=', '&&', '||'):
                return 'boolean'
            a, b = self.typeof(e[2], sc), self.typeof(e[3], sc)
            if op == '+' and ('String' in (a, b)):
                return 'String'
            if op in ('<<', '>>', '>>>'):
                return widen(a, 'int') if a in NUMERIC else a
            if a in NUMERIC and b in NUMERIC:
                return widen(a, b)
            if a == 'boolean' and b == 'boolean':
                return 'boolean'
            return a if a in NUMERIC else b
        if k == 'cond':
            a, b = self.typeof(e[2], sc), self.typeof(e[3], sc)
            if a in NUMERIC and b in NUMERIC:
                return widen(a, b)
            return a if a not in (None, 'null') else b
        if k == 'assign':
            return self.typeof(e[2], sc)
        if k == 'new':
            return e[1]
        if k == 'newarray':
            return e[1] + '[]' * len(e[2])
        if k == 'instanceof':
            return 'boolean'
        if k == 'this':
            return self.self_type
        return None

    def static_field_owner(self, name):
        """(class, type) for an unqualified static field through static imports."""
        if name in self.single:
            c = self.single[name]
            t = self.static_member_type(c, name)
            if t:
                return c, t
        for c in self.static_imports:
            t = self.static_member_type(c, name)
            if t:
                return c, t
        return None

    def static_member_type(self, c, name):
        cl = self.api.get(c)
        if not cl:
            return None
        if name in cl['consts']:
            return cl['consts'][name]
        if name in cl.get('mod_statics', {}):
            return cl['mod_statics'][name]['type']
        if self.singleton_field(c, name):
            f = cl['fields'].get(snake(name).replace('r#', '')) or cl['fields'].get(name)
            return f['type']
        for m in cl['methods']:
            if m['static'] and m['java'] == name and not m['params']:
                return m['ret'].replace('Self', c)
        return None

    def resolve_call(self, e, sc):
        _, obj, name, args = e
        atypes = [self.typeof(a, sc) for a in args]
        if obj is None:
            if self.self_type:
                r = self.pick(self.methods(self.self_type, name), atypes)
                if r:
                    return r
            owners = ([self.single[name]] if name in self.single else []) + self.static_imports
            for c in owners:
                r = self.pick(self.methods(c, name, True), atypes)
                if r:
                    return r
            return None
        if obj[0] == 'name' and sc.get(obj[1]) is None and self.cls(obj[1]) and not (self.self_type and self.field(self.self_type, obj[1])):
            return self.pick(self.methods(obj[1], name, True), atypes)
        ot = self.typeof(obj, sc)
        if ot:
            return self.pick(self.methods(ot, name), atypes)
        return None

    # ---- emission: expressions
    def num(self, lit, want=None):
        l = lit
        suffix = ''
        low = l.lower()
        if low.startswith('0x'):
            body = l[2:].rstrip('lL').replace('_', '')
            v = int(body, 16)
            if low.endswith('l'):
                return f'0x{body}_i64' if v < 2 ** 63 else f'(0x{body}_u64 as i64)'
            if v >= 2 ** 31:
                return f'(0x{body}_u32 as i32)'
            return '0x' + body
        t = num_type(l)
        body = l.rstrip('fFdDlL').replace('_', '')
        if body.startswith('.'):
            body = '0' + body
        if body.endswith('.'):
            body += '0'
        if t in ('float', 'double') or want in ('float', 'double'):
            if not re.search(r'[.eE]', body):
                body += '.0'
            if (want == 'double' and t == 'float') or (t == 'double' and want == 'float'):
                return body
            return body
        return body

    def ex(self, e, sc, want=None):
        """Rust text for expression e; `want` is the expected Java type (for literals and numeric conversions)."""
        s = self.ex_raw(e, sc, want)
        t = self.typeof(e, sc)
        if want in NUMERIC and t in NUMERIC and t != want and e[0] != 'num':
            order = ['byte', 'short', 'char', 'int', 'long', 'float', 'double']
            if order.index(t) < order.index(want) or want in ('float', 'double', 'int', 'long'):
                atomic = e[0] in ('name', 'field', 'call', 'index', 'paren', 'num') and not (' as ' in s)
                inner = s if atomic else f'({s})'
                return f'({inner} as {PRIM_RUST[want]})'
        return s

    def ex_raw(self, e, sc, want=None):
        k = e[0]
        if k == 'num':
            return self.num(e[1], want)
        if k == 'str':
            return e[1]
        if k == 'chr':
            c = e[1][1:-1]
            return f"('{c}' as u16)"
        if k == 'bool':
            return e[1]
        if k == 'null':
            return 'None'
        if k == 'this':
            return 'self'
        if k == 'paren':
            return '(' + self.ex(e[1], sc, want) + ')'
        if k == 'name':
            n = e[1]
            if sc.get(n) is not None:
                return snake(n)
            if self.cls(n) and n[:1].isupper():
                self.uses.add(n)
            if self.self_type and self.field(self.self_type, n):
                return self.field_read('self', self.field(self.self_type, n), n)
            st = self.static_field_owner(n)
            if st:
                return self.static_read(st[0], n)
            if self.cls(n):
                return n
            return snake(n)
        if k == 'field':
            obj, name = e[1], e[2]
            if obj[0] == 'name' and sc.get(obj[1]) is None and self.cls(obj[1]) and not (self.self_type and self.field(self.self_type, obj[1])):
                return self.static_read(obj[1], name)
            ot = self.typeof(obj, sc)
            if name == 'length' and ot and ot.endswith('[]'):
                return f'({self.ex(obj, sc)}.len() as i32)'
            f = self.field(ot, name)
            if f:
                return self.field_read(self.ex(obj, sc), f, name)
            if ot:
                ms = [m for _, m in self.methods(ot, name, False) if not m['params']]
                if ms:
                    return f'{self.recv(obj, sc)}.{ms[0]["rust"]}()'
            return f'{self.ex(obj, sc)}.{snake(name)}'
        if k == 'call':
            return self.call(e, sc)
        if k == 'index':
            return f'{self.ex(e[1], sc)}[{self.ex(e[2], sc, "int")} as usize]'
        if k == 'unary':
            op, a = e[1], e[2]
            if op in ('++', '--'):
                return self.assign(('assign', '+=' if op == '++' else '-=', a, ('num', '1')), sc, as_expr=True)
            if op == '~':
                return '!' + self.ex(a, sc, want)
            if op == '-' and a[0] == 'num':
                return '-' + self.num(a[1], want)
            return op + self.ex(a, sc, want)
        if k == 'post':
            return self.assign(('assign', '+=' if e[1] == '++' else '-=', e[2], ('num', '1')), sc, as_expr=True, post=True)
        if k == 'bin':
            return self.binary(e, sc, want)
        if k == 'cond':
            t = self.typeof(e, sc)
            w = want if want else t
            return f'if {self.ex(e[1], sc, "boolean")} {{ {self.ex(e[2], sc, w)} }} else {{ {self.ex(e[3], sc, w)} }}'
        if k == 'cast' and e[2][0] == 'field' and e[2][2] == 'data':
            return f'*{self.recv(e[2][1], sc)}.data::<{rtype(e[1])}>().unwrap()'
        if k == 'cast':
            ty = e[1]
            inner = self.ex(e[2], sc, None)
            it = self.typeof(e[2], sc)
            if ty in PRIM_RUST:
                if ty in ('float', 'double') and e[2][0] == 'num':
                    return self.num(e[2][1], ty)
                if it == ty:
                    return inner
                return f'({inner} as {PRIM_RUST[ty]})'
            return inner
        if k == 'assign':
            return self.assign(e, sc, as_expr=True)
        if k == 'lambda':
            return self.lambda_(e, sc)
        if k == 'instanceof':
            t = e[2]
            if e[1][0] == 'field' and e[1][2] == 'data':
                if t == 'Position':
                    return f'{self.ex(e[1][1], sc)}.data_position().is_some()'
                return f'{self.ex(e[1][1], sc)}.data::<{rtype(t)}>().is_some()'
            return f'/*instanceof {t}*/ {self.ex(e[1], sc)}.is::<{rtype(t)}>()'
        if k == 'new':
            ty, args = e[1], e[2]
            base = ty.split('.')[-1]
            atypes = [self.typeof(a, sc) for a in args]
            ms = [(t, m) for t, m in self.methods(base, 'new', True)] + [(t, m) for t, m in self.methods(base, base, True)]
            ctors = [(t, m) for t, m in self.methods_all_static(base) if m['java'] in (base, 'new') or m['rust'].startswith('new')]
            r = self.pick(ctors, atypes)
            if r:
                self.uses.add(base)
                return f'{base}::{r[1]["rust"]}({self.emit_args(r[1], args, sc)})'
            return f'{base}::new({", ".join(self.ex(a, sc) for a in args)})'
        if k == 'newarray':
            ty, dims, init = e[1], e[2], e[3]
            if init:
                return 'vec![' + ', '.join(self.ex(x, sc, ty) for x in init[1]) + ']'
            d = dims[0]
            dflt = {'float': '0.0', 'double': '0.0', 'boolean': 'false'}.get(ty, '0' if ty in PRIM_RUST else 'None')
            return f'vec![{dflt}; {self.ex(d, sc, "int")} as usize]'
        if k == 'arrayinit':
            return 'vec![' + ', '.join(self.ex(x, sc, want[:-2] if want and want.endswith("[]") else None) for x in e[1]) + ']'
        if k == 'methodref':
            return f'/*{self.ex(e[1], sc)}::{e[2]}*/ {snake(e[2])}'
        return f'/*?{k}*/'

    def methods_all_static(self, t):
        c = self.api.get(t)
        return [(t, m) for m in c['methods'] if m['static']] if c else []

    def singleton_field(self, c, name):
        cl = self.api.get(c)
        if not cl:
            return None
        f = cl['fields'].get(snake(name).replace('r#', '')) or cl['fields'].get(name)
        if f and any(m['static'] and m['java'] == 'get' and not m['params'] for m in cl['methods']):
            return f'{c}::get().{snake(name)}'
        return None

    def static_read(self, c, name):
        sf = self.singleton_field(c, name)
        if sf:
            self.uses.add(c)
            return sf
        cl = self.api.get(c)
        if cl:
            self.uses.add(c)
        if cl and name in cl['consts']:
            return f'{c}::{name}'
        if cl and name in cl.get('mod_statics', {}):
            return cl['mod_statics'][name]['path']
        if cl:
            for m in cl['methods']:
                if m['static'] and m['java'] == name and not m['params']:
                    return f'{c}::{m["rust"]}()'
        return f'{c}::{snake(name)}()'

    def field_read(self, obj, f, name):
        rn = snake(name)
        if f['cell'] == 'Cell':
            return f'{obj}.{rn}.get()'
        if f['cell'] == 'RefCell':
            if f.get('rtype', '').startswith('Option<'):
                return f'{obj}.{rn}.borrow().clone().unwrap()'
            return f'{obj}.{rn}.borrow()'
        return f'{obj}.{rn}'

    def binary(self, e, sc, want):
        op, a, b = e[1], e[2], e[3]
        ta, tb = self.typeof(a, sc), self.typeof(b, sc)
        if op == '+' and 'String' in (ta, tb):
            parts = []

            def flat(x):
                if x[0] == 'bin' and x[1] == '+' and self.typeof(x, sc) == 'String':
                    flat(x[2]); flat(x[3])
                else:
                    parts.append(x)
            flat(e)
            fmt = ''
            args = []
            for p in parts:
                if p[0] == 'str':
                    fmt += p[1][1:-1].replace('{', '{{').replace('}', '}}')
                else:
                    fmt += '{}'
                    pt = self.typeof(p, sc)
                    s = self.ex(p, sc)
                    if pt == 'float':
                        s = f'arc_core::rt::java::float_to_string({s})'
                    args.append(s)
            return f'format!("{fmt}"' + ''.join(', ' + x for x in args) + ')'
        if op in ('&&', '||'):
            return f'{self.ex(a, sc, "boolean")} {op} {self.ex(b, sc, "boolean")}'
        if op in ('==', '!=') and ('null' in (ta, tb)):
            other = a if tb == 'null' else b
            return f'{self.ex(other, sc)}.{"is_none" if op == "==" else "is_some"}()'
        if op == '>>>':
            t = ta or 'int'
            return f'arc_core::rt::java::ushr({self.ex(a, sc)}, {self.ex(b, sc, "int")})' if t == 'int' else f'arc_core::rt::java::lushr({self.ex(a, sc)}, {self.ex(b, sc, "int")})'
        common = widen(ta, tb) if ta in NUMERIC and tb in NUMERIC else None
        if op in ('<<', '>>'):
            return f'{self.operand(a, op, False, sc, ta)} {op} {self.operand(b, op, True, sc, "int")}'
        w = common
        if op in ('==', '!=', '<', '>', '<=', '>='):
            return f'{self.operand(a, op, False, sc, w)} {op} {self.operand(b, op, True, sc, w)}'
        if w is None and want in NUMERIC:
            w = want
        return f'{self.operand(a, op, False, sc, w)} {op} {self.operand(b, op, True, sc, w)}'

    def operand(self, e, parent_op, right, sc, want):
        s = self.ex(e, sc, want)
        inner = e
        while inner[0] == 'paren':
            return s
        if inner[0] == 'bin' and inner[1] in self.RUST_PREC:
            pp, cp = self.RUST_PREC[parent_op], self.RUST_PREC[inner[1]]
            if cp < pp or (cp == pp and right) or (cp == pp == 3):
                return f'({s})'
        if inner[0] in ('cond', 'assign', 'lambda'):
            return f'({s})'
        return s

    def emit_args(self, m, args, sc):
        out = []
        for i, a in enumerate(args):
            pj = m['params'][i] if i < len(m['params']) else None
            pr = m['rparams'][i] if i < len(m['rparams']) else ''
            if a[0] == 'lambda':
                pra = self.alias(pr)
                lam = self.lambda_(a, sc, pra)
                if pra.lstrip().startswith('&') and 'dyn' in pra:
                    lam = '&mut ' + lam
                out.append(lam)
                continue
            s = self.ex(a, sc, pj.replace('...', '[]') if pj else None)
            at = self.typeof(a, sc)
            is_ref = a[0] == 'name' and a[1] in self.ref_vars and sc.get(a[1]) is not None
            if a[0] == 'call':
                rc = self.resolve_call(a, sc)
                if rc and rc[1].get('rret', '').strip().startswith('&'):
                    is_ref = True
            if a[0] == 'field' and a[1][0] == 'name' and self.cls(a[1][1]) and sc.get(a[1][1]) is None:
                cl = self.cls(a[1][1])
                if any(m['static'] and m['java'] == a[2] and not m['params'] and m.get('rret', '').startswith('&') for m in cl['methods']):
                    is_ref = True
            if pr.startswith('&') and not pr.startswith('&mut') and pr != '&str' and not pr.startswith("&'static") and a[0] not in ('str',):
                if not (at and at.endswith('[]') and a[0] == 'newarray') and not is_ref:
                    s = '&' + s
            elif pr == '&str' and a[0] != 'str' and not is_ref:
                s = '&' + s
            elif pr.startswith('&mut') and not is_ref:
                s = '&mut ' + s
            elif is_ref and pr in ('Color', 'Vec2', 'Vec3', 'Rect', 'Point2'):
                s = '*' + s
            elif pr.startswith('Option<') and a[0] != 'null':
                s = f'Some({s})'
            out.append(s)
        return ', '.join(out)

    MATH_F64 = {'sin', 'cos', 'tan', 'asin', 'acos', 'atan', 'atan2', 'exp', 'expm1', 'log', 'log10', 'log1p', 'cbrt',
                'hypot', 'sinh', 'cosh', 'tanh', 'pow'}

    RUST_PREC = {'||': 1, '&&': 2, '==': 3, '!=': 3, '<': 3, '>': 3, '<=': 3, '>=': 3, '|': 4, '^': 5, '&': 6,
                 '<<': 7, '>>': 7, '+': 8, '-': 8, '*': 9, '/': 9, '%': 9}

    def recv(self, e, sc, want=None):
        """Rust text of e used as a method-call receiver (parenthesized unless atomic)."""
        s = self.ex(e, sc, want)
        if e[0] in ('bin', 'cond', 'unary', 'cast', 'assign', 'lambda', 'instanceof') or (' as ' in s and not (s.startswith('(') and s.endswith(')'))):
            return f'({s})'
        if e[0] == 'num' and s.startswith('-'):
            return f'({s})'
        return s

    def math_call(self, name, args, sc):
        ts = [self.typeof(a, sc) for a in args]
        t = widen(ts[0], ts[1]) if len(ts) > 1 and ts[0] in NUMERIC and ts[1] in NUMERIC else (ts[0] if ts else None)
        if name in ('max', 'min'):
            if t in ('float', 'double'):
                f = ('java_fmax' if name == 'max' else 'java_fmin') if t == 'float' else ('java_dmax' if name == 'max' else 'java_dmin')
                return f'arc_core::math::mathf::{f}({self.ex(args[0], sc, t)}, {self.ex(args[1], sc, t)})'
            return f'{self.recv(args[0], sc, t)}.{name}({self.ex(args[1], sc, t)})'
        if name == 'abs':
            return f'{self.recv(args[0], sc, t)}.wrapping_abs()' if t in ('int', 'long') else f'{self.recv(args[0], sc, t)}.abs()'
        if name in self.MATH_F64:
            return f'arc_core::rt::fdlibm::{name}(' + ', '.join(self.ex(a, sc, 'double') for a in args) + ')'
        if name in ('sqrt', 'floor', 'ceil'):
            return f'{self.recv(args[0], sc, "double")}.{name}()'
        if name == 'round':
            return f'arc_core::rt::java::math_round_f({self.ex(args[0], sc)})' if t == 'float' else f'arc_core::rt::java::math_round_d({self.ex(args[0], sc, "double")})'
        if name == 'signum':
            return f'arc_core::rt::java::signum({self.ex(args[0], sc)})'
        if name == 'toRadians':
            return f'({self.ex(args[0], sc, "double")} * 0.017453292519943295)'
        if name == 'toDegrees':
            return f'({self.ex(args[0], sc, "double")} * 57.29577951308232)'
        return None

    def call(self, e, sc):
        _, obj, name, args = e
        if obj == ('name', 'Math') and sc.get('Math') is None:
            r = self.math_call(name, args, sc)
            if r:
                return r
        res = self.resolve_call(e, sc)
        if res:
            t, m = res
            a = self.emit_args(m, args, sc)
            if m['static']:
                self.uses.add(t)
                return f'{t}::{m["rust"]}({a})'
            self.uses.add(t)
            recv = 'self' if obj is None else self.recv(obj, sc)
            return f'{recv}.{m["rust"]}({a})'
        self.unresolved.append(name)
        a = ', '.join(self.ex(x, sc) for x in args)
        if obj is None:
            return f'{snake(name)}({a})'
        if obj[0] == 'name' and sc.get(obj[1]) is None and self.cls(obj[1]) is None and obj[1][:1].isupper():
            return f'{obj[1]}::{snake(name)}({a})'
        return f'{self.recv(obj, sc)}.{snake(name)}({a})'

    def lambda_(self, e, sc, rparam=''):
        params = e[1]
        inner = Scope(sc)
        ptypes = []
        m = re.search(r'Fn(?:Mut|Once)?\(([^)]*)\)', rparam or '')
        if m:
            ptypes = [p.strip() for p in m.group(1).split(',') if p.strip()]
        ps = []
        for i, (ty, n) in enumerate(params):
            rt = ptypes[i] if i < len(ptypes) else None
            jt = ty
            if jt is None and rt:
                base = re.sub(r"&\s*(mut\s+)?", '', rt).strip()
                jt = {v: k for k, v in PRIM_RUST.items()}.get(base, base)
            inner.vars[n] = jt or '?'
            ps.append(f'{snake(n)}: {rt}' if rt else snake(n))
        body = e[2]
        if body[0] == 'block':
            return f'|{", ".join(ps)}| {{\n{self.stmts_ast(body[1], inner, 1)}}}'
        return f'|{", ".join(ps)}| {self.ex(body, inner)}'

    def assign(self, e, sc, as_expr=False, post=False):
        _, op, target, value = e
        tt = self.typeof(target, sc)
        rhs_op = op[:-1] if op != '=' else None
        val_ast = value if op == '=' else ('bin', rhs_op, target, value)
        # static field with setter
        if target[0] == 'field' and target[1][0] == 'name' and sc.get(target[1][1]) is None and self.cls(target[1][1]):
            c, name = target[1][1], target[2]
            sf = self.singleton_field(c, name)
            if sf:
                return f'{sf} {op} {self.ex(value, sc, tt)}' if op != '>>>=' else f'{sf} = {self.ex(val_ast, sc, tt)}'
            setter = [m for _, m in self.methods(c, 'set' + name[:1].upper() + name[1:], True)] + \
                     [m for _, m in self.methods(c, name, True) if len(m['params']) == 1]
            if setter:
                return f'{c}::{setter[0]["rust"]}({self.ex(val_ast, sc, tt)})'
        if target[0] == 'name' and sc.get(target[1]) is None:
            st = self.static_field_owner(target[1])
            if st:
                c, name = st[0], target[1]
                setter = [m for _, m in self.methods(c, 'set' + name[:1].upper() + name[1:], True)]
                if setter:
                    return f'{c}::{setter[0]["rust"]}({self.ex(val_ast, sc, tt)})'
        # Cell field
        f = None
        recv = None
        if target[0] == 'field':
            ot = self.typeof(target[1], sc)
            f = self.field(ot, target[2])
            recv = self.ex(target[1], sc)
        elif target[0] == 'name' and sc.get(target[1]) is None and self.self_type:
            f = self.field(self.self_type, target[1])
            recv = 'self'
        if f and f['cell'] == 'Cell':
            name = target[2] if target[0] == 'field' else target[1]
            return f'{recv}.{snake(name)}.set({self.ex(val_ast, sc, tt)})'
        if f and f['cell'] == 'RefCell':
            name = target[2] if target[0] == 'field' else target[1]
            return f'*{recv}.{snake(name)}.borrow_mut() = {self.ex(val_ast, sc, tt)}'
        lhs = self.ex(target, sc)
        if op == '=':
            return f'{lhs} = {self.ex(value, sc, tt)}'
        if op == '>>>=':
            return f'{lhs} = {self.ex(val_ast, sc, tt)}'
        return f'{lhs} {op} {self.ex(value, sc, tt)}'

    # ---- statements
    def assigned_names(self, stmts):
        out = set()

        def walk(x):
            if isinstance(x, tuple):
                if x and x[0] == 'assign' and isinstance(x[2], tuple) and x[2][0] == 'name':
                    out.add(x[2][1])
                if x and x[0] in ('post',) and x[2][0] == 'name':
                    out.add(x[2][1])
                if x and x[0] == 'unary' and x[1] in ('++', '--') and x[2][0] == 'name':
                    out.add(x[2][1])
                for y in x:
                    walk(y)
            elif isinstance(x, list):
                for y in x:
                    walk(y)
        walk(stmts)
        return out

    def stmts_ast(self, stmts, sc, ind):
        mutated = self.assigned_names(stmts)
        out = []
        for s in stmts:
            out.append(self.stmt(s, sc, ind, mutated))
        return ''.join(out) + '    ' * (ind - 1)

    def stmt(self, s, sc, ind, mutated=frozenset()):
        p = '    ' * ind
        k = s[0]
        if k == 'empty':
            return ''
        if k == 'expr':
            return p + self.ex(s[1], sc) + ';\n'
        if k == 'local':
            out = ''
            for name, init, ty in s[1]:
                jt = ty if ty != 'var' else (self.typeof(init, sc) if init else None)
                if init is not None and init[0] == 'arrayinit':
                    val = self.ex_raw(init, sc, ty)
                elif init is not None and init[0] == 'call' and init[2] == 'data' and not init[3] and ty != 'var':
                    val = f'{self.recv(init[1], sc)}.data::<{rtype(ty)}>().unwrap()'
                else:
                    val = self.ex(init, sc, jt) if init is not None else None
                mut = 'mut ' if name in mutated else ''
                rt = PRIM_RUST.get(jt) if jt else None
                ann = f': {rt}' if rt and init is None else ''
                sc.vars[name] = jt or '?'
                out += p + f'let {mut}{snake(name)}{ann}' + (f' = {val}' if val is not None else '') + ';\n'
            return out
        if k == 'block':
            return p + '{\n' + self.stmts_ast(s[1], Scope(sc), ind + 1) + p + '}\n'
        if k == 'if':
            c, th, el = s[1], s[2], s[3]
            # if(!(x instanceof T n)) return;  ->  let Some(n) = ... else { return; };
            if c[0] == 'unary' and c[1] == '!' and c[2][0] == 'paren' and c[2][1][0] == 'instanceof' and c[2][1][3] and el is None:
                inst = c[2][1]
                sc.vars[inst[3]] = inst[2]
                src = inst[1]
                if src[0] == 'field' and src[2] == 'data' and inst[2] == 'Position':
                    down = f'{self.ex(src[1], sc)}.data_position()'
                    sc.vars[inst[3]] = 'Vec2'
                else:
                    down = f'{self.ex(src[1], sc)}.data::<{rtype(inst[2])}>()' if src[0] == 'field' and src[2] == 'data' else f'{self.ex(src, sc)}.downcast::<{rtype(inst[2])}>()'
                return p + f'let Some({snake(inst[3])}) = {down} else ' + self.branch(th, sc, ind) + ';\n'
            out = p + f'if {self.ex(c, sc, "boolean")} ' + self.branch(th, sc, ind)
            while el is not None and el[0] == 'if':
                out += f' else if {self.ex(el[1], sc, "boolean")} ' + self.branch(el[2], sc, ind)
                el = el[3]
            if el is not None:
                out += ' else ' + self.branch(el, sc, ind)
            return out + '\n'
        if k == 'while':
            return p + f'while {self.ex(s[1], sc, "boolean")} ' + self.branch(s[2], sc, ind) + '\n'
        if k == 'dowhile':
            return p + 'loop ' + '{\n' + self.stmt(s[1], Scope(sc), ind + 1) + p + f'    if !({self.ex(s[2], sc, "boolean")}) {{\n{p}        break;\n{p}    }}\n' + p + '}\n'
        if k == 'foreach':
            ty, name, it, body = s[1], s[2], s[3], s[4]
            inner = Scope(sc)
            inner.vars[name] = ty
            itt = self.typeof(it, sc)
            src = self.ex(it, sc)
            if itt and itt.endswith('[]') and ty in PRIM_RUST:
                return p + f'for &{snake(name)} in {src}.iter() ' + self.branch(body, inner, ind) + '\n'
            return p + f'for {snake(name)} in {src}.iter() ' + self.branch(body, inner, ind) + '\n'
        if k == 'for':
            init, cond, upd, body = s[1], s[2], s[3], s[4]
            inner = Scope(sc)
            # for(int i = a; i < b; i++) -> for i in a..b
            if len(init) == 1 and init[0][0] == 'local' and len(init[0][1]) == 1 and cond and cond[0] == 'bin' and \
                    cond[1] in ('<', '<=') and cond[2] == ('name', init[0][1][0][0]) and len(upd) == 1 and \
                    upd[0] in (('post', '++', ('name', init[0][1][0][0])), ('unary', '++', ('name', init[0][1][0][0]))):
                name, start, ty = init[0][1][0]

                def has_call(x):
                    if isinstance(x, tuple):
                        if x and x[0] in ('call', 'assign', 'post', 'new') or (x and x[0] == 'unary' and x[1] in ('++', '--')):
                            return True
                        return any(has_call(y) for y in x)
                    if isinstance(x, list):
                        return any(has_call(y) for y in x)
                    return False
                # Java re-evaluates the bound at every iteration: a range only when it is invariant
                bound_vars = set()

                def names_in(x):
                    if isinstance(x, tuple):
                        if x and x[0] == 'name':
                            bound_vars.add(x[1])
                        for y in x:
                            names_in(y)
                    elif isinstance(x, list):
                        for y in x:
                            names_in(y)
                names_in(cond[3])
                if name not in self.assigned_names(body) and not has_call(cond[3]) and not (bound_vars & self.assigned_names(body)):
                    inner.vars[name] = ty
                    rng = '..=' if cond[1] == '<=' else '..'
                    return p + f'for {snake(name)} in {self.ex(start, sc, ty)}{rng}{self.ex(cond[3], sc, ty)} ' + self.branch(body, inner, ind) + '\n'
            out = p + '{\n'
            for i in init:
                out += self.stmt(i, inner, ind + 1, self.assigned_names([body, upd]) | {n for n, _, _ in (i[1] if i[0] == 'local' else [])})
            c = self.ex(cond, inner, 'boolean') if cond else 'true'
            out += p + f'    while {c} {{\n'
            out += self.stmt(body, Scope(inner), ind + 2)
            for u in upd:
                out += p + '        ' + self.ex(u, inner) + ';\n'
            out += p + '    }\n' + p + '}\n'
            return out
        if k == 'return':
            return p + ('return;\n' if s[1] is None else f'return {self.ex(s[1], sc)};\n')
        if k in ('break', 'continue'):
            return p + k + (f" '{s[1]}" if s[1] else '') + ';\n'
        if k == 'label':
            return p + f"'{s[1]}: " + self.stmt(s[2], sc, ind).lstrip()
        if k == 'throw':
            return p + f'panic!("{{}}", {self.ex(s[1], sc)});\n'
        return p + f'/*?{k}*/\n'

    def branch(self, s, sc, ind):
        if s[0] == 'block':
            return '{\n' + self.stmts_ast(s[1], Scope(sc), ind + 1) + '    ' * ind + '}'
        return '{\n' + self.stmt(s, Scope(sc), ind + 1) + '    ' * ind + '}'

    # ---- entry points
    def stmts(self, src, scope_vars=None, ind=1):
        p = Parser(src)
        body = p.block_body()
        sc = Scope()
        sc.vars.update(scope_vars or {})
        return self.stmts_ast(body, sc, ind)

    def expr(self, src, scope_vars=None, want=None):
        p = Parser(src)
        e = p.expr()
        sc = Scope()
        sc.vars.update(scope_vars or {})
        return self.ex(e, sc, want)
