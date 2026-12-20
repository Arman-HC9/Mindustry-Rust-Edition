#!/usr/bin/env python3
"""Draft of the Rust fields of a Java class (struct fields + `new_part` initializers), for content/scene-like classes
whose shared objects use interior mutability: Copy types in `Cell`, others in `RefCell`, `@Nullable` as `Option`.
Only the class's own instance fields at member depth (4 spaces) are read. Types it does not know are emitted as
`//JAVA-FIELD:` lines to port by hand.
Usage: tools/fields2rs.py File.java [ClassName]"""
import re, sys

def snake(n):
    return re.sub(r'(?<=[a-z0-9])([A-Z])', r'_\1', n).lower()

PRIM = {'boolean': 'bool', 'int': 'i32', 'float': 'f32', 'double': 'f64', 'long': 'i64', 'short': 'i16', 'byte': 'i8', 'char': 'u16'}
COPY = {'Color': 'Color', 'Vec2': 'Vec2', 'Rect': 'Rect'}
CONTENT = {'Item': "&'static crate::type_::item::Item", 'Liquid': "&'static dyn crate::type_::liquid::LiquidT", 'Team': "&'static crate::game::team::Team"}
def _fx(holder, name):
    if holder != 'Fx':
        return None
    return f'crate::content::fx::Fx::{snake(name)}().this()'

def _sound(holder, name):
    if holder != 'Sounds':
        return None
    return f'crate::gen_::Sounds::{name}()'

def _status(holder, name):
    if holder != 'StatusEffects':
        return None
    return f'crate::content::status_effects::StatusEffects::{snake(name)}_opt()'

def _bullets(holder, name):
    if holder != 'Bullets':
        return None
    return f'crate::content::bullets::Bullets::{snake(name)}_opt()'

def _interp(holder, name):
    if holder != 'Interp':
        return None
    return f'&arc_core::math::interp::{name}'

def _blending(holder, name):
    return f'arc_core::graphics::blending::Blending::{name}' if holder == 'Blending' else None


def _progress(holder, name):
    return f'crate::entities::part::draw_part::PartProgress::{snake(name)}()' if holder == 'PartProgress' else None


# Java type -> (Rust type, cell, init of `Holder.name`)
SPECIAL = {
    'Blending': ('arc_core::graphics::blending::Blending', 'Cell', _blending),
    'PartProgress': ('crate::entities::part::draw_part::PartProgress', 'RefCell', _progress),
    'DrawBlock': ("&'static dyn crate::world::draw::draw_block::DrawBlockT", 'Cell', None),
    'Effect[]': ("Vec<&'static dyn crate::entities::effect_class::EffectT>", 'RefCell', None),
    'DrawBlock[]': ("Vec<&'static dyn crate::world::draw::draw_block::DrawBlockT>", 'RefCell', None),
    'DrawPart[]': ("Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>", 'RefCell', None),
    'Seq<DrawPart>': ("Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>", 'RefCell', None),
    'Effect': ("&'static dyn crate::entities::effect_class::EffectT", 'Cell', _fx),
    'Sound': ('std::sync::Arc<arc_core::audio::sound::Sound>', 'RefCell', _sound),
    # non-null in Java, but null before the content is loaded
    'StatusEffect': ("Option<&'static crate::type_::status_effect::StatusEffect>", 'Cell', _status),
    'BulletType': ("Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>", 'Cell', _bullets),
    'UnitType': ("Option<&'static dyn crate::type_::unit_type::UnitTypeT>", 'Cell', None),
    'Block': ("Option<&'static dyn crate::world::block::BlockT>", 'Cell', None),
    'Interp': ("&'static dyn arc_core::math::interp::Interp", 'Cell', _interp),
}

# class name -> Rust path of the class (set by tools/block2rs.py), for `new X()` initializers
NEW_RESOLVER = None

DEFAULT = {'bool': 'false', 'i32': '0', 'f32': '0.0', 'f64': '0.0', 'i64': '0', 'i16': '0', 'i8': '0', 'u16': '0'}

RUST_WORDS = {'as', 'f32', 'f64', 'i32', 'i64', 'i16', 'i8', 'true', 'false', 'let', 'mut', 'c', 'crate', 'arc_core',
              'set_a', 'mul_f', 'value_of', 'rgbaf', 'rgbf', 'new', 'this', 'Some', 'None'}


