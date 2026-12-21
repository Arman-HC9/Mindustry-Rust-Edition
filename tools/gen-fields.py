#!/usr/bin/env python3
"""Generates `mindustry/core/src/mod_/class_tables.rs`: the reflection of the content classes used by `ContentParser`.

Java's ContentParser sets fields by reflection (`Json.readFields`). The Rust structs keep the Java field names in snake_case, inside
`Cell`/`RefCell`, and embed their superclass (`Deref`). For every struct that has a Java counterpart this script emits
  - `impl FieldTable`: a `match` on the Java field name (taken from the Java source) calling `JsonSlot::set_json`, and the
    superclass link (`parent`), so that `read_fields` walks the class hierarchy like `Json.getFields`;
  - the factory table that replaces `ClassMap.classes` (simple name -> constructor), grouped by family.
It also gives the full Java class names and the fields that must not stay null (`checkNullFields`), which the error messages need.
Usage (from mindustry-rs/): python3 tools/gen-fields.py [--report]
"""
import os, re, sys, collections

RS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
P = os.path.dirname(RS)
JAVA = os.path.join(P, "Mindustry-160.8/core/src/")
SRC = os.path.join(RS, "mindustry/core/src/")
OUT = os.path.join(SRC, "mod_/class_tables.rs")

# Rust field types that cannot be set from JSON (runtime state, callbacks, graphics handles filled by load()).
SKIP_TYPE = re.compile(r"fn\(|Box<dyn|Rc<dyn Fn|Rc<dyn crate::gen_::(Player|Unit|Building)c|Rc<Tile>|Rc<crate::world::tile::Tile>|Shader|Weak<|ThreadOwned|Mesh|FrameBuffer|Texture\b|Pixmap")
SKIP_FIELD = {"minfo", "id", "stats", "outer", "removed"}


# The fields without `@Nullable` that are null in a new object (or in a new content before `init`/`load`), as the original game reports them:
# `checkNullFields` on an instance of every class of `ClassMap`.
NULL_FIELDS = {
    "ConsumeLiquid": ["liquid"], "DrawLiquidRegion": ["drawLiquid"], "DrawLiquidTile": ["drawLiquid"], "LiquidBulletType": ["liquid"],
    "LiquidRegenAbility": ["liquid"], "NoiseEffect": ["tex"], "PayloadAmmoTurret": ["ammoKeys"], "PowerTurret": ["shootType"],
    "Separator": ["results"], "ShootMulti": ["source"], "SoundEffect": ["effect"], "SpawnDeathAbility": ["unit"],
    "StatusFieldAbility": ["effect"], "TiledFloor": ["sizedRegions"], "TiledWall": ["sizedRegions"], "UnitSpawnAbility": ["unit"],
}

SKIPPED = collections.defaultdict(list)
ENUMS = {}  # short name -> rust path (java_enum! enums of arc-core and core)


def scan_enums():
    for base, prefix in ((os.path.join(RS, "arc/arc-core/src/"), "arc_core::"), (SRC, "crate::")):
        for root, _, files in os.walk(base):
            for f in files:
                if not f.endswith(".rs"):
                    continue
                p = os.path.join(root, f)
                t = open(p, encoding="utf-8").read()
                if "java_enum!" not in t:
                    continue
                mod = prefix + os.path.relpath(p, base)[:-3].replace("/", "::")
                for m in re.finditer(r"java_enum!\s*\{[^{}]*?\benum\s+(\w+)\s*\{", t, re.S):
                    ENUMS.setdefault(m.group(1), mod + "::" + m.group(1))


CLASSES = {"String": "java.lang.String"}  # simple name -> `Class.getName()` of the Java classes


