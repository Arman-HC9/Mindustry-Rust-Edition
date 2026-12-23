// port of: Mindustry-160.8/core/src/mindustry/editor/MapObjectivesDialog.java

//! Port notes: Java registers `FieldInterpreter`s per `Class` (and per annotation) and reads the field annotations
//! (`@Multiline`, `@Second`...) by reflection. Rust has neither field annotations nor `Class<T>` keys, so the interpreter
//! is chosen by a `match` on the field's reflected [`Class`], and the annotations of the objective/marker fields are the
//! [`annos_for`] table (keyed by the Java field name). Arrays are `DynList` values of an array class; objectives and markers
//! are `Obj`s read and written by field name (`Reflect::get_field`/`set_field`).

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::rt::reflect::{self as r, Class, ClassOf, DynList, FromValue, Obj, ToValue, Value};
use arc_core::scene::element::ElementExt;
use arc_core::scene::event::hand_cursor_listener::HandCursorListener;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::{digits_only, floats_only};
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;
use arc_core::util::strings::Strings;

use crate::content::blocks::Blocks;
use crate::content::items::Items;
use crate::content::unit_types::UnitTypes;
use crate::ctype::content::{ContentRef, ContentT, UNLOCKABLE_CONTENT_CLASS};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::{UnlockableExt, UnlockableT};
use crate::editor::map_objectives_canvas::{bounds, objHeight, objWidth, MapObjectivesCanvas};
use crate::game::map_objectives::{
    with_objective, MapObjectives, TextureHolder, TextureValue, TextureValueBox, MAP_OBJECTIVES_CLASS, MAP_OBJECTIVE_CLASS, MARKER_CLASSES,
    OBJECTIVE_CLASSES, OBJECTIVE_MARKER_CLASS,
};
use crate::game::team::{Team, TEAM_CLASS};
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::io::json_io::JsonIO;
use crate::logic::l_statement::{align_to_name, show_align_select};
use crate::type_::item::ITEM_CLASS;
use crate::type_::unit_type::{UnitType, UNIT_TYPE_CLASS};
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::block::{Block, BLOCK_CLASS};

type Get = Rc<dyn Fn() -> Value>;
type Set = Rc<dyn Fn(Value)>;
type Indexer = Rc<dyn Fn(bool)>;

/// The field annotations of `MapObjectives` that drive the interpreters.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anno {
    Multiline,
    LogicCode,
    Unordered,
    Second,
    TilePos,
    Researchable,
    Synthetic,
    Immutable,
    LabelFlag,
    IndexBool,
    Alignment { hor: bool, ver: bool },
    Vertices,
}

/// The annotations of the field `name` of the objective and marker classes (`MapObjectives.java`).
pub fn annos_for(name: &str) -> Vec<Anno> {
    match name {
        "details" | "text" => vec![Anno::Multiline],
        "completionLogicCode" => vec![Anno::LogicCode],
        "flagsAdded" | "flagsRemoved" | "positions" => vec![Anno::Unordered],
        "content" => vec![Anno::Researchable],
        "block" => vec![Anno::Synthetic],
        "duration" => vec![Anno::Second],
        "world" | "minimap" | "light" => vec![Anno::IndexBool],
        "pos" | "endPos" => vec![Anno::TilePos],
        "flags" => vec![Anno::LabelFlag],
        "textAlign" => vec![Anno::Alignment { hor: true, ver: true }],
        "lineAlign" => vec![Anno::Alignment { hor: true, ver: false }],
        "vertices" => vec![Anno::Vertices],
        _ => vec![],
    }
}