def lit(v, ty):
    r = lit_(v, ty)
    code = re.sub(r'"[^"]*"', '', r)
    for m in re.finditer(r'(?<![:\w.])([a-z][A-Za-z0-9_]*)\b(?!\s*[(:!])', code):
        if m.group(1) not in RUST_WORDS:
            # another field of the object: assigned after the fields exist (see tools/block2rs.py)
            return f'__FIELDREF__({v.strip()})'
    return r


def lit_(v, ty):
    v = v.strip()
    if re.fullmatch(r'timers\s*\+\+', v):
        return '__TIMERS_PP__'
    v = re.sub(r'(?<![\w.])(\d+\.\d*|\d*\.\d+|\d+)[fFdD]\b', lambda m: m.group(1) if '.' in m.group(1) else m.group(1) + '.0', v)
    if ty in ('f32', 'f64') and re.fullmatch(r'-?\d+', v): v += '.0'
    # a float expression: Java promotes its int literals (except in an integer division of two int literals)
    if ty in ('f32', 'f64'):
        if re.search(r'\d\.\d', v):
            v = re.sub(r'(?<![\w.])(\d+)\s*/\s*(\d+)(?![\w.])', r'(\1 / \2) as f32', v)
            v = re.sub(r'(?<![\w.(])(\d+)(?![\w.)])', r'\1.0', v)
        elif re.fullmatch(r'[\d\s+\-*()]+', v) and not re.fullmatch(r'-?\d+', v):
            v = f'({v}) as f32'
    v = re.sub(r'\bColor\.valueOf\(', 'Color::value_of(', v)
    v = re.sub(r'\bColor\.(\w+)(\.cpy\(\))?', r'Color::\1', v)
    v = re.sub(r'\bPal\.(\w+)(\.cpy\(\))?', r'Pal::\1', v)
    v = re.sub(r'\bnew Color\(\)', 'Color::new()', v)
    v = re.sub(r'\bnew Color\(([^,()]+),([^,()]+),([^,()]+),([^,()]+)\)', r'Color::rgbaf(\1,\2,\3,\4)', v)
    v = re.sub(r'\bnew Color\(([^,()]+),([^,()]+),([^,()]+)\)', r'Color::rgbf(\1,\2,\3)', v)
    v = re.sub(r'\bVars\.(\w+)', r'Vars::\1', v)
    v = re.sub(r'\bFloat\.POSITIVE_INFINITY\b', 'f32::INFINITY', v)
    v = re.sub(r'\bFloat\.NEGATIVE_INFINITY\b', 'f32::NEG_INFINITY', v)
    v = re.sub(r'\bFloat\.MAX_VALUE\b', 'f32::MAX', v)
    v = re.sub(r'\bInteger\.MAX_VALUE\b', 'i32::MAX', v)
    v = re.sub(r'\bMathf\.PI\b', 'arc_core::math::mathf::PI', v)
    v = re.sub(r'\bLayer\.(\w+)', r'Layer::\1', v)
    v = re.sub(r'\bEnv\.(\w+)', r'Env::\1', v)
    v = re.sub(r'(\w+)\.(\w+)\b', lambda m: m.group(0) if (m.group(1)[0].islower() or m.group(1)[0].isdigit()) else m.group(1) + '::' + m.group(2), v)
    # Color constructors take floats
    v = re.sub(r'Color::rgb(a?)f\(([^)]*)\)', lambda m: f'Color::rgb{m.group(1)}f(' + ', '.join(x.strip() + ('.0' if re.fullmatch(r'-?\d+', x.strip()) else '') for x in m.group(2).split(',')) + ')', v)
    # Color methods returning the (mutated) color
    v = re.sub(r'^((?:arc_core::graphics::color::)?Color::(?:value_of\("\w+"\)|\w+)|(?:crate::graphics::pal::)?Pal::\w+)\.a\(([^)]*)\)$', r'{ let mut c = \1; c.set_a(\2); c }', v)
    v = re.sub(r'^((?:arc_core::graphics::color::)?Color::\w+|(?:crate::graphics::pal::)?Pal::\w+)\.mul\(([^),]*)\)$', r'{ let mut c = \1; c.mul_f(\2); c }', v)
    v = re.sub(r'(?<![:\w])Env::', 'crate::world::meta::env::Env::', v)
    v = re.sub(r'(?<![:\w])BuildingCacheLayer::', 'crate::graphics::building_cache_layer::BuildingCacheLayer::', v)
    floaty = ty in ('f32', 'f64') or (ty is None and re.search(r'\d\.\d', v))
    v = re.sub(r'(?<![:\w.])tilesize\b', '(crate::vars::Vars::tilesize as f32)' if floaty else 'crate::vars::Vars::tilesize', v)
    return v