def scan_classes():
    """The full name of every Java class of the game and of Arc (`package.Outer$Inner`)."""
    token = re.compile(r"//[^\n]*|/\*.*?\*/|\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])+'|\b(?:class|interface|enum|record)\s+([A-Z]\w*)|[{}]", re.S)
    for base in (os.path.join(P, "Arc-160.8/arc-core/src"), JAVA):
        for root, _, files in sorted(os.walk(base)):
            for f in sorted(files):
                if not f.endswith(".java"):
                    continue
                with open(os.path.join(root, f), encoding="utf-8") as fh:
                    src = fh.read()
                package = re.search(r"^package ([\w.]+);", src, re.M)
                stack, pending = [], None
                for m in token.finditer(src):
                    if m.group(1):
                        pending = m.group(1)
                    elif m.group(0) == "{":
                        stack.append(pending)
                        if pending:
                            full = (package.group(1) + "." if package else "") + "$".join(n for n in stack if n)
                            if pending not in CLASSES or len(full.split("$")) < len(CLASSES[pending].split("$")):
                                CLASSES[pending] = full
                        pending = None
                    elif m.group(0) == "}" and stack:
                        stack.pop()


PRIMS = {"f64", "CampaignRules", "PartParams", "UnitPlan", "AssemblerUnitPlan", "UnitEngine", "PartMove", "PayloadStack", "Sortf", "f32", "i32", "i16", "i64", "i8", "bool", "String", "Color", "Vec2", "Vec3", "TextureRegion", "Blending", "ItemStack", "LiquidStack", "PartProgress", "Attribute", "Attributes", "Rect"}
REFS = {"CacheLayerT", "ConsumeT", "BlockT", "LiquidT", "UnitTypeT", "EffectT", "BulletTypeT", "DrawBlockT", "DrawPartT", "AbilityT", "WeaponT", "ShootPatternT", "Interp", "UnlockableT", "PlanetGeneratorT"}
STATIC_REFS = {"Item", "StatusEffect", "Attribute", "BuildVisibility", "Team", "UnitCommand", "UnitStance", "Planet", "SectorPreset", "MassDriverBolt"}
COLLECTIONS = {"ObjectFloatMap<&Item>", "ObjectSet<&StatusEffect>"}
NO_PATCH = collections.defaultdict(list)  # class -> its fields annotated with @NoPatch
JAVA_TYPES = collections.defaultdict(dict)  # class -> field -> (type without its parameters, @Nullable)


def norm(t):
    t = t.replace("'static ", "").replace("'static", "")
    t = re.sub(r"\b(?:[a-z_][a-z0-9_]*::)+", "", t)
    return re.sub(r",([)>])", r"\1", t.replace(" ", ""))


def split_tuple(t):
    """`(A,B)` → (A, B) at the top level."""
    if not (t.startswith("(") and t.endswith(")")):
        return None
    inner, depth, cut = t[1:-1], 0, None
    for i, ch in enumerate(inner):
        if ch in "<([":
            depth += 1
        elif ch in ">)]":
            depth -= 1
        elif ch == "," and depth == 0:
            cut = i
    return None if cut is None else (inner[:cut], inner[cut + 1:])


def is_map_entries(t):
    m = re.fullmatch(r"(?:Ref)?Cell<Vec<(\(.*\))>>", norm(t))
    if not m:
        return False
    kv = split_tuple(m.group(1))
    return bool(kv) and supported(kv[0]) and supported(kv[1])


def supported(t):
    t = norm(t)
    if is_map_entries("RefCell<%s>" % t):
        return True
    m = re.fullmatch(r"(?:Option|Vec)<(.+)>", t)
    if m:
        return supported(m.group(1))
    m = re.fullmatch(r"(?:Ref)?Cell<EnumSet<(\w+)>>", t) or re.fullmatch(r"EnumSet<(\w+)>", t)
    if m and m.group(1) in ENUMS:
        return True
    if t in PRIMS or t in ENUMS or t in COLLECTIONS:
        return True
    m = re.fullmatch(r"&dyn(\w+)", t) or re.fullmatch(r"&\(dyn(\w+)\)", t)
    if m and m.group(1) in REFS:
        return True
    m = re.fullmatch(r"&(\w+)", t)
    if m and m.group(1) in STATIC_REFS:
        return True
    if t in ("Arc<Sound>", "Arc<Music>", "Rc<Schematic>"):
        return True
    return False


def snake(n):
    s = re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", n)
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", s)
    return s.lower()


KEYWORDS = {"type", "struct", "mod", "async", "ref", "move", "box", "match", "loop", "fn", "static", "where", "use", "in", "as", "impl", "trait", "enum", "unsafe", "dyn", "abstract", "final", "override", "become", "do", "priv", "typeof", "unsized", "virtual", "yield", "try", "macro", "gen"}


