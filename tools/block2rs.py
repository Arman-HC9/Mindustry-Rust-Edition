#!/usr/bin/env python3
"""Skeleton of a Block subclass (content class of the `BlockT` family) from its Java file: the struct embedding its
superclass part, `Deref`, `impl_content!`/`impl_block!`, class tables `VT`/`BVT` (class name only), its own fields
(tools/fields2rs.py), and its constructors with their field assignments. Everything else (methods, unhandled
constructor statements, fields of unknown types) is listed in the `PORT-INCOMPLETE` header, to port by hand.
The parent class must already be ported (its Rust fields are read to know which ones are `Cell`/`RefCell`).

Usage: tools/block2rs.py File.java [--write]   (prints the Rust file, or writes it at its mapped path)"""
import os, re, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fields2rs

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
JAVA = os.path.join(os.path.dirname(RS), 'Mindustry-160.8/core/src')
RUST = os.path.join(RS, 'mindustry/core/src')
KEYWORDS = {'type', 'mod', 'struct', 'async', 'gen', 'enum', 'impl', 'fn', 'use', 'match', 'loop', 'move', 'ref', 'self', 'super', 'trait', 'where', 'dyn', 'box', 'yield', 'final', 'macro', 'override', 'priv', 'virtual', 'abstract', 'become', 'do', 'typeof', 'unsized', 'try'}


def snake(n):
    s = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', n)
    s = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', s).lower()
    return s + '_' if s in KEYWORDS else s


def java_file_of(cls):
    for d, _, fs in os.walk(JAVA):
        if cls + '.java' in fs:
            return os.path.join(d, cls + '.java')
    return None


def _rust_parts(java_path):
    rel = os.path.relpath(java_path, os.path.join(JAVA, 'mindustry'))[:-5]
    parts = [snake(p) for p in rel.split('/')]
    # a file named like a neighbouring package takes the `_class` suffix (Effect.java next to effect/)
    if os.path.isdir(os.path.join(os.path.dirname(java_path), parts[-1].rstrip('_'))):
        parts[-1] = parts[-1] + '_class'
    return parts


def rust_module(java_path):
    return 'crate::' + '::'.join(_rust_parts(java_path))


def rust_path(java_path):
    return os.path.join(RUST, *_rust_parts(java_path)) + '.rs'


def field_kinds():
    """name -> 'Cell' | 'RefCell' for the fields of every ported block class (block.rs and world/blocks)."""
    kinds = {}
    for d, _, fs in os.walk(RUST):
        for f in fs:
            if f.endswith('.rs'):
                for m in re.finditer(r'pub (\w+): (Cell|RefCell)<([^\n]*)>,', open(os.path.join(d, f)).read()):
                    kinds.setdefault(m.group(1), m.group(2))
                    TYPES.setdefault(m.group(1), m.group(3))
    for p in ('ctype/unlockable_content.rs', 'ctype/mappable_content.rs', 'ctype/content.rs'):
        for m in re.finditer(r'pub (\w+): (Cell|RefCell)<([^\n]*)>,', open(os.path.join(RUST, p)).read()):
            kinds.setdefault(m.group(1), m.group(2))
            TYPES.setdefault(m.group(1), m.group(3))
    return kinds


TYPES = {}


PARAM = {'String': '&str', 'int': 'i32', 'float': 'f32', 'boolean': 'bool', 'Color': 'Color',
         'Liquid': "&'static dyn crate::type_::liquid::LiquidT", '@Nullable Liquid': "Option<&'static dyn crate::type_::liquid::LiquidT>",
         'Item': "&'static crate::type_::item::Item", 'Effect': "&'static dyn crate::entities::effect_class::EffectT",
         'BulletType...': "Vec<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>",
         'BulletType': "&'static dyn crate::entities::bullet::bullet_type::BulletTypeT",
         'StatusEffect': "&'static crate::type_::status_effect::StatusEffect",
         'UnitType': "&'static dyn crate::type_::unit_type::UnitTypeT",
         'Effect...': "Vec<&'static dyn crate::entities::effect_class::EffectT>",
         'DrawBlock...': "Vec<&'static dyn crate::world::draw::draw_block::DrawBlockT>",
         'DrawPart...': "Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>",
         'Blending': 'arc_core::graphics::blending::Blending',
         'Sound': 'std::sync::Arc<arc_core::audio::sound::Sound>',
         'PartProgress': 'crate::entities::part::draw_part::PartProgress',
         'Block': "&'static dyn crate::world::block::BlockT"}