/// `unbox(Class)`
pub fn unbox(c: &'static Class) -> &'static Class {
    if c == &r::BOOLEAN {
        &r::BOOLEAN_P
    } else if c == &r::BYTE {
        &r::BYTE_P
    } else if c == &r::CHARACTER {
        &r::CHAR_P
    } else if c == &r::SHORT {
        &r::SHORT_P
    } else if c == &r::INTEGER {
        &r::INT_P
    } else if c == &r::LONG {
        &r::LONG_P
    } else if c == &r::FLOAT {
        &r::FLOAT_P
    } else if c == &r::DOUBLE {
        &r::DOUBLE_P
    } else {
        c
    }
}

/// `typeName()` of an objective or marker class: the localized simple name.
pub fn type_name_of_class(class: &'static Class) -> String {
    let simple = class.name.rsplit('$').next().unwrap_or(class.name);
    let (stripped, prefix) = if simple.contains("Marker") { (simple.replace("Marker", ""), "marker") } else { (simple.replace("Objective", ""), "objective") };
    Core::bundle().get_or(&format!("{prefix}.{}.name", stripped.to_lowercase()), &stripped)
}

/// `obj.typeName()`
pub fn type_name_of(obj: &Obj) -> String {
    type_name_of_class(obj.borrow().get_class())
}

fn str_of(v: &Value) -> String {
    match v {
        Value::Str(s) => s.to_string(),
        _ => String::new(),
    }
}

fn int_of(v: &Value) -> i32 {
    match v {
        Value::Int(i) => *i,
        Value::Byte(b) => *b as i32,
        Value::Short(s) => *s as i32,
        _ => 0,
    }
}

fn float_of(v: &Value) -> f32 {
    match v {
        Value::Float(f) => *f,
        Value::Double(d) => *d as f32,
        Value::Int(i) => *i as f32,
        _ => 0.0,
    }
}

fn bool_of(v: &Value) -> bool {
    matches!(v, Value::Bool(true))
}

fn new_obj_of(class: &'static Class) -> Obj {
    match (class.new_instance.expect("no-arg constructor"))() {
        Value::Obj(o) => o,
        _ => panic!("IllegalArgumentException: not an object class"),
    }
}

fn content_value(class: &'static Class, c: &'static dyn UnlockableT) -> Value {
    Value::obj(ContentRef { class, content: c as &'static dyn ContentT })
}

/// The arguments of `FieldInterpreter.build` (the table is passed apart).
#[derive(Clone)]
pub struct Args {
    pub name: String,
    pub ty: &'static Class,
    pub annos: Vec<Anno>,
    pub remover: Option<Rc<dyn Fn()>>,
    pub indexer: Option<Indexer>,
    pub get: Get,
    pub set: Set,
}

/// `name(Table cont, CharSequence name, Runnable remover, Boolc indexer)`
pub fn name(cont: &Rc<Table>, name: &str, remover: Option<Rc<dyn Fn()>>, indexer: Option<Indexer>) {
    if indexer.is_some() || remover.is_some() {
        cont.table_cons(move |t| {
            if let Some(rm) = remover {
                t.button_icon_style(Icon::trash(), Styles::emptyi(), rm).fill().pad_right(4.0);
            }
            if let Some(ix) = indexer {
                let i2 = ix.clone();
                t.button_icon_style(Icon::upOpen(), Styles::emptyi(), Rc::new(move || ix(true))).fill().pad_right(4.0);
                t.button_icon_style(Icon::downOpen(), Styles::emptyi(), Rc::new(move || i2(false))).fill().pad_right(4.0);
            }
        })
        .fill();
    } else {
        cont.add_str(&format!("{name}: "));
    }
}

fn icon_of(c: &dyn UnlockableT) -> Option<DrawableRef> {
    let region = c.ui_icon.borrow().clone();
    region.map(|r| Rc::new(TextureRegionDrawable::new_region(&r)) as DrawableRef)
}

/// the content button of the content interpreters: an icon that opens `showContentSelect`
fn content_button(cont: &Rc<Table>, a: &Args, type_: Option<ContentType>, check: Rc<dyn Fn(&'static dyn UnlockableT) -> bool>) {
    let (get, set, ty) = (a.get.clone(), a.set.clone(), a.ty);
    let get2 = get.clone();
    cont.table_cons(move |t| {
        t.left();
        t.button_cons(
            move |b| {
                let g = get2.clone();
                b.image_empty().size(Vars::iconSmall).scaling(Scaling::fit).update(move |i: &Image| {
                    let c = ContentRef::get(&g());
                    if let Some(u) = c.as_unlockable() {
                        i.set_drawable(icon_of(u));
                    }
                });
            },
            Rc::new(move || {
                let set = set.clone();
                MapObjectivesDialog::show_content_select(type_, Rc::new(move |c| set(content_value(ty, c))), check.clone());
            }),
        )
        .fill()
        .pad(4.0);
    })
    .grow_x()
    .fill_y();
}

/// `getInterpreter(...).build(...)`: builds the editing row(s) of one value.
pub fn build(cont: &Rc<Table>, a: Args) {
    let ty = unbox(a.ty);

    // annotated interpreters first
    for anno in a.annos.clone() {
        match anno {
            Anno::Vertices if ty == &r::FLOAT_P_ARRAY => return build_vertices(cont, a),
            Anno::Alignment { hor, ver } if ty == &r::INT_P => return build_alignment(cont, a, hor, ver),
            Anno::LabelFlag if ty == &r::BYTE_P => return build_label_flag(cont, a),
            Anno::IndexBool if ty == &r::INT_P => {
                let (g, s) = (a.get.clone(), a.set.clone());
                let b = Args {
                    ty: &r::BOOLEAN_P,
                    get: Rc::new(move || Value::Bool(int_of(&g()) != -1)),
                    set: Rc::new(move |v| s(Value::Int(if bool_of(&v) { 1 } else { -1 }))),
                    ..a
                };
                return build(cont, b);
            }
            _ => {}
        }
    }

    if ty == &r::STRING {
        name(cont, &a.name, a.remover.clone(), a.indexer.clone());
        let (get, set) = (a.get.clone(), a.set.clone());
        if a.annos.contains(&Anno::Multiline) {
            cont.area(Some(&str_of(&get())), Rc::new(move |s: String| set(Value::str(&s)))).height(100.0).grow_x();
        } else if a.annos.contains(&Anno::LogicCode) {
            cont.button_cons(
                |b| {
                    b.image(Some(Icon::pencil())).size(Vars::iconSmall);
                },
                Rc::new(move || {
                    let set = set.clone();
                    if let Some(l) = Vars::ui().logic.borrow().as_ref() {
                        l.show(&str_of(&get()), Vec::new(), None, true, Rc::new(move |s: String| set(Value::str(&s))));
                    }
                }),
            )
            .pad(4.0);
        } else {
            cont.field(Some(&str_of(&get())), Some(Rc::new(move |s: String| set(Value::str(&s))))).grow_x();
        }
    } else if ty == &r::BOOLEAN_P {
        name(cont, &a.name, a.remover.clone(), a.indexer.clone());
        let set = a.set.clone();
        let c = cont.check("", Some(Rc::new(move |b: bool| set(Value::Bool(b))))).checked(bool_of(&(a.get)())).grow_x().fill_y();
        if let Some(l) = c.get().get_label_cell() {
            l.grow_x();
        }
    } else if ty == &r::BYTE_P || ty == &r::INT_P {
        name(cont, &a.name, a.remover.clone(), a.indexer.clone());
        let set = a.set.clone();
        let is_byte = ty == &r::BYTE_P;
        let text = int_of(&(a.get)()).to_string();
        let f = cont
            .field(
                Some(&text),
                Some(Rc::new(move |s: String| {
                    let v = Strings::parse_int(&s);
                    set(if is_byte { Value::Byte(v as i8) } else { Value::Int(v) });
                })),
            )
            .grow_x()
            .fill_y()
            .valid(Rc::new(Strings::can_parse_int));
        f.get().set_filter(Some(digits_only()));
    } else if ty == &r::FLOAT_P {
        let mult = if a.annos.contains(&Anno::Second) {
            60.0
        } else if a.annos.contains(&Anno::TilePos) {
            8.0
        } else {
            1.0
        };
        name(cont, &a.name, a.remover.clone(), a.indexer.clone());
        let set = a.set.clone();
        let text = (float_of(&(a.get)()) / mult).to_string();
        let f = cont
            .field(Some(&crate::editor::map_objectives_dialog::java_float(float_of(&(a.get)()) / mult)), Some(Rc::new(move |s: String| set(Value::Float(Strings::parse_float(&s) * mult)))))
            .grow_x()
            .fill_y()
            .valid(Rc::new(Strings::can_parse_float));
        let _ = text;
        f.get().set_filter(Some(floats_only()));
    } else if ty == &UNLOCKABLE_CONTENT_CLASS {
        name(cont, &a.name, a.remover.clone(), a.indexer.clone());
        let researchable = a.annos.contains(&Anno::Researchable);
        content_button(cont, &a, None, Rc::new(move |b| !researchable || b.tech_node.get().is_some()));
    } else if ty == &BLOCK_CLASS {
        name(cont, &a.name, a.remover.clone(), a.indexer.clone());
        let synthetic = a.annos.contains(&Anno::Synthetic);
        content_button(
            cont,
            &a,
            Some(ContentType::block),
            Rc::new(move |b| !synthetic || (b as &dyn ContentT).find_class::<Block>().is_some_and(|b| b.synthetic())),
        );
    } else if ty == &ITEM_CLASS {
        name(cont, &a.name, a.remover.clone(), a.indexer.clone());
        content_button(cont, &a, Some(ContentType::item), Rc::new(|_| true));
    } else if ty == &UNIT_TYPE_CLASS {
        name(cont, &a.name, a.remover.clone(), a.indexer.clone());
        content_button(cont, &a, Some(ContentType::unit), Rc::new(|_| true));
    } else if ty == &TEAM_CLASS {
        name(cont, &a.name, a.remover.clone(), a.indexer.clone());
        let (get, set) = (a.get.clone(), a.set.clone());
        cont.table_cons(move |t| {
            t.left();
            t.button_cons_style(
                move |b| {
                    let g = get.clone();
                    b.image(Some(Tex::whiteui())).size(Vars::iconSmall).update(move |i: &Image| {
                        let team = <&'static Team>::from_value(&g());
                        i.set_color(&team.color.get());
                    });
                },
                Rc::new(Styles::squarei().button.clone()),
                Rc::new(move || {
                    let set = set.clone();
                    MapObjectivesDialog::show_team_select(Rc::new(move |t| set(t.to_value())));
                }),
            )
            .fill()
            .pad(4.0);
        })
        .grow_x()
        .fill_y();
    } else if ty == &r::COLOR {
        build_color(cont, a);
    } else if ty == &r::VEC2 {
        build_xy(cont, a, false);
    } else if ty == &r::POINT2 {
        build_xy(cont, a, true);
    } else if ty == TextureHolder::CLASS {
        name(cont, &a.name, a.remover.clone(), a.indexer.clone());
        let set = a.set.clone();
        let text = match (a.get)() {
            Value::Obj(o) => o.borrow().downcast_ref::<TextureHolder>().map(|h| texture_string(&h.value.0)).unwrap_or_default(),
            _ => String::new(),
        };
        cont.field(
            Some(&text),
            Some(Rc::new(move |s: String| set(Value::obj(TextureHolder { value: TextureValueBox(TextureValue::Str(s)) })))),
        )
        .grow_x();
    } else if ty.is_array() && !ty.get_component_type().is_some_and(|c| c.is_primitive()) {
        build_array(cont, a);
    } else if OBJECTIVE_CLASSES.iter().chain(MARKER_CLASSES.iter()).any(|c| *c == ty) {
        build_default(cont, a);
    } else {
        panic!("IllegalArgumentException: Interpreter for type {} not set up yet.", ty.name);
    }
}

fn texture_string(v: &TextureValue) -> String {
    match v {
        TextureValue::Str(s) => s.clone(),
        TextureValue::Content(c) => c.as_mappable().map(|m| m.name.clone()).unwrap_or_default(),
        TextureValue::Building(_) => "building".to_string(),
    }
}

/// `Float.toString`
pub fn java_float(f: f32) -> String {
    arc_core::rt::java::float_to_string(f)
}

fn build_vertices(cont: &Rc<Table>, a: Args) {
    let Value::Obj(data) = (a.get)() else { return };
    let (nm, rm, ix) = (a.name.clone(), a.remover.clone(), a.indexer.clone());
    cont.table_cons(move |main| {
        let _ = main;
    });
    name(cont, &nm, rm, ix);
    let (cont2, data2) = (cont.clone(), data.clone());
    let _ = cont2;
    cont.table_cons(move |t| {
        t.left().defaults().left();

        let names = ["x", "y", "color", "u", "v"];
        let stride = 6;
        let vertices = data2.borrow().downcast_ref::<DynList>().map_or(0, |l| l.items.len()) / stride;

        for i in 0..vertices {
            let offset = i * stride;
            let data = data2.clone();
            t.table_cons(move |row| {
                for (j, nm) in names.iter().enumerate() {
                    let index = offset + j;
                    let (d1, d2) = (data.clone(), data.clone());
                    let get_item = move || d1.borrow().downcast_ref::<DynList>().map_or(0.0, |l| float_of(&l.items[index]));
                    let set_item = move |f: f32| {
                        if let Some(l) = d2.borrow_mut().downcast_mut::<DynList>() {
                            l.items[index] = Value::Float(f);
                        }
                    };
                    if *nm == "color" {
                        let (g, s) = (get_item.clone(), set_item.clone());
                        build_color(
                            row,
                            Args {
                                name: nm.to_string(),
                                ty: &r::COLOR,
                                annos: vec![],
                                remover: None,
                                indexer: None,
                                get: Rc::new(move || {
                                    let mut c = Color::new();
                                    c.abgr8888(g());
                                    Value::obj(c)
                                }),
                                set: Rc::new(move |v| {
                                    if let Value::Obj(o) = v {
                                        if let Some(c) = o.borrow().downcast_ref::<Color>() {
                                            s(c.to_float_bits());
                                        }
                                    }
                                }),
                            },
                        );
                    } else {
                        let scale = if j <= 1 { Vars::tilesize as f32 } else { 1.0 };
                        let (g, s) = (get_item.clone(), set_item.clone());
                        build(
                            row,
                            Args {
                                name: nm.to_string(),
                                ty: &r::FLOAT_P,
                                annos: vec![],
                                remover: None,
                                indexer: None,
                                get: Rc::new(move || Value::Float(g() / scale)),
                                set: Rc::new(move |v| s(float_of(&v) * scale)),
                            },
                        );
                    }
                    row.add_empty().pad(4.0);
                }
            });
            t.row();
        }
    });
}

fn build_alignment(cont: &Rc<Table>, a: Args, hor: bool, ver: bool) {
    name(cont, &a.name, a.remover.clone(), a.indexer.clone());
    let (get, set) = (a.get.clone(), a.set.clone());
    cont.button_cons(
        move |b| {
            let g = get.clone();
            b.label(Rc::new(move || align_to_name(int_of(&g())).unwrap_or("center").to_string()));
            let (b2, g, s) = (b.clone(), get.clone(), set.clone());
            b.clicked(Rc::new(move || {
                let s = s.clone();
                show_align_select(&b2, int_of(&g()), Rc::new(move |v| s(Value::Int(v))), hor, ver);
            }));
        },
        Rc::new(|| {}),
    );
}

fn build_label_flag(cont: &Rc<Table>, a: Args) {
    name(cont, &a.name, a.remover.clone(), a.indexer.clone());
    let (get, set) = (a.get.clone(), a.set.clone());
    cont.table_cons(move |t| {
        t.left().defaults().left();
        let value = int_of(&get()) as i8;
        let bg = crate::entities::comp::world_label_comp::WorldLabelComp::flagBackground;
        let out = crate::entities::comp::world_label_comp::WorldLabelComp::flagOutline;

        let s1 = set.clone();
        let c = t
            .check("@marker.background", Some(Rc::new(move |res: bool| s1(Value::Byte(if res { value | bg } else { value & !bg }))))
            )
            .checked((value & bg) == bg)
            .grow_x()
            .fill_y()
            .pad_top(4.0)
            .pad_bottom(4.0);
        if let Some(l) = c.get().get_label_cell() {
            l.grow_x();
        }

        t.row();
        let s2 = set.clone();
        let c = t
            .check("@marker.outline", Some(Rc::new(move |res: bool| s2(Value::Byte(if res { value | out } else { value & !out })))))
            .checked((value & out) == out)
            .grow_x()
            .fill_y();
        if let Some(l) = c.get().get_label_cell() {
            l.grow_x();
        }
    })
    .grow_x()
    .fill_y();
}

fn build_color(cont: &Rc<Table>, a: Args) {
    let current: Rc<RefCell<Color>> = Rc::new(RefCell::new(match (a.get)() {
        Value::Obj(o) => o.borrow().downcast_ref::<Color>().cloned().unwrap_or_else(Color::new),
        _ => Color::new(),
    }));
    name(cont, &a.name, a.remover.clone(), a.indexer.clone());
    let set = a.set.clone();
    cont.table_cons(move |t| {
        t.left();
        let cur = current.clone();
        t.button_cons_style(
            move |b| {
                let cur = cur.clone();
                let tint = Image::new_drawable(Some(Tex::whiteui()));
                tint.update(Rc::new(move || {}));
                let cur2 = cur.clone();
                let tint2 = tint.clone();
                tint.update(Rc::new(move || tint2.set_color(&cur2.borrow())));
                b.stack(vec![Image::new_drawable(Some(Tex::alphaBg())), tint]).grow();
            },
            Rc::new(Styles::squarei().button.clone()),
            Rc::new(move || {
                let (cur, set) = (current.clone(), set.clone());
                let c0 = *cur.borrow();
                if let Some(p) = Vars::ui().picker.borrow().as_ref() {
                    p.show(
                        c0,
                        Rc::new(move |res: Color| {
                            *cur.borrow_mut() = res;
                            set(Value::obj(*cur.borrow()));
                        }),
                    );
                }
            }),
        )
        .margin(4.0)
        .pad(4.0)
        .size(50.0);
    })
    .grow_x()
    .fill_y();
}

/// The `Vec2` and `Point2` interpreters (two component fields).
fn build_xy(cont: &Rc<Table>, a: Args, is_int: bool) {
    let Value::Obj(obj) = (a.get)() else { return };
    name(cont, &a.name, a.remover.clone(), a.indexer.clone());
    let (set, annos) = (a.set.clone(), a.annos.clone());
    cont.table_cons(move |t| {
        for (i, comp) in ["x", "y"].iter().enumerate() {
            if i == 1 {
                t.row();
            }
            let (o1, o2, o3, set) = (obj.clone(), obj.clone(), obj.clone(), set.clone());
            let comp: &'static str = comp;
            build(
                t,
                Args {
                    name: comp.to_string(),
                    ty: if is_int { &r::INT_P } else { &r::FLOAT_P },
                    annos: if is_int { vec![] } else { annos.clone() },
                    remover: None,
                    indexer: None,
                    get: Rc::new(move || o1.borrow().get_field(comp)),
                    set: Rc::new(move |v| {
                        o2.borrow_mut().set_field(comp, v);
                        set(Value::Obj(o3.clone()));
                    }),
                },
            );
        }
    })
    .grow_x()
    .fill_y();
}

/// A `FieldProvider`: creates a default value of the type (possibly through a dialog).
pub fn get_provider(ty: &'static Class, cons: Rc<dyn Fn(Value)>) {
    let ty = unbox(ty);
    if ty == &r::STRING {
        cons(Value::str(""));
    } else if ty == &r::BOOLEAN_P {
        cons(Value::Bool(false));
    } else if ty == &r::BYTE_P {
        cons(Value::Byte(0));
    } else if ty == &r::INT_P {
        cons(Value::Int(0));
    } else if ty == &r::FLOAT_P {
        cons(Value::Float(0.0));
    } else if ty == &UNLOCKABLE_CONTENT_CLASS {
        cons(Value::obj(ContentRef { class: ty, content: Block::of(Blocks::core_shard()) }));
    } else if ty == &BLOCK_CLASS {
        cons(Block::of(Blocks::copper_wall()).to_value());
    } else if ty == &ITEM_CLASS {
        cons(Items::copper().to_value());
    } else if ty == &UNIT_TYPE_CLASS {
        cons(UnitType::of(UnitTypes::dagger()).to_value());
    } else if ty == &TEAM_CLASS {
        cons(Team::sharded().to_value());
    } else if ty == &r::COLOR {
        cons(Value::obj(Pal::accent.cpy()));
    } else if ty == &r::VEC2 {
        cons(Value::obj(Vec2::new(0.0, 0.0)));
    } else if ty == &r::POINT2 {
        cons(Value::obj(arc_core::math::geom::point2::Point2::new(0, 0)));
    } else if ty == &MAP_OBJECTIVE_CLASS {
        show_type_picker(OBJECTIVE_CLASSES, cons);
    } else if ty == &OBJECTIVE_MARKER_CLASS {
        show_type_picker(MARKER_CLASSES, cons);
    } else if ty.is_array() {
        cons(DynList::new_value(ty));
    } else {
        panic!("IllegalArgumentException: Provider for type {} not set up yet.", ty.name);
    }
}

/// The "add" dialog of the `MapObjective`/`ObjectiveMarker` providers.
fn show_type_picker(classes: &'static [&'static Class], cons: Rc<dyn Fn(Value)>) {
    let dialog = BaseDialog::new("@add");
    let d1 = dialog.clone();
    dialog
        .cont
        .pane_cons(move |p| {
            p.background(Some(Tex::button()));
            p.margin_right(14.0);
            p.defaults().size_wh(195.0, 56.0);

            let mut i = 0;
            for class in classes {
                let class: &'static Class = class;
                let (c, d) = (cons.clone(), d1.clone());
                let b = p.button_style(
                    &type_name_of_class(class),
                    Styles::flatt(),
                    Some(Rc::new(move || {
                        c(Value::Obj(new_obj_of(class)));
                        d.hide();
                    })),
                );
                b.get().left();
                if let Some(l) = b.get().get_label_cell() {
                    l.grow_x().left().pad_left(5.0).label_align(Align::left);
                }

                i += 1;
                if i % 3 == 0 {
                    p.row();
                }
            }
        })
        .scroll_x(false);

    dialog.add_close_button();
    dialog.show();
}

fn array_items(arr: &Obj) -> Vec<Value> {
    arr.borrow().downcast_ref::<DynList>().map(|l| l.items.clone()).unwrap_or_default()
}

/// The `Seq`/`Object[]` interpreter.
fn build_array(cont: &Rc<Table>, a: Args) {
    let Value::Obj(arr) = (a.get)() else { return };
    let elem = a.ty.get_component_type().expect("array component");
    let rebuild: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));

    let a2 = a.clone();
    let (arr2, rebuild2) = (arr.clone(), rebuild.clone());
    cont.table_cons(move |main| {
        main.margin4(0.0, 10.0, 0.0, 10.0);
        let a = a2;
        let (arr, rebuild) = (arr2, rebuild2);

        let (a_h, arr_h, rb_h) = (a.clone(), arr.clone(), rebuild.clone());
        let header = main
            .table_background_cons(Some(Tex::button()), move |t| {
                t.left();
                t.margin(10.0);

                if !a_h.name.is_empty() {
                    t.add_str(&format!("{}:", a_h.name)).color(&Pal::accent);
                }
                t.add_empty().grow_x();

                if let Some(rm) = a_h.remover.clone() {
                    t.button_icon_style(Icon::trash(), Styles::emptyi(), rm).fill().pad_right(4.0);
                }
                if let Some(ix) = a_h.indexer.clone() {
                    let i2 = ix.clone();
                    t.button_icon_style(Icon::upOpen(), Styles::emptyi(), Rc::new(move || ix(true))).fill().pad_right(4.0);
                    t.button_icon_style(Icon::downOpen(), Styles::emptyi(), Rc::new(move || i2(false))).fill().pad_right(4.0);
                }

                if !a_h.annos.contains(&Anno::Immutable) {
                    let (arr, rb) = (arr_h.clone(), rb_h.clone());
                    t.button_icon_style(
                        Icon::add(),
                        Styles::emptyi(),
                        Rc::new(move || {
                            let (arr, rb) = (arr.clone(), rb.clone());
                            get_provider(
                                elem,
                                Rc::new(move |res| {
                                    if let Some(l) = arr.borrow_mut().downcast_mut::<DynList>() {
                                        l.items.push(res);
                                    }
                                    let f = rb.borrow().clone();
                                    if let Some(f) = f {
                                        f();
                                    }
                                }),
                            );
                        }),
                    )
                    .fill();
                }
            })
            .grow_x()
            .height(46.0)
            .pad4(0.0, -10.0, 0.0, -10.0)
            .get();

        main.row();
        let (a_b, arr_b, rb_b) = (a.clone(), arr.clone(), rebuild.clone());
        main.table_cons(move |t| {
            let t = t.clone();
            let (a, arr, rb) = (a_b, arr_b, rb_b);
            let rb_set = rb.clone();
            let t2 = t.clone();
            let rebuild_fn: Rc<dyn Fn()> = Rc::new(move || {
                let t = t2.clone();
                t.clear();
                t.top();

                let items = array_items(&arr);
                if items.is_empty() {
                    t.set_background(Some(Tex::clear()));
                    t.margin(0.0);
                    t.set_size(0.0, 0.0);
                } else {
                    t.set_background(Some(Tex::button()));
                    t.margin(10.0);
                    t.margin_top(20.0);
                }

                let len = items.len();
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        t.row();
                    }
                    let item_ty = item.get_class().unwrap_or(&r::OBJECT);
                    let immutable = a.annos.contains(&Anno::Immutable);
                    let unordered = a.annos.contains(&Anno::Unordered);

                    let (arr_r, rb_r) = (arr.clone(), rb.clone());
                    let remover: Option<Rc<dyn Fn()>> = if immutable {
                        None
                    } else {
                        Some(Rc::new(move || {
                            if let Some(l) = arr_r.borrow_mut().downcast_mut::<DynList>() {
                                l.items.remove(index);
                            }
                            let f = rb_r.borrow().clone();
                            if let Some(f) = f {
                                f();
                            }
                        }))
                    };
                    let (arr_i, rb_i) = (arr.clone(), rb.clone());
                    let indexer: Option<Indexer> = if unordered {
                        None
                    } else {
                        Some(Rc::new(move |up: bool| {
                            let swap_with = if up && index > 0 {
                                Some(index - 1)
                            } else if !up && index + 1 < len {
                                Some(index + 1)
                            } else {
                                None
                            };
                            if let Some(o) = swap_with {
                                if let Some(l) = arr_i.borrow_mut().downcast_mut::<DynList>() {
                                    l.items.swap(index, o);
                                }
                                let f = rb_i.borrow().clone();
                                if let Some(f) = f {
                                    f();
                                }
                            }
                        }))
                    };
                    let (arr_g, arr_s, set) = (arr.clone(), arr.clone(), a.set.clone());
                    build(
                        &t,
                        Args {
                            name: String::new(),
                            ty: item_ty,
                            annos: a.annos.clone(),
                            remover,
                            indexer,
                            get: Rc::new(move || array_items(&arr_g)[index].clone()),
                            set: Rc::new(move |res| {
                                if let Some(l) = arr_s.borrow_mut().downcast_mut::<DynList>() {
                                    l.items[index] = res;
                                }
                                set(Value::Obj(arr_s.clone()));
                            }),
                        },
                    );
                }

                (a.set)(Value::Obj(arr.clone()));
            });
            *rb_set.borrow_mut() = Some(rebuild_fn.clone());
            rebuild_fn();
        })
        .pad_top(-10.0)
        .grow_x()
        .fill_y();
        let f = rebuild.borrow().clone();
        let _ = f;

        header.to_front();
    })
    .grow_x()
    .fill_y()
    .pad(4.0)
    .colspan(2);
}