def rs_names(java_name):
    n = snake(java_name)
    return [n, n + "_"] if n in KEYWORDS or True else [n]


# ---- Rust index: java path -> (rust file, text)
def index_rust():
    idx = {}
    for root, _, files in os.walk(SRC):
        for f in files:
            if not f.endswith(".rs"):
                continue
            p = os.path.join(root, f)
            with open(p, encoding="utf-8") as fh:
                t = fh.read()
            m = re.match(r"// port of: (\S+)", t)
            if m:
                idx[m.group(1)] = (p, t)
    return idx


def rust_module_path(p):
    rel = os.path.relpath(p, SRC)[:-3].replace("/", "::")
    return "crate::" + rel


def parse_struct(text, name):
    m = re.search(r"pub struct %s\s*(?:<[^>]*>)?\s*\{(.*?)\n\}" % name, text, re.S)
    if not m:
        return None
    # comments and attributes out, then one declaration per top-level comma (a declaration may span several lines)
    body = re.sub(r"^\s*(?://.*|#\[.*\])$", "", m.group(1), flags=re.M)
    body = re.sub(r"\s//.*$", "", body, flags=re.M)
    fields, depth, cur = [], 0, ""
    for ch in body.replace("->", "\0") + ",":
        if ch in "<([{":
            depth += 1
        elif ch in ">)]}":
            depth -= 1
        if ch == "," and depth == 0:
            fm = re.fullmatch(r"\s*pub (\w+)\s*:\s*(.+?)\s*", cur.replace("\0", "->"), re.S)
            if fm:
                fields.append((fm.group(1), re.sub(r"\s+", " ", fm.group(2)).replace("< ", "<").replace(", >", ">").replace(",>", ">").replace(" >", ">")))
            cur = ""
        else:
            cur += ch
    return fields


def deref_of(text, name):
    m = re.search(r"impl std::ops::Deref for %s\s*\{\s*type Target = ([\w:<>]+);\s*fn deref\(&self\) -> &[\w:<>]+ \{\s*&self\.(\w+)\s*\}" % name, text, re.S)
    return (m.group(1), m.group(2)) if m else None


# ---- Java fields (own, non-static, non-transient)
def java_fields(path, cls):
    try:
        with open(path, encoding="utf-8") as fh:
            src = fh.read()
    except OSError:
        return None
    m = re.search(r"\b(?:class|interface|enum)\s+%s\b[^{]*\{" % cls, src)
    if not m:
        return None
    # `@NoPatch` on the class covers all of its fields
    class_no_patch = bool(re.search(r"@NoPatch\s*(?:public|protected|abstract|final|\s)*$", src[:m.start()]))
    i = m.end()
    depth = 1
    body = []
    cur = []
    # collect depth-1 text, dropping nested bodies, strings and comments
    n = len(src)
    in_str = None
    while i < n and depth > 0:
        c = src[i]
        two = src[i:i + 2]
        if in_str:
            if c == "\\":
                i += 2
                continue
            if c == in_str:
                in_str = None
            i += 1
            continue
        if two == "//":
            j = src.find("\n", i)
            i = n if j < 0 else j
            continue
        if two == "/*":
            j = src.find("*/", i)
            i = n if j < 0 else j + 2
            continue
        if c in "\"'":
            in_str = c
            i += 1
            continue
        if c == "{":
            depth += 1
            if depth == 2:
                cur.append("{}")
            i += 1
            continue
        if c == "}":
            depth -= 1
            i += 1
            # the body of a method or of a nested class ends a declaration, an initializer does not
            if depth == 1 and "=" not in re.sub(r"\([^()]*\)", "", "".join(cur).rsplit(";", 1)[-1]):
                cur.append(";")
            continue
        if depth == 1:
            cur.append(c)
        i += 1
    text = "".join(cur)
    fields = []
    for stmt in text.split(";"):
        s = stmt.replace("{}", " ").strip()
        no_patch = class_no_patch or "@NoPatch" in s
        nullable = "@Nullable" in s
        s = re.sub(r"@\w+(\([^)]*\))?\s*", "", s)
        if not s:
            continue
        # split the declarators at top-level commas (initializers may contain commas inside brackets)
        while re.search(r"<[^<>]*>", s):
            s = re.sub(r"<[^<>]*>", "", s)
        pieces, depth, cur_p = [], 0, ""
        for ch in s:
            if ch in "([{":
                depth += 1
            elif ch in ")]}":
                depth -= 1
            if ch == "," and depth == 0:
                pieces.append(cur_p)
                cur_p = ""
            else:
                cur_p += ch
        pieces.append(cur_p)
        first = pieces[0]
        eq = first.find("=")
        head = first if eq < 0 else first[:eq]
        if "(" in head:
            continue
        mods = re.match(r"((?:(?:public|protected|private|static|final|transient|volatile)\s+)*)(.*)$", head.strip(), re.S)
        modifiers, rest = mods.group(1), mods.group(2)
        if "static" in modifiers or "transient" in modifiers:
            continue
        parts = rest.rsplit(None, 1)
        if len(parts) != 2:
            continue
        names = [parts[1]]
        for other in pieces[1:]:
            o = other.split("=")[0].strip()
            names.append(o)
        for nm in names:
            if re.fullmatch(r"[A-Za-z_]\w*", nm):
                fields.append(nm)
                JAVA_TYPES[cls][nm] = (parts[0], nullable)
                if no_patch:
                    NO_PATCH[cls].append(nm)
    return fields