def _resolve_new(name):
    """Rust path of a ported class (a `new X()` initializer), if it exists and has a `new()`."""
    p = java_file_of(name)
    if p is None or not os.path.exists(rust_path(p)):
        return None
    if not re.search(r'pub fn new\(\) -> ', open(rust_path(p)).read()):
        return None
    return rust_module(p) + '::' + name


fields2rs.NEW_RESOLVER = _resolve_new


def value(v):
    v = v.strip()
    m = re.fullmatch(r'Fx\.(\w+)', v)
    if m:
        return f'crate::content::fx::Fx::{snake(m.group(1))}().this()'
    m = re.fullmatch(r'Sounds\.(\w+)', v)
    if m:
        return f'crate::gen_::Sounds::{m.group(1)}()'
    m = re.fullmatch(r'StatusEffects\.(\w+)', v)
    if m:
        return f'crate::content::status_effects::StatusEffects::{snake(m.group(1))}_opt()'
    m = re.fullmatch(r'Liquids\.(\w+)', v)
    if m:
        return f'crate::content::liquids::Liquids::{snake(m.group(1))}_opt()'
    m = re.fullmatch(r'Items\.(\w+)', v)
    if m:
        return f'crate::content::items::Items::{snake(m.group(1))}_opt()'
    m = re.fullmatch(r'BlockGroup\.(\w+)', v)
    if m:
        return f'crate::world::meta::block_group::BlockGroup::{m.group(1)}'
    m = re.fullmatch(r'BuildVisibility\.(\w+)', v)
    if m:
        return f'crate::world::meta::build_visibility::BuildVisibility::{m.group(1)}()'
    m = re.fullmatch(r'Category\.(\w+)', v)
    if m:
        return f'crate::type_::category::Category::{m.group(1)}'
    m = re.fullmatch(r'TargetPriority\.(\w+)', v)
    if m:
        return f'crate::entities::target_priority::TargetPriority::{m.group(1)}'
    m = re.fullmatch(r'EnumSet\.of\(((?:\s*BlockFlag\.\w+\s*,?)*)\)', v)
    if m:
        flags = re.findall(r'BlockFlag\.(\w+)', m.group(1))
        return 'arc_core::struct_::enum_set::EnumSet::of(&[' + ', '.join(f'crate::world::meta::block_flag::BlockFlag::{f}' for f in flags) + '])'
    v = re.sub(r'\bLayer\.(\w+)', r'crate::graphics::layer::Layer::\1', v)
    v = re.sub(r'\bPal\.(\w+)', r'crate::graphics::pal::Pal::\1', v)
    m = re.fullmatch(r'Env\.(\w+)', v)
    if m:
        return f'crate::world::meta::env::Env::{m.group(1)}'
    if re.search(r'\b(new|Blocks|CacheLayer|->)', v):
        return None
    m = re.fullmatch(r'Interp\.(\w+)', v)
    if m:
        return f'&arc_core::math::interp::{m.group(1)}'
    r = v if 'crate::' in v else fields2rs.lit_(v, None)
    # references to fields of the object
    def _f(m):
        if m.group(1) in CUR_CONSTS:
            return CUR_CONSTS[m.group(1)]
        n = snake(m.group(1))
        if CUR_KINDS.get(n) == 'Cell':
            return f'this.{n}.get()'
        return m.group(0)
    code_parts = re.split(r'("[^"]*")', r)
    r = ''.join(cp if cp.startswith('"') else re.sub(r'(?<![:\w.])([a-z][A-Za-z0-9]*)\b(?!\s*[(:!])', _f, cp) for cp in code_parts)
    return None if unresolved(r) else r


def split_args(s):
    out, depth, cur = [], 0, ''
    for c in s:
        if c in '([{':
            depth += 1
        if c in ')]}':
            depth -= 1
        if c == ',' and depth == 0:
            out.append(cur.strip())
            cur = ''
        else:
            cur += c
    if cur.strip():
        out.append(cur.strip())
    return out