/// `defaultInterpreter()`: an object with editable fields.
fn build_default(cont: &Rc<Table>, a: Args) {
    let Value::Obj(obj) = (a.get)() else { return };
    let a2 = a.clone();
    cont.table_cons(move |main| {
        let a = a2;
        main.margin4(0.0, 10.0, 0.0, 10.0);
        let a_h = a.clone();
        let header = main
            .table_background_cons(Some(Tex::button()), move |t| {
                t.left();
                t.margin(10.0);

                if !a_h.name.is_empty() {
                    t.add_str(&a_h.name).color(&Pal::accent);
                }
                t.add_empty().grow_x();

                let mut remove = None;
                if let Some(rm) = a_h.remover.clone() {
                    remove = Some(t.button_icon_style(Icon::trash(), Styles::emptyi(), rm).fill());
                }
                if let Some(ix) = a_h.indexer.clone() {
                    if let Some(rm) = &remove {
                        rm.pad_right(4.0);
                    }
                    let i2 = ix.clone();
                    t.button_icon_style(Icon::upOpen(), Styles::emptyi(), Rc::new(move || ix(true))).fill().pad_right(4.0);
                    t.button_icon_style(Icon::downOpen(), Styles::emptyi(), Rc::new(move || i2(false))).fill();
                }
            })
            .grow_x()
            .height(46.0)
            .pad4(0.0, -10.0, 0.0, 0.0 - 10.0)
            .get();

        main.row();
        let (ty, obj) = (a.ty, obj.clone());
        main.table_background_cons(Some(Tex::button()), move |t| {
            t.left();
            t.top().margin(10.0).margin_top(20.0);

            t.defaults().min_height(40.0).left();

            // the fields of the class hierarchy, root first (`Json.getFields`)
            let mut hierarchy: Vec<&'static Class> = Vec::new();
            let mut next = Some(ty);
            while let Some(c) = next {
                if c == &r::OBJECT {
                    break;
                }
                hierarchy.push(c);
                next = c.superclass;
            }

            let mut i = 0;
            for c in hierarchy.iter().rev() {
                for f in c.fields.iter() {
                    if f.is_transient() || f.is_static() || f.is_synthetic() {
                        continue;
                    }
                    let ft = unbox(f.type_);
                    // `completed` and `mapRegion` are private fields in Java
                    if f.name == "completed" || f.name == "mapRegion" || (f.modifiers & r::modifier::FINAL != 0 && (ft == &r::STRING || ft.is_primitive())) {
                        continue;
                    }
                    if i > 0 {
                        t.row();
                    }
                    i += 1;

                    let fname: &'static str = f.name;
                    let (o1, o2) = (obj.clone(), obj.clone());
                    build(
                        t,
                        Args {
                            name: fname.to_string(),
                            ty: f.type_,
                            annos: annos_for(fname),
                            remover: None,
                            indexer: None,
                            get: Rc::new(move || o1.borrow().get_field(fname)),
                            set: Rc::new(move |res| o2.borrow_mut().set_field(fname, res)),
                        },
                    );
                }
            }
        })
        .pad_top(-10.0)
        .grow_x()
        .fill_y();

        header.to_front();
    })
    .grow_x()
    .fill_y()
    .pad(4.0)
    .colspan(2);
}