def classmap():
    t = open(os.path.join(JAVA, "mindustry/mod/ClassMap.java")).read()
    return re.findall(r'classes.put\("(\w+)", ([\w.]+)\.class\)', t)


def main():
    report = "--report" in sys.argv
    scan_enums()
    scan_classes()
    ridx = index_rust()
    out = []
    emitted = {}
    tables = {}
    # every ported Java file that declares a struct with the same name as the class
    for jpath, (rp, text) in sorted(ridx.items()):
        if "mindustry/core/src/mindustry/" not in jpath and "Mindustry-160.8/core/src/mindustry/" not in jpath:
            continue
        cls = os.path.basename(jpath)[:-5]
        rel = os.path.relpath(rp, SRC)
        if not re.match(r"(world/|type_/|ctype/|entities/(bullet|part|abilities|pattern|effect)|content/|game/objectives|maps/generators/(basic|planet|blank_planet)_generator|maps/planet/asteroid)", rel) and rel != "entities/effect_class.rs":
            continue
        fields = parse_struct(text, cls)
        if fields is None:
            continue
        jf = java_fields(os.path.join(P, jpath), cls)
        if jf is None:
            continue
        tables[cls] = (rp, text, fields, jf, jpath)

    lines = []
    ok_structs = {}
    every_of = {}
    for cls, (rp, text, fields, jf, jpath) in sorted(tables.items()):
        modpath = rust_module_path(rp)
        arms = []
        getters = []
        every = []
        rf = {n: t for n, t in fields}
        for jn in jf:
            if jn in SKIP_FIELD:
                continue
            rn = None
            for cand in (snake(jn), snake(jn) + "_"):
                if cand in rf:
                    rn = cand
                    break
            if rn is None:
                continue
            t = rf[rn].replace("std::cell::", "")
            every.append((jn, rn))
            if not (t.startswith("Cell<") or t.startswith("RefCell<")):
                continue
            if SKIP_TYPE.search(t) or not supported(re.sub(r"^(?:Ref)?Cell<(.*)>$", r"\1", t)):
                SKIPPED[norm(t)].append(cls + "." + jn)
                continue
            java_type, _ = JAVA_TYPES[cls].get(jn, ("", False))
            if is_map_entries(t):
                read = f"set_map_entries(&self.{rn}, v, cx)"
            elif java_type.endswith("[]") and re.match(r"RefCell<(?:Option<)?Vec<", t):
                component = java_type[:-2]
                base = component.rstrip("[]")
                read = f'set_array(&self.{rn}, v, cx, "{component.replace(base, CLASSES.get(base, base))}")'
            elif java_type == "ObjectSet" and re.match(r"RefCell<Vec<", t):
                read = f"set_object_set(&self.{rn}, v, cx)"
            else:
                read = f"self.{rn}.set_json(v, cx)"
            arms.append((jn, rn, is_map_entries(t), read))
            if re.fullmatch(r"(?:Cell<(?:f32|i32|i16|i64|i8|bool)>|RefCell<String>)", t):
                getters.append((jn, rn))
        d = deref_of(text, cls)
        if d is None:
            # embedded without `Deref`: the field whose type is the Java superclass
            sm = re.search(r"\bclass %s\b(?:<[^>]*>)?\s+extends\s+(\w+)" % cls, open(os.path.join(P, jpath), encoding="utf-8").read())
            emb = next((n for n, t in fields if sm and norm(t) == sm.group(1)), None)
            if emb:
                d = (sm.group(1), emb)
        ok_structs[cls] = (modpath, arms, d, getters)
        every_of[cls] = every

    # parents must exist as generated tables, otherwise the chain stops there
    for cls, (modpath, arms, d, getters) in sorted(ok_structs.items()):
        parent = None
        if d:
            tgt = d[0].split("::")[-1]
            if tgt in ok_structs:
                parent = d[1]
        lines.append(f"impl FieldTable for {modpath}::{cls} {{")
        lines.append("    fn set_own(&self, name: &str, v: &JsonValue, cx: &ParseCx) -> Option<Result<(), Throwable>> {")
        if arms:
            lines.append("        Some(match name {")
            for jn, rn, is_map, read in arms:
                lines.append(f'            "{jn}" => {read},')
            lines.append("            _ => return None,")
            lines.append("        })")
        else:
            lines.append("        let _ = (name, v, cx);")
            lines.append("        None")
        lines.append("    }")
        if getters:
            lines.append("    fn get_own(&self, name: &str) -> Option<String> {")
            lines.append("        Some(match name {")
            for jn, rn in getters:
                lines.append(f'            "{jn}" => crate::mod_::parse_fields::JsonGetSlot::get_json(&self.{rn}),')
            lines.append("            _ => return None,")
            lines.append("        })")
            lines.append("    }")
        if every_of[cls] and not re.search(r"pub struct %s\s*<" % cls, tables[cls][1]):
            lines.append("    fn each_own(&self, f: &mut dyn FnMut(&'static str, &dyn std::any::Any)) {")
            for jn, rn in every_of[cls]:
                lines.append(f'        f("{jn}", &self.{rn});')
            lines.append("    }")
        if NO_PATCH.get(cls):
            names = " | ".join(f'"{n}"' for n in NO_PATCH[cls])
            lines.append(f"    fn no_patch_own(&self, name: &str) -> bool {{ matches!(name, {names}) }}")
        if arms:
            lines.append("    fn patch_own(&'static self, name: &str, at: &str, path: &[&str], v: &JsonValue, cx: &PatchCx) -> bool {")
            lines.append("        match name {")
            for jn, rn, is_map, _ in arms:
                if jn in NO_PATCH.get(cls, ()):
                    continue
                call = f"patch_map_entries(&self.{rn}, at, path, v, cx)" if is_map else f"PatchSlot::patch_slot(&self.{rn}, at, path, v, cx)"
                lines.append(f'            "{jn}" => {call},')
            lines.append("            _ => return false,")
            lines.append("        }")
            lines.append("        true")
            lines.append("    }")
        if parent:
            lines.append(f"    fn parent(&self) -> Option<&dyn FieldTable> {{ Some(&self.{parent}) }}")
        missing = []
        for jn in NULL_FIELDS.get(cls, ()):
            rn = next(n for n, _ in tables[cls][2] if n in (snake(jn), snake(jn) + "_"))
            t = dict(tables[cls][2])[rn].replace("std::cell::", "")
            get = f"self.{rn}.borrow()" if t.startswith("RefCell<") else f"self.{rn}.get()"
            missing.append(f'if {get}.{"is_none" if re.match(r"(?:Ref)?Cell<Option<", t) else "is_empty"}() {{ return Some("{jn}"); }}')
        if missing:
            lines.append(f"    fn missing_own(&self) -> Option<&'static str> {{ {' '.join(missing)} None }}")
        root = cls
        while ok_structs.get(root, (0, 0, None))[2]:
            root = ok_structs[root][2][0].split("::")[-1]
        if root == "Content" or root.endswith("Content"):
            lines.append("    fn text(&self) -> String { crate::ctype::content::ContentExt::to_string_(self) }")
        lines.append('    fn class_name(&self) -> &\'static str { "%s" }' % cls)
        lines.append('    fn java_name(&self) -> &\'static str { "%s" }' % CLASSES[cls])
        lines.append("}")
        lines.append("")

    body = "\n".join(lines)
    hdr = "// @generated by tools/gen-fields.py: do not edit.\n// port of: Mindustry-160.8/core/src/mindustry/mod/ClassMap.java (field tables of the content classes)\n\n#![allow(unused_imports, clippy::all)]\n\nuse arc_core::rt::throwable::Throwable;\nuse arc_core::util::serialization::json_value::JsonValue;\n\nuse crate::mod_::parse_fields::{set_array, set_map_entries, set_object_set, FieldTable, JsonSlot, ParseCx};\nuse crate::mod_::patch_fields::{patch_map_entries, PatchCx, PatchSlot};\n\n"
    # ---- factories (ClassMap.classes)
    fam_root = {
        "Block": ("block", "&'static dyn crate::ctype::content::ContentT", "name"),
        "Item": ("item", "&'static dyn crate::ctype::content::ContentT", "name"),
        "Liquid": ("liquid", "&'static dyn crate::ctype::content::ContentT", "name"),
        "UnitType": ("unit", "&'static dyn crate::ctype::content::ContentT", "name"),
        "StatusEffect": ("status", "&'static dyn crate::ctype::content::ContentT", "name"),
        "Weather": ("weather", "&'static dyn crate::ctype::content::ContentT", "name"),
        "BulletType": ("bullet", "&'static dyn crate::entities::bullet::bullet_type::BulletTypeT", "none"),
        "DrawBlock": ("draw_block", "&'static dyn crate::world::draw::draw_block::DrawBlockT", "none"),
        "DrawPart": ("draw_part", "&'static dyn crate::entities::part::draw_part::DrawPartT", "none"),
        "Ability": ("ability", "&'static dyn crate::entities::abilities::ability::AbilityT", "none"),
        "ShootPattern": ("shoot_pattern", "&'static dyn crate::entities::pattern::shoot_pattern::ShootPatternT", "none"),
        "Weapon": ("weapon", "&'static dyn crate::type_::weapon::WeaponT", "none"),
        "Effect": ("effect", "&'static dyn crate::entities::effect_class::EffectT", "none"),
    }
    entries = classmap()
    sup = {}
    jfq = {}
    for n, fq in entries:
        jfq[n] = fq
        jp = os.path.join(JAVA, fq.replace(".", "/") + ".java")
        if os.path.exists(jp):
            m = re.search(r"\bclass " + n + r"(?:<[^>]*>)?\s+extends\s+(\w+)", open(jp, encoding="utf-8").read())
            sup[n] = m.group(1) if m else None
    for n in tables:
        if n not in sup:
            m = re.search(r"\bclass " + n + r"(?:<[^>]*>)?\s+extends\s+(\w+)", open(os.path.join(P, tables[n][4]), encoding="utf-8").read())
            sup[n] = m.group(1) if m else None
    def family(n, roots=None):
        seen = 0
        roots = roots or fam_root
        while n and seen < 30:
            if n in roots:
                return n
            n = sup.get(n)
            seen += 1
        return None
    fams = collections.OrderedDict((v[0], []) for v in fam_root.values())
    skipped = []
    for n, fq in entries:
        if n not in ok_structs or n not in tables:
            continue
        f = family(n)
        if not f:
            continue
        key, ty, kind = fam_root[f]
        rp, text, fields, jf, jpath = tables[n]
        mp = rust_module_path(rp)
        ctor = None
        if kind == "name":
            if re.search(r"pub fn new\(name: &str\) -> &'static", text):
                ctor = "new(name)"
        else:
            if re.search(r"pub fn new\(\) -> &'static", text):
                ctor = "new()"
            elif re.search(r"pub fn new_default\(\) -> &'static %s\b" % n, text):
                ctor = "new_default()"
        if not ctor or re.search(r"pub struct %s\s*<" % n, text):
            skipped.append(n)
            continue
        fams[key].append((n, mp, ctor, ty, kind))
    fac = ["// @generated by tools/gen-fields.py: do not edit.", "// port of: Mindustry-160.8/core/src/mindustry/mod/ClassMap.java", "", "#![allow(unused_imports, clippy::all)]", "", "use crate::mod_::parse_fields::{FieldTable, Made};", ""]
    for key, items in fams.items():
        ty = next(v[1] for v in fam_root.values() if v[0] == key)
        kind = next(v[2] for v in fam_root.values() if v[0] == key)
        arg = "name: &str" if kind == "name" else ""
        fac.append(f"/// The classes of the `{key}` family: simple name → constructor.")
        fac.append(f"pub static {key.upper()}: &[(&str, fn({'&str' if kind == 'name' else ''}) -> Made<{ty}>)] = &[")
        for n, mp, ctor, _, _ in items:
            call = f"{mp}::{n}::{ctor}"
            if kind == "name":
                fac.append(f'    ("{n}", |name| {{ let o = {call}; Made {{ obj: o, fields: o }} }}),')
            else:
                fac.append(f'    ("{n}", || {{ let o = {call}; Made {{ obj: o, fields: o }} }}),')
        fac.append("];")
        fac.append("")
    # content classes, deepest first: `Content.getClass()` of an existing content
    def depth(c):
        n = 0
        while c in ok_structs and ok_structs[c][2]:
            c = ok_structs[c][2][0].split("::")[-1]
            n += 1
        return n, c
    content_classes = []
    for c in ok_structs:
        n, root = depth(c)
        if root in ("Content", "MappableContent", "UnlockableContent") or c in ("Content", "MappableContent", "UnlockableContent"):
            content_classes.append((n, c))
    content_classes.sort(key=lambda x: (-x[0], x[1]))
    fo = ["", "/// The field table of the most derived class of a content (`content.getClass()`).", "pub fn fields_of(c: &'static dyn crate::ctype::content::ContentT) -> Option<&'static dyn FieldTable> {"]
    for n, c in content_classes:
        if c in ("Content", "MappableContent", "UnlockableContent"):
            continue
        fo.append(f"    if let Some(o) = c.find_class::<{ok_structs[c][0]}::{c}>() {{ return Some(o); }}")
    fo.append("    None")
    fo.append("}")
    # the field table of the class of an object of a family (`getClass()`), for the patches of nested objects
    nested = [
        ("Weapon", "weapon_fields", "crate::type_::weapon::WeaponT", "o.weapon()"),
        ("Ability", "ability_fields", "crate::entities::abilities::ability::AbilityT", "o.ability()"),
        ("ShootPattern", "shoot_pattern_fields", "crate::entities::pattern::shoot_pattern::ShootPatternT", "o.pattern()"),
        ("DrawPart", "draw_part_fields", "crate::entities::part::draw_part::DrawPartT", None),
        ("DrawBlock", "draw_block_fields", "crate::world::draw::draw_block::DrawBlockT", None),
        ("Effect", "effect_fields", "crate::entities::effect_class::EffectT", None),
        ("Consume", "consume_fields", "crate::world::consumers::consume::ConsumeT", None),
    ]
    consumers = []
    for root, fn, trait, base in nested:
        members = sorted((c for c in ok_structs if family(c, {root}) == root), key=lambda c: (-depth(c)[0], c))
        ret = "&'static dyn FieldTable" if base else "Option<&'static dyn FieldTable>"
        fo += ["", f"/// The field table of the class of a `{root}`.", f"pub fn {fn}(o: &'static dyn {trait}) -> {ret} {{"]
        for c in members:
            if c == root and base:
                continue
            generic = re.search(r"pub struct %s\s*<" % c, tables[c][1])
            if generic:
                continue
            get = f"o.as_any().downcast_ref::<{ok_structs[c][0]}::{c}>()"
            fo.append(f"    if let Some(o) = {get} {{ return {'o' if base else 'Some(o)'}; }}")
            if root == "Consume":
                consumers.append(c)
        fo.append(f"    {base or 'None'}")
        fo.append("}")
    fo += ["", "/// `make(resolve(name))` for the consumers.", "pub fn make_consume(name: &str) -> Option<(&'static dyn crate::world::consumers::consume::ConsumeT, &'static dyn FieldTable)> {", "    Some(match name {"]
    for c in sorted(consumers):
        text = tables[c][1]
        impl = re.search(r"\nimpl %s \{(.*?)\n\}" % c, text, re.S)
        m = re.search(r"pub fn new_default\(\) -> (&'static )?(?:%s|Self)\b" % c, impl.group(1) if impl else "")
        if not m or f"ConsumeT for {c}" not in text:
            continue
        make = f"{ok_structs[c][0]}::{c}::new_default()"
        if not m.group(1):
            make = f"crate::world::consumers::consume::leak({make})"
        fo.append(f'        "{c}" => {{ let o = {make}; (o, o) }}')
    fo += ["        _ => return None,", "    })", "}"]
    body += "\n".join(fo) + "\n"
    enums = ["", "// ---- `Json.readValue(Enum)`: the constants of every `java_enum!` enum", ""]
    for n, path in sorted(ENUMS.items()):
        enums.append(f'impl crate::mod_::parse_fields::FromJson for {path} {{ fn from_json(v: &JsonValue, _cx: &ParseCx) -> Result<Self, Throwable> {{ crate::mod_::parse_fields::enum_from_json(v, "{CLASSES.get(n, n)}") }} }}')
        enums.append(f"impl crate::mod_::patch_fields::PatchValue for {path} {{}}")
    with open(OUT, "w", encoding="utf-8") as fh:
        fh.write(hdr + body + "\n".join(enums) + "\n")
    # AI controllers (`resolveController`): `new() -> Rc<Self>`
    ai_entries = []
    for n, fq in entries:
        if not fq.startswith("mindustry.ai.types."):
            continue
        jpf = os.path.join("Mindustry-160.8/core/src/", fq.replace(".", "/") + ".java")
        if jpf in ridx:
            rp, text = ridx[jpf]
            if re.search(r"pub fn new\(\) -> Rc<", text):
                ai_entries.append((n, rust_module_path(rp)))
    fac.append("/// The AI controllers (`ai/types`): simple name → constructor.")
    fac.append("pub static AI: &[(&str, fn() -> std::rc::Rc<dyn crate::entities::units::unit_controller::UnitController>)] = &[")
    for n, mp in ai_entries:
        fac.append(f'    ("{n}", || {mp}::{n}::new()),')
    fac.append("];")
    fac.append("")
    names = ", ".join(f'"{n}"' for n, fq in entries if n.startswith("Consume") and n != "Consume" and ".consumers." in fq)
    fac.append("/// The consumer classes (`resolve(\"Consume\" + name)`).")
    fac.append(f"pub static CONSUME: &[&str] = &[{names}];")
    fac.append("")
    # interpolations by name (`field(Interp.class, data)`)
    it = open(os.path.join(RS, "arc/arc-core/src/math/interp.rs"), encoding="utf-8").read()
    fac.append("/// `Interp.<name>`")
    fac.append("pub fn interp_by_name(name: &str) -> Option<&'static dyn arc_core::math::interp::Interp> {")
    fac.append("    use arc_core::math::interp as i;")
    fac.append("    Some(match name {")
    for m in re.finditer(r"^pub static (\w+): ([^=]+?) =", it, re.M):
        nm, ty = m.group(1), m.group(2)
        ref = f"&*i::{nm}" if "LazyLock" in ty else f"&i::{nm}"
        fac.append(f'        "{nm}" => {ref},')
    fac.append("        _ => return None,")
    fac.append("    })")
    fac.append("}")
    with open(os.path.join(SRC, "mod_/class_map.rs"), "w", encoding="utf-8") as fh:
        fh.write("\n".join(fac))
    n_arms = sum(len(v[1]) for v in ok_structs.values())
    print(f"{len(ok_structs)} structs, {n_arms} fields; factories: " + ", ".join(f"{k}={len(v)}" for k, v in fams.items()))
    if report:
        print("no usable constructor:", ", ".join(skipped))
        for t, fs in sorted(SKIPPED.items(), key=lambda x: -len(x[1]))[:60]:
            print(len(fs), t, "e.g.", ", ".join(fs[:3]))


if __name__ == "__main__":
    main()