def body_of(src, start):
    depth, i = 0, start
    while True:
        if src[i] == '{':
            depth += 1
        elif src[i] == '}':
            depth -= 1
            if depth == 0:
                return src[start + 1:i], i + 1
        i += 1


def split_statements(body):
    """Top-level statements of a block (a statement with a nested block, like `if(...){...}`, is one statement)."""
    out, cur, depth = [], '', 0
    for ch in body:
        cur += ch
        if ch in '({':
            depth += 1
        elif ch in ')}':
            depth -= 1
            if depth == 0 and ch == '}' and cur.strip().endswith('}') and re.match(r'\s*(if|for|while|switch|try)\b', cur):
                out.append(cur.strip())
                cur = ''
        elif ch == ';' and depth == 0:
            out.append(cur.strip()[:-1].strip())
            cur = ''
    if cur.strip():
        out.append(cur.strip().rstrip(';'))
    return [s for s in out if s]


DEFAULTS = {'f32': '0.0', 'f64': '0.0', 'i32': '0', 'i64': '0', 'i16': '0', 'i8': '0', 'bool': 'false', 'Color': 'Color::new()'}

# the field kinds of the class being converted (for field references in values)
CUR_KINDS = {}
# the static constants of the class being converted
CUR_CONSTS = {}


def camel_of(stmt):
    """`snake_name = java` -> `camelName = java` (the statement form the constructor handling expects)."""
    name, rest = stmt.split(' = ', 1)
    parts = name.split('_')
    return parts[0] + ''.join(p[:1].upper() + p[1:] for p in parts[1:]) + ' = ' + rest


def string_value(fname, v):
    """A value for a `String`/`Option<String>` field."""
    t = TYPES.get(fname, '')
    if t == 'String' and (v.startswith('"') or re.fullmatch(r'[a-z_][a-z0-9_]*', v)):
        return f'{v}.to_string()'
    if t == 'Option<String>' and v.startswith('"'):
        return f'Some({v}.to_string())'
    return v


def unresolved(v):
    """Whether a converted value still has Java names (fields, locals, `Math.`, `null`, array indexing...)."""
    if v is None:
        return True
    code = re.sub(r'"[^"]*"', '', v)
    if re.search(r'(?<![:\w.])[a-z]+[A-Z]\w*\b', code) or re.search(r'\bnull\b|\bMath\b|\[|\bnew\b', code):
        return True
    return bool(re.search(r'\d[fFdD]\b', code))


def ctor_names(path):
    """[(params, fn suffix)] of the constructors of a Java class: the one with the fewest parameters is `new`/`new_part`,
    the others `new_<extra params>`/`new_part_<extra params>`."""
    src = open(path, encoding='utf-8').read()
    cls = os.path.basename(path)[:-5]
    ctors = [[p.strip().rsplit(' ', 1) for p in cm.group(1).split(',') if p.strip()]
             for cm in re.finditer(r'\n {4,5}public ' + cls + r'\(([^)]*)\)\s*\{', src)]
    if not ctors:
        return [([], '')]
    least = min(len(c) for c in ctors)
    # suffix: the parameters beyond those of the constructor with the fewest (blocks: after `name`)
    return [(c, '' if len(c) == least else '_' + '_'.join(snake(n) for _, n in c[least:])) for c in ctors]


def part_fn(path, nargs):
    """The Rust `new_part*` function of the Java constructor of `path` taking `nargs` arguments."""
    for c, suffix in ctor_names(path):
        if len(c) == nargs:
            return 'new_part' + suffix
    return 'new_part'