/// `getInterpreter(obj.getClass()).build(...)` for an objective or marker (the tile's edit dialog).
pub fn build_object(cont: &Rc<Table>, type_name: &str, obj: &Obj) {
    let class = obj.borrow().get_class();
    let o = obj.clone();
    build(
        cont,
        Args {
            name: type_name.to_string(),
            ty: class,
            annos: vec![],
            remover: None,
            indexer: None,
            get: Rc::new(move || Value::Obj(o.clone())),
            set: Rc::new(|_| {}),
        },
    );
}

/// `MapObjectivesDialog`
pub struct MapObjectivesDialog {
    pub dialog: Rc<BaseDialog>,
    pub canvas: Rc<MapObjectivesCanvas>,
    out: RefCell<Rc<dyn Fn(Vec<Obj>)>>,
}

impl MapObjectivesDialog {
    /// `new MapObjectivesDialog()`
    pub fn new() -> Rc<MapObjectivesDialog> {
        let dialog = BaseDialog::new("@editor.objectives");
        dialog.clear();
        dialog.margin(0.0);

        let canvas = MapObjectivesCanvas::new();
        let this = Rc::new(MapObjectivesDialog { dialog: dialog.clone(), canvas: canvas.clone(), out: RefCell::new(Rc::new(|_| {})) });

        let overlay = Table::create();
        {
            let buttons = dialog.buttons.clone();
            buttons.defaults().size_wh(160.0, 64.0).pad(2.0);
            let d = dialog.clone();
            buttons.button_image("@back", Icon::left(), Rc::new(move || d.hide()));
            let c = canvas.clone();
            buttons.button_image(
                "@add",
                Icon::add(),
                Rc::new(move || {
                    let c = c.clone();
                    get_provider(&MAP_OBJECTIVE_CLASS, Rc::new(move |v| if let Value::Obj(o) = v { c.query(o) }));
                }),
            );
            let t2 = this.clone();
            buttons.button_image(
                "@edit.menu",
                Icon::edit(),
                Rc::new(move || {
                    let dialog = BaseDialog::new("@edit.menu");
                    dialog.add_close_button();
                    dialog.set_fill_parent(false);
                    let (t3, d2) = (t2.clone(), dialog.clone());
                    dialog.cont.table_background_cons(Some(Tex::button()), move |t| {
                        let style = Styles::cleart();
                        t.defaults().size_wh(280.0, 64.0).pad(2.0);

                        let (t4, d3) = (t3.clone(), d2.clone());
                        t.button_image_style(
                            "@copy.clipboard",
                            Icon::copy(),
                            style.clone(),
                            Rc::new(move || {
                                Vars::ui().show_info_fade("@copied");
                                let all = t4.canvas.objectives.borrow().clone();
                                Core::app().set_clipboard_text(&JsonIO::write(&Value::obj(MapObjectives::with_all(all))));
                                d3.hide();
                            }),
                        )
                        .disabled_by({
                            let t3 = t3.clone();
                            move |_| t3.canvas.objectives.borrow().is_empty()
                        })
                        .margin_left(12.0);
                        t.row();

                        let (t4, d3) = (t3.clone(), d2.clone());
                        let clip = Core::app().get_clipboard_text();
                        t.button_image_style(
                            "@load.clipboard",
                            Icon::download(),
                            style.clone(),
                            Rc::new(move || {
                                let text = Core::app().get_clipboard_text().unwrap_or_default();
                                let res = arc_core::rt::throwable::try_catch(|| match JsonIO::read(&MAP_OBJECTIVES_CLASS, &text) {
                                    Value::Obj(o) => o.borrow().downcast_ref::<MapObjectives>().map(|m| m.all.clone()).unwrap_or_default(),
                                    _ => Vec::new(),
                                });
                                match res {
                                    Ok(all) => t4.rebuild_objectives(all),
                                    Err(e) => {
                                        arc_core::util::log::Log::err(&format!("{e:?}"), &[]);
                                        Vars::ui().show_error_message("@waves.invalid");
                                    }
                                }
                                d3.hide();
                            }),
                        )
                        .disabled(clip.as_ref().is_none_or(|c| !c.starts_with('[')))
                        .margin_left(12.0);
                        t.row();

                        let (t4, d3) = (t3.clone(), d2.clone());
                        t.button_image_style(
                            "@clear",
                            Icon::none(),
                            style,
                            Rc::new(move || {
                                let (t5, d4) = (t4.clone(), d3.clone());
                                Vars::ui().show_confirm(
                                    "@confirm",
                                    "@settings.clear.confirm",
                                    Rc::new(move || {
                                        t5.rebuild_objectives(Vec::new());
                                        d4.hide();
                                    }),
                                );
                            }),
                        )
                        .margin_left(12.0);
                        t.row();
                    });

                    dialog.show();
                }),
            );

            if Vars::mobile() {
                let c = canvas.clone();
                let c2 = canvas.clone();
                buttons.button_image("@cancel", Icon::cancel(), Rc::new(move || c.stop_query())).visible_by(Rc::new(move || c2.is_querying()));
                let c = canvas.clone();
                let c2 = canvas.clone();
                buttons.button_image("@ok", Icon::ok(), Rc::new(move || c.place_query())).visible_by(Rc::new(move || c2.is_querying()));
            }

            overlay.set_fill_parent(true);
            overlay.margin(3.0);

            overlay.add(dialog.title_table.clone()).grow_x().fill_y();
            overlay.row();
            overlay.add_empty().grow();
            overlay.row();
            overlay.add(buttons).fill();
            dialog.add_close_listener();
        }

        dialog.stack(vec![Image::new_drawable(Some(Styles::black5())), canvas.clone(), overlay]).grow().pad(0.0).margin(0.0);

        let t2 = this.clone();
        dialog.hidden(Rc::new(move || {
            let out = t2.out.replace(Rc::new(|_| {}));
            let all = t2.canvas.objectives.borrow().clone();
            out(all);
        }));

        let t2 = this.clone();
        dialog.update(Rc::new(move || {
            if t2.dialog.has_keyboard() {
                t2.do_input();
            }
        }));

        this
    }