def join_multiline(src):
    """Joins field declarations spread over several lines (`float a = 1f,\n /** doc */\n b = 2f;`) into one line,
    keeping the doc comment of each declarator after the first: {name: [doc lines]}."""
    lines = src.splitlines()
    out, docs = [], {}
    i = 0
    start = re.compile(r'^ {4,5}(?=\S)(public |protected |private )?((?:final |transient |static |@\w+(?:\([^)]*\))? )*)[\w<>\[\], ?.]+? \w+(\s*=\s*[^;]*)?,\s*$')
    while i < len(lines):
        l = lines[i]
        if start.match(l) and '(' not in l.split('=')[0]:
            cur = l.rstrip()
            pending = []
            i += 1
            while i < len(lines):
                t = lines[i].strip()
                i += 1
                if t.startswith('/**') or t.startswith('*') or t.startswith('//'):
                    tt = t.strip('/*').strip()
                    if tt:
                        pending.append(tt)
                    continue
                m = re.match(r'(\w+)', t)
                if m and pending:
                    docs[m.group(1)] = pending
                pending = []
                cur += ' ' + t
                if t.endswith(';'):
                    break
            out.append(cur)
        else:
            out.append(l)
            i += 1
    return '\n'.join(out), docs

def split_top(s):
    """Split declarators at the commas outside brackets."""
    out, depth, cur = [], 0, ''
    for ch in s:
        if ch in '([{':
            depth += 1
        elif ch in ')]}':
            depth -= 1
        if ch == ',' and depth == 0:
            out.append(cur)
            cur = ''
        else:
            cur += ch
    out.append(cur)
    return out