# root class -> (content macro line, class-table consts, init call, imports)
FAMILIES = {
    'Block': ('crate::impl_content!({cls}, {pf}, {cls}::VT, unlockable);\ncrate::impl_block!({cls}, {cls}::BVT);',
              '    pub const VT: ContentVt = ContentVt {{ class_name: "{pkg}", ..{parent}::VT }};\n    pub const BVT: BlockVt = BlockVt {{ ..{parent}::BVT }};',
              'Block::init(b)', ['use crate::world::block::{Block, BlockVt};'], ''),
    'Weapon': ('crate::impl_weapon!({cls}, {pf});', '', '', ['use crate::type_::weapon::{leak, Weapon};'], '#[derive(Clone)]\n'),
    'Ability': ('crate::impl_ability!({cls}, {pf});', '', '', ['use crate::entities::abilities::ability::{leak, Ability};'], '#[derive(Clone)]\n'),
    'UnitType': ('crate::impl_content!({cls}, {pf}, {cls}::VT, unlockable);\ncrate::impl_unit_type!({cls});',
                 '    pub const VT: ContentVt = ContentVt {{ class_name: "{pkg}", ..{parent}::VT }};',
                 'UnitType::init(b)', ['use crate::type_::unit_type::UnitType;'], ''),
    'BulletType': ('crate::impl_content!({cls}, {pf}, {cls}::VT);\ncrate::impl_bullet_type!({cls});',
                   '    pub const VT: ContentVt = ContentVt {{ class_name: "{pkg}", ..{parent}::VT }};',
                   'BulletType::init(b)', ['use crate::entities::bullet::bullet_type::BulletType;'], '#[derive(Clone)]\n'),
    'Weather': ('crate::impl_content!({cls}, {pf}, {cls}::VT, unlockable);\ncrate::impl_weather!({cls});',
                '    pub const VT: ContentVt = ContentVt {{ class_name: "{pkg}", ..{parent}::VT }};',
                'Weather::init(b)', ['use crate::type_::weather_class::Weather;'], ''),
    'Effect': ('crate::impl_effect!({cls}, {pf}, {cls}::VT);',
               '    pub const VT: EffectVt = EffectVt {{ class_name: "{pkg}", ..{parent}::VT }};',
               'Effect::init_part(b)', ['use crate::entities::effect_class::{leak, Effect, EffectVt};'], ''),
    'DrawBlock': ('crate::impl_draw_block!({cls}, {pf}, {cls}::DVT);',
                  '    pub const DVT: DrawBlockVt = DrawBlockVt {{ class_name: "{pkg}", ..{parent}::DVT }};',
                  '', ['use crate::world::draw::draw_block::{leak, DrawBlock, DrawBlockVt};'], '#[derive(Clone)]\n'),
    'DrawPart': ('crate::impl_draw_part!({cls}, {pf}, {cls}::PVT);',
                 '    pub const PVT: DrawPartVt = DrawPartVt {{ class_name: "{pkg}", ..{parent}::PVT }};',
                 '', ['use crate::entities::part::draw_part::{leak, DrawPart, DrawPartVt};'], '#[derive(Clone)]\n'),
}


def family_of(cls):
    c = cls
    while c not in FAMILIES:
        p = java_file_of(c)
        if p is None:
            return None
        m = re.search(r'class ' + c + r'(?:<[^>]*>)?\s+extends\s+(\w+)', open(p, encoding='utf-8').read())
        if not m:
            return None
        c = m.group(1)
    return c