    fn do_input(&self) {
        let canvas = &self.canvas;
        let input = Core::input();
        if input.ctrl() && input.key_tap(KeyCode::c) {
            let mut pos = input.mouse();
            self.dialog.screen_to_local_coordinates(&mut pos);
            let us = canvas.unit_size;
            let paste_x = Mathf::round((pos.x - objWidth as f32 * us / 2.0) / us);
            let paste_y = Mathf::floor((pos.y - us) / us);
            let r1 = (paste_x as f32 + 0.0005, paste_y as f32 + 0.0005, 0.999f32, 0.999f32);
            let objectives = canvas.objectives.borrow().clone();
            for obj in objectives {
                let (ex, ey) = with_objective(&obj, |o| {
                    let (a, b) = o.editor();
                    (*a, *b)
                })
                .unwrap_or((0, 0));
                let r2 = ((ex - 2) as f32, (ey - 1) as f32, objWidth as f32, objHeight as f32);
                if r2.0 < r1.0 + r1.2 && r2.0 + r2.2 > r1.0 && r2.1 < r1.1 + r1.3 && r2.1 + r2.3 > r1.1 {
                    if let Ok(text) = JsonIO::json().to_json_known(&Value::Obj(obj), Some(&r::OBJECT)) {
                        Core::app().set_clipboard_text(&text);
                    }
                    break;
                }
            }
        }

        if input.ctrl() && input.key_tap(KeyCode::v) {
            let Some(text) = Core::app().get_clipboard_text() else { return };

            // in case serialization fails
            let _ = arc_core::rt::throwable::try_catch(|| {
                if let Value::Obj(obj) = JsonIO::read(&MAP_OBJECTIVE_CLASS, &text) {
                    let mut pos = Core::input().mouse();
                    self.dialog.screen_to_local_coordinates(&mut pos);
                    let us = canvas.unit_size;
                    let tx = Mathf::round((pos.x - objWidth as f32 * us / 2.0) / us);
                    let ty = Mathf::floor((pos.y - us) / us);
                    if canvas.tilemap().valid_place(tx, ty, None) {
                        with_objective(&obj, |o| {
                            let (a, b) = o.editor();
                            *a = tx;
                            *b = ty;
                        });
                        canvas.tilemap().create_tile_force(tx, ty, &obj, true);
                        canvas.objectives.borrow_mut().push(obj);
                    }
                }
            });
        }
    }