def convert(src, cls=None):
    if cls:
        start = src.index('class ' + cls)
        src = src[start:]
    fields, inits, manual = [], [], []
    doc = []
    src, decl_docs = join_multiline(src)
    for line in src.splitlines():
        s = line.rstrip()
        if re.match(r'^    /\*\*', s) or re.match(r'^     \*', s) or re.match(r'^    \*/', s):
            t = s.strip().strip('/*').strip()
            if s.strip().startswith('/**') and s.strip().endswith('*/'):
                doc = [t] if t else []
            elif s.strip().startswith('/**'):
                doc = [t] if t else []
            elif t:
                doc.append(t)
            continue
        m = re.match(r'^ {4,5}(?=\S)(public |protected |private )?((?:final |transient |static |@\w+(?:\([^)]*\))? )*)([\w<>\[\], ?.]+?) (\w+(?:\s*=\s*[^;]+)?(?:,\s*\w+(?:\s*=\s*[^;]+)?)*);(\s*//.*)?$', s)
        if not m or 'static' in m.group(2) or '(' in m.group(3):
            if s.strip() and not s.strip().startswith('//') and not s.startswith('        '):
                doc = []
            continue
        mods, jty = m.group(2), m.group(3).strip()
        nullable = '@Nullable' in mods or '@Nullable' in (m.group(1) or '')
        decls = split_top(m.group(4))
        for d in decls:
            dm = re.match(r'(\w+)\s*(?:=\s*(.*))?$', d.strip(), re.S)
            if not dm:
                manual.append(f'    //JAVA-FIELD: {s.strip()}')
                break
            name, init = dm.group(1), (dm.group(2) or '').strip()
            rn = snake(name)
            ty = PRIM.get(jty) or COPY.get(jty) or CONTENT.get(jty)
            cell = 'Cell'
            if jty == 'String':
                ty, cell = 'String', 'RefCell'
            elif jty == 'TextureRegion':
                ty, cell = 'TextureRegion', 'RefCell'
            cm_ = re.fullmatch(r'(Items|Liquids)\.(\w+)', init or '')
            if jty in ('Item', 'Liquid') and cm_:
                hmod = 'items' if cm_.group(1) == 'Items' else 'liquids'
                for dl in doc:
                    fields.append(f'    /// {dl}')
                tyr = CONTENT[jty]
                # non-null in Java, but null before the content is loaded
                fields.append(f'    pub {rn}: Cell<Option<{tyr}>>,')
                inits.append(f'            {rn}: Cell::new(crate::content::{hmod}::{cm_.group(1)}::{snake(cm_.group(2))}_opt()),')
                continue
            special = SPECIAL.get(jty)
            # an object field without initializer is null in Java
            if special is not None and not init and special[1] == 'Cell' and not special[0].startswith(('Option', 'Vec')):
                nullable = True
            if special is not None and nullable and not special[0].startswith('Option'):
                special = (f'Option<{special[0]}>', special[1], (lambda f: (lambda h, n: (lambda r: None if r is None else f'Some({r})')(f(h, n))))(special[2]) if special[2] else None)
            if jty == 'ShootPattern' and init == 'new ShootPattern()':
                for dl in doc:
                    fields.append(f'    /// {dl}')
                fields.append(f"    pub {rn}: Cell<&'static dyn crate::entities::pattern::shoot_pattern::ShootPatternT>,")
                inits.append(f'            {rn}: Cell::new(crate::entities::pattern::shoot_pattern::ShootPattern::new()),')
                continue
            if special is not None:
                sty, scell, sinit = special
                sm = re.fullmatch(r'(\w+)\.(\w+)', init) if init else None
                nm = re.fullmatch(r'new (\w+)\(\)', init) if init else None
                if init in ('', 'null') or nullable and init in ('', 'null'):
                    val = 'None' if sty.startswith('Option') else None
                elif sm and sinit:
                    val = sinit(sm.group(1), sm.group(2))
                elif sty.startswith('Vec<') and init in ('{}', 'new Seq<>()') or (init and re.fullmatch(r'new \w+\[0\]', init)):
                    val = 'Vec::new()'
                elif nm and NEW_RESOLVER is not None and NEW_RESOLVER(nm.group(1)):
                    val = NEW_RESOLVER(nm.group(1)) + '::new()'
                    if sty.startswith('Option'):
                        val = f'Some({val})'
                else:
                    val = None
                if val is None:
                    manual.append(f'    //JAVA-FIELD: {s.strip()}')
                    continue
                for dl in doc:
                    fields.append(f'    /// {dl}')
                fields.append(f'    pub {rn}: {scell}<{sty}>,')
                inits.append(f'            {rn}: {scell}::new({val}),')
                continue
            if ty is None:
                manual.append(f'    //JAVA-FIELD: {s.strip()}')
                continue
            if nullable or (init == '' and (ty.startswith('&') or jty == 'String' and False)):
                if ty.startswith('&') or nullable:
                    rty = f'Option<{ty}>'
                else:
                    rty = ty
            else:
                rty = ty
            for dl in (decl_docs.get(name) or doc):
                fields.append(f'    /// {dl}')
            fields.append(f'    pub {rn}: {cell}<{rty}>,')
            if init == '' or init == 'null':
                val = 'None' if rty.startswith('Option') else (DEFAULT.get(ty) or ('String::new()' if ty == 'String' else ('Color::new()' if ty == 'Color' else 'Default::default()')))
            else:
                val = lit(init, ty)
                if ty == 'String' and not val.startswith('String'): val = f'String::from({val})'
                if rty.startswith('Option'): val = f'Some({val})'
            inits.append(f'            {rn}: {cell}::new({val}),')
        doc = []
    return '\n'.join(fields), '\n'.join(inits), '\n'.join(manual)

if __name__ == '__main__':
    f, i, m = convert(open(sys.argv[1]).read(), sys.argv[2] if len(sys.argv) > 2 else None)
    print('// ---- fields\n' + f + '\n// ---- new_part\n' + i + '\n// ---- manual\n' + m)