def convert(path):
    src = open(path, encoding='utf-8').read()
    cls = os.path.basename(path)[:-5]
    m = re.search(r'public (?:abstract )?class ' + cls + r'\s+extends\s+(\w+)', src)
    parent = m.group(1)
    family = family_of(cls)
    fam = FAMILIES[family]
    ppath = java_file_of(parent)
    pmod = rust_module(ppath)
    parent_field = snake(parent)
    kinds = field_kinds()
    # the fields of the superclasses win over same-named fields of unrelated classes (nearest class first)
    anc = []
    c_ = parent
    while c_:
        pp = java_file_of(c_)
        if not pp:
            break
        anc.append((c_, pp))
        mm_ = re.search(r'class ' + c_ + r'(?:<[^>]*>)?\s+extends\s+(\w+)', open(pp, encoding='utf-8').read())
        c_ = mm_.group(1) if mm_ else None
    for c_, pp in reversed(anc):
        rp_ = rust_path(pp)
        if os.path.exists(rp_):
            sm_ = re.search(r'pub struct ' + c_ + r'\s*\{(.*?)\n\}', open(rp_).read(), re.S)
            if sm_:
                for fm in re.finditer(r'pub (\w+): (Cell|RefCell)<([^\n]*)>,', sm_.group(1)):
                    kinds[fm.group(1)] = fm.group(2)
                    TYPES[fm.group(1)] = fm.group(3)
    CUR_CONSTS.clear()
    consts = []
    for cm_ in re.finditer(r'\n {4,5}(?:private |public |protected )?static final (int|float|boolean) (\w+) = ([^;]+);', src):
        cty = {'int': 'i32', 'float': 'f32', 'boolean': 'bool'}[cm_.group(1)]
        cval = fields2rs.lit_(cm_.group(3), cty)
        if not unresolved(cval):
            consts.append(f'    pub const {cm_.group(2)}: {cty} = {cval};')
            CUR_CONSTS[cm_.group(2)] = f'Self::{cm_.group(2)}'
    CUR_KINDS.clear()
    CUR_KINDS.update(kinds)

    f, inits, manual = fields2rs.convert(src, cls)
    if re.search(r'pub ' + parent_field + r': ', f) or re.search(r'\n {4,5}(?:public |protected |private )?[\w<>\[\], ?.@]+ ' + parent[0].lower() + parent[1:] + r'\s*[;=,]', src):
        # an own field named like the superclass part (WrapEffect.effect)
        parent_field = parent_field + '_base'
    inits = re.sub(r'(?<![:\w])Layer::', 'crate::graphics::layer::Layer::', inits)
    inits = re.sub(r'(?<![:\w])Pal::', 'crate::graphics::pal::Pal::', inits)
    inits = '\n'.join(re.sub(r'(Layer::\w+\s*[-+]\s*)(\d+)\b(?!\.)', r'\g<1>\2.0', l) for l in inits.splitlines())
    # `timerX = timers++`: a timer slot taken from the parent's counter, in declaration order (after the parent's
    # constructor, before this class's constructor body)
    timer_fields = re.findall(r'(\w+): Cell::new\(__TIMERS_PP__\)', inits)
    inits = inits.replace('__TIMERS_PP__', '0')
    # initializers reading other fields: the default value, then an assignment before the constructor body
    fieldref_stmts = []
    def _fr(m):
        fieldref_stmts.append(f'{m.group(1)} = {m.group(3)}')
        return f'{m.group(1)}: Cell::new({DEFAULTS.get(TYPES.get(m.group(1), ""), "Default::default()")}),'
    inits = re.sub(r'(\w+): (Cell)::new\(__FIELDREF__\((.*)\)\),$', _fr, inits, flags=re.M)
    timer_lines = []
    for tf in timer_fields:
        timer_lines.append(f'        this.{tf}.set(this.timers.get());')
        timer_lines.append('        this.timers.set(this.timers.get() + 1);')
    own = {fm.group(1) for fm in re.finditer(r'pub (\w+): ', f)}
    for fm in re.finditer(r'pub (\w+): (Cell|RefCell)<([^\n]*)>,', f):
        kinds[fm.group(1)] = fm.group(2)
        CUR_KINDS[fm.group(1)] = fm.group(2)
        # the class's own fields win over same-named fields of other classes
        TYPES[fm.group(1)] = fm.group(3)

    incomplete = [l.strip()[len('//JAVA-FIELD: '):] for l in manual.splitlines() if 'JAVA-FIELD' in l]

    # constructors (a class without one has the implicit `Cls() { super(); }`)
    if not re.search(r'\n {4,5}public ' + cls + r'\(', src):
        src = src.rstrip().rstrip('}') + '\n    public ' + cls + '(){\n        super();\n    }\n}\n'
    # instance initializer blocks: run after the field initializers, before the constructor body (after super())
    init_stmts = []
    for im in re.finditer(r'\n {4,5}\{\s*\n', src):
        ibody, _ = body_of(src, im.start() + im.group(0).index('{'))
        ibody = re.sub(r'/\*.*?\*/', '', ibody, flags=re.S)
        ibody = re.sub(r'//[^\n]*', '', ibody)
        init_stmts += split_statements(ibody)
    ctors = []
    for cm in re.finditer(r'\n {4,5}public ' + cls + r'\(([^)]*)\)\s*\{', src):
        params = [p.strip().rsplit(' ', 1) for p in cm.group(1).split(',') if p.strip()]
        body, _ = body_of(src, cm.end() - 1)
        # comments are not statements
        body = re.sub(r'/\*.*?\*/', '', body, flags=re.S)
        body = re.sub(r'//[^\n]*', '', body)
        stmts = split_statements(body)
        if not (stmts and stmts[0].startswith('this(')):
            if stmts and stmts[0].startswith('super('):
                stmts = stmts[:1] + init_stmts + stmts[1:]
            else:
                stmts = init_stmts + stmts
        ctors.append((params, stmts))

    # methods (for the header)
    methods = sorted({mm.group(1) for mm in re.finditer(r'\n    (?! )(?:public |protected |private )?(?:static )?(?:final )?(?:<[^>]+> )?[\w<>\[\], ?.]+ (\w+)\([^)]*\)\s*\{', src)}
                     - {cls, 'if', 'for', 'while', 'switch', 'return', 'new', 'catch', 'synchronized'})

    out_ctors = []
    skipped_ctors = []
    for params, stmts in ctors:
        rparams = []
        for t, n in params:
            if t not in PARAM:
                break
            rparams.append((snake(n), PARAM[t]))
        if len(rparams) != len(params):
            skipped_ctors.append(f'{cls}(' + ', '.join(f'{t} {n}' for t, n in params) + ')')
            continue
        sig = ', '.join(f'{n}: {t}' for n, t in rparams)
        jsig = f'{cls}(' + ', '.join(f'{t} {n}' for t, n in params) + ')'
        lines = []
        post = []
        call = None
        is_this_call = bool(stmts and stmts[0].startswith('this('))
        if not is_this_call:
            stmts = ([stmts[0]] if stmts and stmts[0].startswith('super(') else []) + [
                camel_of(x) for x in fieldref_stmts] + (stmts[1:] if stmts and stmts[0].startswith('super(') else stmts)
        if not is_this_call:
            lines += timer_lines
        for s in stmts:
            if '{' in s or re.match(r'(if|for|while|switch|try)\b', s):
                lines.append('        // PORT-INCOMPLETE: ' + re.sub(r'\s+', ' ', s))
                incomplete.append(f'{jsig}: {s}')
                continue
            sm = re.fullmatch(r'(super|this)\((.*)\)', s, re.S)
            if sm:
                args = split_args(sm.group(2))
                call = (sm.group(1), [value(a) if not re.fullmatch(r'\w+', a) or a in [p[1] for p in params] else value(a) for a in args], args)
                continue
            chain = re.fullmatch(r'((?:(?:this\.)?\w+\s*=\s*)+)(.+)', s, re.S)
            targets = re.findall(r'(?:this\.)?(\w+)\s*=', chain.group(1)) if chain else []
            if len(targets) > 1:
                for t in targets:
                    stmts_extra = f'{t} = {chain.group(2)}'
                    am2 = re.fullmatch(r'(\w+)\s*=\s*(.+)', stmts_extra, re.S)
                    fname = snake(am2.group(1))
                    v = value(am2.group(2))
                    if v is None or fname not in kinds:
                        lines.append(f'        // PORT-INCOMPLETE: {stmts_extra};')
                        incomplete.append(f'{jsig}: {stmts_extra}')
                    elif kinds[fname] == 'Cell':
                        lines.append(f'        this.{fname}.set({v});')
                    else:
                        lines.append(f'        *this.{fname}.borrow_mut() = {string_value(fname, v)};')
                continue
            cm2 = re.fullmatch(r'(?:this\.)?(\w+)\s*([|&+\-*/])=\s*(.+)', s, re.S)
            if cm2 and snake(cm2.group(1)) in kinds and kinds[snake(cm2.group(1))] == 'Cell':
                v = value(cm2.group(3).strip())
                if v is not None:
                    cf = snake(cm2.group(1))
                    lines.append(f'        this.{cf}.set(this.{cf}.get() {cm2.group(2)} {v});')
                    continue
            am = re.fullmatch(r'(?:this\.)?(\w+)\s*=\s*this', s)
            if am and snake(am.group(1)) in kinds:
                post.append(f'        b.{snake(am.group(1))}.set(Some(b as &dyn crate::world::block::BlockT));')
                continue
            am = re.fullmatch(r'(?:this\.)?(\w+)\s*=\s*(.+)', s, re.S)
            if am and not am.group(1)[0].isupper():
                fname = snake(am.group(1))
                pnames = {p[1]: snake(p[1]) for p in params}
                v = pnames.get(am.group(2).strip()) or value(am.group(2))
                ptype = dict((snake(n), PARAM.get(t, '')) for t, n in params).get(v, None) if v in pnames.values() else None
                if ptype is not None and TYPES.get(fname, '').startswith('Option<') and not ptype.startswith('Option<'):
                    v = f'Some({v})'
                if v is not None and TYPES.get(fname) == 'f32' and re.fullmatch(r'-?\d+', v):
                    v += '.0'
                if v is None or fname not in kinds:
                    lines.append(f'        // PORT-INCOMPLETE: {s};')
                    incomplete.append(f'{jsig}: {s}')
                    continue
                if TYPES.get(fname, '').startswith('Option<') and v != 'None' and not v.startswith('Some(') and not v.endswith('_opt()'):
                    v = f'Some({v})'
                if kinds[fname] == 'Cell':
                    lines.append(f'        this.{fname}.set({v});')
                else:
                    lines.append(f'        *this.{fname}.borrow_mut() = {string_value(fname, v)};')
                continue
            lines.append(f'        // PORT-INCOMPLETE: {s};')
            incomplete.append(f'{jsig}: {s}')
        out_ctors.append((rparams, jsig, call, lines, post))

    # the constructor that calls super(...) builds the part; this(...) delegates
    pieces = []
    least = min(len(c[0]) for c in out_ctors)
    def fn_suffix(rp):
        return '' if len(rp) == least else '_' + '_'.join(n for n, _ in rp[least:])
    for rparams, jsig, call, lines, post in out_ctors:
        names = [n for n, _ in rparams]
        fname = 'new' + fn_suffix(rparams)
        if call and call[0] == 'this':
            args = []
            for a in call[2]:
                a2 = snake(a) if a in [p[1] for p in [(t, n) for t, n in [(None, x) for x in names]]] else None
                args.append('None' if a == 'null' else snake(a) if re.fullmatch(r'\w+', a) and snake(a) in names else (value(a) or 'todo!()'))
            target_ctor = [c for c in out_ctors if len(c[0]) == len(args)][0]
            tsuf = fn_suffix(target_ctor[0])
            ps = ", ".join(f"{n}: {t}" for n, t in rparams)
            if lines:
                tail = ''.join(l + '\n' for l in lines) + '        this\n'
                pieces.append(f'    /// The fields and the constructor body of `{jsig}`.\n    pub fn new_part{fname[3:]}({ps}) -> {cls} {{\n        let this = Self::new_part{tsuf}({", ".join(args)});\n{tail}    }}\n\n'
                              f'    /// `{jsig}`\n    pub fn {fname}({ps}) -> &\'static {cls} {{\n        let this = Self::new{tsuf}({", ".join(args)});\n{tail}    }}\n')
            else:
                pieces.append(f'    /// The fields and the constructor body of `{jsig}`.\n    pub fn new_part{fname[3:]}({ps}) -> {cls} {{\n        Self::new_part{tsuf}({", ".join(args)})\n    }}\n\n'
                              f'    /// `{jsig}`\n    pub fn {fname}({ps}) -> &\'static {cls} {{\n        Self::new{tsuf}({", ".join(args)})\n    }}\n')
            continue
        sargs = []
        if call:
            for a in call[2]:
                sargs.append('None' if a == 'null' else snake(a) if re.fullmatch(r'\w+', a) and snake(a) in names else (value(a) or 'todo!()'))
        part = 'new_part' + fname[3:]
        pfn = part_fn(ppath, len(sargs)) if call else 'new_part'
        # int literals given to float parameters of the parent constructor
        ptypes = next((c for c, _ in ctor_names(ppath) if len(c) == len(sargs)), [])
        for i, (pt, _) in enumerate(ptypes):
            if pt == 'float' and i < len(sargs) and re.fullmatch(r'-?\d+', sargs[i]):
                sargs[i] += '.0'
        ps = ", ".join(f"{n}: {t}" for n, t in rparams)
        init_lines = ''.join(f'{l}\n' for l in inits.strip('\n').splitlines() if l.strip() and not l.startswith('//'))
        struct = f'{cls} {{\n            {parent_field}: {parent}::{pfn}({", ".join(sargs)}),\n{init_lines}'
        if lines:
            body = f'        let this = {struct}        }};\n' + ''.join(l + '\n' for l in lines) + '        this\n'
        else:
            body = f'        {struct}        }}\n'
        pieces.append(
            f'    /// The fields and the constructor body of `{jsig}`.\n    pub fn {part}({ps}) -> {cls} {{\n{body}    }}\n\n'
            f'    /// `{jsig}`\n    pub fn {fname}({ps}) -> &\'static {cls} {{\n' +
            (f'        leak(Self::{part}({", ".join(names)}))\n    }}\n' if not fam[2] and not post else
             f'        let b = leak(Self::{part}({", ".join(names)}));\n' + (f'        {fam[2]};\n' if fam[2] else '') + ''.join(l + '\n' for l in post) + '        b\n    }\n'))

    header = f'// port of: {os.path.relpath(path, os.path.dirname(RS))}\n\n'
    todo = [m for m in methods]
    inc = []
    if todo:
        inc.append('methods ' + ', '.join(todo))
    if skipped_ctors:
        inc.append('constructors ' + ', '.join(skipped_ctors))
    if incomplete:
        inc.append('; '.join(dict.fromkeys(incomplete)))
    if inc:
        text = 'PORT-INCOMPLETE: skeleton (fields and constructors). Missing: ' + '. '.join(inc) + '.'
        text = re.sub(r'\s+', ' ', text)
        words, line = text.split(' '), '//'
        for w in words:
            if len(line) + len(w) + 1 > 118:
                header += line + '\n'
                line = '//'
            line += ' ' + w
        header += line + '\n\n'
    text_all = f + inits + ''.join(''.join(l) for _, _, _, l, _ in out_ctors)
    cells = [c for c in ('Cell', 'RefCell') if re.search(r'\b' + c + r'(::|<)', text_all)]
    uses = []
    if cells:
        uses += ['use std::cell::' + (cells[0] if len(cells) == 1 else '{' + ', '.join(cells) + '}') + ';', '']
    arc = [u for u, t in (('use arc_core::graphics::color::Color;', 'Color'), ('use arc_core::graphics::g2d::texture_region::TextureRegion;', 'TextureRegion')) if re.search(r'\b' + t + r'\b', text_all)]
    if arc:
        uses += arc + ['']
    uses += ([] if 'leak' in ''.join(fam[3]) else ['use crate::ctype::content::{leak, ContentVt};']) + fam[3]
    if not any(u.endswith('::' + parent + ';') or re.search(r'[{,]\s*' + parent + r'\s*[,}]', u) for u in fam[3]):
        uses.append(f'use {pmod}::{parent};')
        # the family root is only imported when it is the superclass (or used by the family macros' arguments)
        if family not in ('Block', 'UnitType', 'BulletType'):
            uses = [re.sub(r'(?<=[{ ])' + family + r', ', '', u) if u.startswith('use ') and '{' in u else u for u in uses]
    pkg = os.path.relpath(path, JAVA)[:-5].replace('/', '.')
    body = '\n'.join(uses) + f'''

/// `{cls}`
{fam[4]}pub struct {cls} {{
    pub {parent_field}: {parent},
{f.strip(chr(10))}
}}

impl std::ops::Deref for {cls} {{
    type Target = {parent};

    fn deref(&self) -> &{parent} {{
        &self.{parent_field}
    }}
}}

{fam[0].format(cls=cls, pf=parent_field)}

impl {cls} {{
{fam[1].format(pkg=pkg, parent=parent) + chr(10) if fam[1] else ''}{chr(10).join(consts) + chr(10) + chr(10) if consts else ''}
{chr(10).join(pieces)}}}
'''
    return header + body, None


if __name__ == '__main__':
    path = sys.argv[1]
    text, err = convert(path)
    if err:
        print(f'{path}: {err}', file=sys.stderr)
        sys.exit(1)
    if '--write' in sys.argv:
        out = rust_path(path)
        os.makedirs(os.path.dirname(out), exist_ok=True)
        open(out, 'w').write(text)
        print(out)
    else:
        print(text)