    /// `show(Seq<MapObjective> objectives, Cons<Seq<MapObjective>> out)`
    pub fn show_objectives(&self, objectives: Vec<Obj>, out: Rc<dyn Fn(Vec<Obj>)>) {
        *self.out.borrow_mut() = out;

        self.rebuild_objectives(objectives);
        self.dialog.show();
    }

    /// `rebuildObjectives(Seq<MapObjective> objectives)`
    pub fn rebuild_objectives(&self, objectives: Vec<Obj>) {
        let canvas = &self.canvas;
        canvas.clear_objectives();
        for o in &objectives {
            with_objective(o, |o| o.validate());
        }

        let editor_of = |o: &Obj| {
            with_objective(o, |o| {
                let (a, b) = o.editor();
                (*a, *b)
            })
            .unwrap_or((0, 0))
        };

        if !objectives.is_empty() && objectives.iter().any(|o| {
            let (x, y) = editor_of(o);
            x == -999 || y == -999
        }) {
            // If the objectives were previously programmatically made, then rebuild the structure.
            canvas.clear_objectives();

            // This is definitely NOT a good way to do it, but only insane people or people from the distant past would actually encounter this anyway.
            let w = objWidth + 2;
            let len = objectives.len() as i32 * w;
            let mut columns = objectives.len() as i32;
            let mut rows = 1;

            if len > bounds {
                rows = len / bounds;
                columns = bounds / w;
            }

            let mut i = 0;
            'outer: for y in 0..rows {
                for x in 0..columns {
                    if canvas.tilemap().create_tile(x * w, y, &objectives[i]) {
                        i += 1;
                    }
                    if i >= objectives.len() {
                        break 'outer;
                    }
                }
            }
        } else {
            for o in &objectives {
                let (x, y) = editor_of(o);
                canvas.tilemap().create_tile_force(x, y, o, true);
            }
        }

        *canvas.objectives.borrow_mut() = objectives;
    }

    /// `showContentSelect(ContentType type, Cons<T> cons, Boolf<T> check)`
    pub fn show_content_select(type_: Option<ContentType>, cons: Rc<dyn Fn(&'static dyn UnlockableT)>, check: Rc<dyn Fn(&'static dyn UnlockableT) -> bool>) {
        let dialog = BaseDialog::new("");
        let d1 = dialog.clone();
        dialog
            .cont
            .pane_style_cons(Styles::no_bar_pane(), move |t| {
                let mut list: Vec<&'static dyn UnlockableT> = Vec::new();
                match type_ {
                    None => {
                        list.extend(Vars::content().blocks().into_iter().map(|b| b as &'static dyn UnlockableT));
                        list.extend(Vars::content().items().into_iter().map(|b| b as &'static dyn UnlockableT));
                        list.extend(Vars::content().liquids().into_iter().map(|b| b as &'static dyn UnlockableT));
                        list.extend(Vars::content().units().into_iter().map(|b| b as &'static dyn UnlockableT));
                    }
                    Some(ty) => {
                        for c in Vars::content().get_by(ty).iter() {
                            if let Some(u) = c.as_unlockable() {
                                list.push(u);
                            }
                        }
                    }
                }

                let mut i = 0;
                for content in list {
                    if content.is_hidden() || !check(content) {
                        continue;
                    }
                    let is_air = (content as &dyn crate::ctype::content::ContentT).find_class::<crate::world::block::Block>().is_some_and(|b| std::ptr::addr_eq(b as *const _, crate::content::blocks::Blocks::air() as *const _ as *const crate::world::block::Block));
                    let region = if is_air {
                        Icon::none().as_texture_region_drawable().and_then(|r| r.get_region())
                    } else {
                        content.ui_icon.borrow().clone()
                    };
                    let (c2, d2) = (cons.clone(), d1.clone());
                    let img = t.image_region(&region.unwrap_or_default()).size(Vars::iconMed).pad(3.0).scaling(Scaling::fit);
                    img.get().add_listener(Rc::new(HandCursorListener::new()));
                    img.tooltip(&content.localized_name.borrow());
                    img.get().clicked(Rc::new(move || {
                        c2(content);
                        d2.hide();
                    }));

                    i += 1;
                    if i % 10 == 0 {
                        t.row();
                    }
                }
            })
            .fill();

        dialog.dialog.close_on_back();
        dialog.show();
    }

    /// `showTeamSelect(Cons<Team> cons)`
    pub fn show_team_select(cons: Rc<dyn Fn(&'static Team)>) {
        Self::show_team_select_null(false, Rc::new(move |t| {
            if let Some(t) = t {
                cons(t)
            }
        }));
    }

    /// `showTeamSelect(boolean allowNull, Cons<Team> cons)`
    pub fn show_team_select_null(allow_null: bool, cons: Rc<dyn Fn(Option<&'static Team>)>) {
        let dialog = BaseDialog::new("");

        dialog.cont.defaults().size(40.0).pad(4.0);

        if allow_null {
            let (c, d) = (cons.clone(), dialog.clone());
            dialog
                .cont
                .button_icon_style(
                    Icon::cancel(),
                    Styles::emptyi(),
                    Rc::new(move || {
                        c(None);
                        d.hide();
                    }),
                )
                .tooltip("@none");
        }

        for team in Team::base_teams().iter().flatten() {
            let team: &'static Team = team;
            let (c, d) = (cons.clone(), dialog.clone());
            let img = dialog.cont.image(Some(Tex::whiteui())).color(&team.color.get());
            img.get().add_listener(Rc::new(HandCursorListener::new()));
            img.tooltip(&team.localized());
            img.get().clicked(Rc::new(move || {
                c(Some(team));
                d.hide();
            }));
        }

        dialog.dialog.close_on_back();
        dialog.show();
    }
}
