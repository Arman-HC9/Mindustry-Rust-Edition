// port of: Mindustry-160.8/core/src/mindustry/logic/LStatement.java

//! A statement is an intermediate representation of an instruction, to be used mostly in UI.
//! Contains all relevant variable information.
//!
//! Port notes: the fields of the Java classes are read and written by name through the generated `LogicIO`
//! (`LogicStatementProcessor`); here each statement lists its serialized fields in declaration order through
//! the [`stmt_io!`] macro, with [`FieldToken`] giving the text form of each field (strings, ints, booleans, enums).

use std::any::Any;
use std::rc::Rc;

use arc_core::util::align::Align;
use crate::vars::Vars;

use crate::logic::l_assembler::LAssembler;
use crate::logic::l_category::LCategory;
use crate::logic::l_executor::LInstruction;

/// The text form of a statement field (`out.append(field)` / `valueOf(token)`).
pub trait FieldToken: Sized {
    fn to_token(&self) -> String;
    /// `None`: the Java `valueOf` would throw.
    fn from_token(token: &str) -> Option<Self>;
}

impl FieldToken for String {
    fn to_token(&self) -> String {
        self.clone()
    }

    fn from_token(token: &str) -> Option<Self> {
        Some(token.to_string())
    }
}

impl FieldToken for i32 {
    fn to_token(&self) -> String {
        self.to_string()
    }

    /// `Integer.valueOf`
    fn from_token(token: &str) -> Option<Self> {
        arc_core::rt::java::parse_int(token, 10).ok()
    }
}

impl FieldToken for bool {
    fn to_token(&self) -> String {
        self.to_string()
    }

    /// `Boolean.valueOf`
    fn from_token(token: &str) -> Option<Self> {
        Some(arc_core::rt::java::parse_boolean(token))
    }
}

/// Implements [`FieldToken`] for `java_enum!` enums (`name()` / `valueOf`).
#[macro_export]
macro_rules! enum_field_token {
    ($($t:ty),* $(,)?) => {
        $(impl $crate::logic::l_statement::FieldToken for $t {
            fn to_token(&self) -> String {
                self.name().to_string()
            }

            fn from_token(token: &str) -> Option<Self> {
                <$t>::value_of(token)
            }
        })*
    };
}

/// Declares the serialized fields of a statement (in Java declaration order): `name()`, `write_fields`, `read_field`.
#[macro_export]
macro_rules! stmt_io {
    ($name:expr $(, $field:ident)* $(,)?) => {
        fn name(&self) -> &'static str {
            $name
        }

        fn write_fields(&self) -> Vec<String> {
            vec![$($crate::logic::l_statement::FieldToken::to_token(&self.$field)),*]
        }

        #[allow(unused_assignments, unused_mut, unused_variables)]
        fn read_field(&mut self, index: usize, token: &str) -> bool {
            let mut i = 0;
            $(
                if index == i {
                    return match $crate::logic::l_statement::FieldToken::from_token(token) {
                        Some(v) => {
                            self.$field = v;
                            true
                        }
                        None => false,
                    };
                }
                i += 1;
            )*
            false
        }

        /// `getClass().getSimpleName()` of the statement (the Rust struct has the same name as the Java class)
        fn class_simple_name(&self) -> &'static str {
            let full = std::any::type_name::<Self>();
            full.rsplit("::").next().unwrap_or(full)
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
    };
}

/// `LStatement`
pub trait LStatement {
    /// the `@RegisterStatement` name
    fn name(&self) -> &'static str;

    /// the serialized (non-transient) fields as text, in declaration order
    fn write_fields(&self) -> Vec<String>;

    /// sets the serialized field `index` from its text form; `false` if the Java `valueOf` would throw
    fn read_field(&mut self, index: usize, token: &str) -> bool;

    /// `getClass().getSimpleName()` (provided by [`stmt_io!`])
    fn class_simple_name(&self) -> &'static str;

    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// `typeName()`
    fn type_name(&self) -> String {
        self.class_simple_name().replace("Statement", "")
    }

    /// `statementKey()`
    fn statement_key(&self) -> String {
        self.type_name().to_lowercase()
    }

    /// `name()` of Java (the bundle/tooltip name): the class name without "Statement", with spaces inserted
    fn display_name(&self) -> String {
        arc_core::util::strings::Strings::insert_spaces(&self.type_name())
    }

    /// `localizedName()`
    fn localized_name(&self) -> String {
        if logic_localization() {
            arc_core::core::Core::bundle().get_or(&format!("instruction.{}", self.statement_key()), &self.display_name())
        } else {
            self.display_name()
        }
    }

    /// `build(LAssembler builder)`
    fn build(&self, builder: &LAssembler) -> Option<Rc<dyn LInstruction>>;

    /// `afterRead()`
    fn after_read(&mut self) {}

    /// `build(Table table)`: the statement's editor UI. `ctx.st` is the shared cell holding this statement (closures of
    /// the UI capture it and mutate through `borrow_mut`; the cell is borrowed immutably while this method runs).
    fn build_ui(&self, ctx: &crate::logic::l_canvas::StatementCtx, table: &arc_core::scene::ui::layout::table::Table) {
        let _ = (ctx, table);
    }

    /// `setupUI()`
    fn setup_ui(&mut self, elem: &Rc<crate::logic::l_canvas::StatementElem>) {
        let _ = elem;
    }

    /// `saveUI()`
    fn save_ui(&mut self, elem: &Rc<crate::logic::l_canvas::StatementElem>) {
        let _ = elem;
    }

    /// `category()`
    fn category(&self) -> &'static LCategory {
        LCategory::unknown()
    }

    /// `useWrapping()`
    fn use_wrapping(&self) -> bool {
        true
    }

    /// `hidden()`
    fn hidden(&self) -> bool {
        false
    }

    /// Privileged instructions are only allowed in world processors.
    /// `privileged()`
    fn privileged(&self) -> bool {
        false
    }

    /// If true, this statement is considered useless with privileged processors and is not allowed in them.
    /// `nonPrivileged()`
    fn non_privileged(&self) -> bool {
        false
    }

    /// `write(StringBuilder out)`
    fn write(&self, out: &mut String) {
        out.push_str(self.name());
        for f in self.write_fields() {
            out.push(' ');
            out.push_str(&f);
        }
    }

    /// `name()`: the lowercase simple class name without the "Statement" suffix, used for bundles/tooltips
    /// `copy()`
    fn copy(&self) -> Option<Box<dyn LStatement>> {
        let mut build = String::new();
        self.write(&mut build);
        // assume privileged when copying, because there's no way privileged instructions can appear here anyway, and the instructions get validated on load anyway
        let mut read = LAssembler::read(&build, true);
        if read.is_empty() { None } else { Some(read.remove(0)) }
    }
}

/// `logicLocalization()`
pub fn logic_localization() -> bool {
    arc_core::core::Core::settings().get_bool_or("logiclocalization", true)
}

/// `bundle(String key)`
pub fn bundle(key: &str) -> String {
    if !logic_localization() {
        return key.to_string();
    }
    arc_core::core::Core::bundle().get_or(&format!("name.token.{key}"), key)
}

/// `bundle(Enum<?> value)`: `class_simple_name` is `value.getClass().getSimpleName()`, `name` is `value.name()`.
pub fn bundle_enum(class_simple_name: &str, name: &str, symbol: Option<&str>) -> String {
    if let Some(sym) = symbol {
        return select_translate(sym);
    }
    let label_key = format!("{}.label.{}", class_simple_name.to_lowercase(), name.to_lowercase());
    if logic_localization() && arc_core::core::Core::bundle().has(&label_key) {
        return arc_core::core::Core::bundle().get(&label_key);
    }
    name.to_string()
}

/// `selectTranslate(String text)`
pub fn select_translate(text: &str) -> String {
    if text.is_empty() || !logic_localization() {
        return text.to_string();
    }
    match text {
        "not" | "and" | "or" | "b-and" | "xor" | "flip" | "always" => bundle(text),
        _ => text.to_string(),
    }
}

/// `nameToAlign`
pub fn name_to_align() -> &'static [(&'static str, i32)] {
    &[
        ("center", Align::center),
        ("top", Align::top),
        ("bottom", Align::bottom),
        ("left", Align::left),
        ("right", Align::right),
        ("topLeft", Align::topLeft),
        ("topRight", Align::topRight),
        ("bottomLeft", Align::bottomLeft),
        ("bottomRight", Align::bottomRight),
    ]
}

/// `alignToName`
pub fn align_to_name(align: i32) -> Option<&'static str> {
    name_to_align().iter().find(|(_, a)| *a == align).map(|(n, _)| *n)
}

/// `LStatement.nameToAlign.get(name)`
pub fn name_to_align_get(name: &str) -> Option<i32> {
    name_to_align().iter().find(|(n, _)| *n == name).map(|(_, a)| *a)
}

/// Sanitizes variable input strings from text fields into values that will not break logic parsing.
/// `sanitize(String value)`
pub fn sanitize(value: &str) -> String {
    let c: Vec<u16> = value.encode_utf16().collect();
    if c.is_empty() {
        return "null".to_string();
    } else if c.len() == 1 {
        let ch = c[0];
        if ch == '"' as u16 || ch == ';' as u16 || ch == ' ' as u16 || ch == '\n' as u16 || ch == '\t' as u16 || ch == '#' as u16 {
            return "invalid".to_string();
        }
    } else {
        let mut res: Vec<u16> = Vec::with_capacity(c.len());
        if c[0] == '"' as u16 && c[c.len() - 1] == '"' as u16 {
            res.push('"' as u16);
            // escape characters that would otherwise break out of the string or corrupt it.
            let mut i = 1;
            while i < c.len() - 1 {
                let ch = c[i];
                // exception: allow escape sequences in strings: \n, \", \\, uXXXX
                if ch == '\\' as u16 && i + 1 < c.len() - 1 {
                    let next = c[i + 1];
                    if next == '"' as u16 || next == '\\' as u16 || next == 'n' as u16 {
                        res.push(ch);
                        res.push(next);
                        i += 2; // consumed the escape target too
                        continue;
                    } else if next == 'u' as u16 && i + 5 < c.len() - 1 && is_hex(&c, i + 2) {
                        res.extend_from_slice(&c[i..i + 6]);
                        i += 6; // consumed u and the 4 hex digits too
                        continue;
                    }
                }
                match ch {
                    x if x == '"' as u16 => res.extend("\\\"".encode_utf16()),
                    x if x == '\\' as u16 => res.extend("\\\\".encode_utf16()),
                    x if x == '\n' as u16 => res.extend("\\n".encode_utf16()),
                    _ => res.push(ch),
                }
                i += 1;
            }
            res.push('"' as u16);
        } else {
            // otherwise, strip out/replace anything the tokenizer would treat as a delimiter or
            // comment start for an unquoted token: semicolons, spaces, quotes, tabs, newlines and '#'
            for &ch in &c {
                res.push(match ch {
                    x if x == ';' as u16 => 's' as u16,
                    x if x == '"' as u16 => '\'' as u16,
                    x if x == ' ' as u16 || x == '\t' as u16 || x == '\n' as u16 || x == '#' as u16 => '_' as u16,
                    _ => ch,
                });
            }
        }
        return String::from_utf16_lossy(&res);
    }
    value.to_string()
}

/// True if the 4 characters at value[from..from+3] are all hex digits.
fn is_hex(value: &[u16], from: usize) -> bool {
    (from..from + 4).all(|i| arc_core::rt::java::char_digit(value[i], 16) != -1)
}

// ---------------------------------------------------------------------------------------------------------------
// UI helpers (the `protected` layout utilities of LStatement.java)

use std::cell::RefCell;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::math::geom::vec2::Vec2;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use arc_core::scene::ui::button::{Button, ButtonStyle};
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::layout::cell::Cell as UiCell;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::TextField;

use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::logic::l_canvas::LCanvas;
use crate::ui::styles::Styles;

/// a value that [`show_select`] can offer: an enum constant (or a plain string)
pub trait Selectable: Clone + PartialEq + 'static {
    /// `bundle(e)`
    fn label(&self) -> String;

    /// the tooltip key for enum constants: `(class simple name, constant name)`
    fn tip(&self) -> Option<(String, String)> {
        None
    }
}

impl Selectable for String {
    fn label(&self) -> String {
        bundle(self)
    }
}

/// Implements [`Selectable`] for `java_enum!` enums.
#[macro_export]
macro_rules! selectable_enum {
    ($($t:ident),* $(,)?) => {
        $(impl $crate::logic::l_statement::Selectable for $t {
            fn label(&self) -> String {
                $crate::logic::l_statement::bundle_enum(stringify!($t), self.name(), None)
            }

            fn tip(&self) -> Option<(String, String)> {
                Some((stringify!($t).to_string(), self.name().to_string()))
            }
        })*
    };
}

/// Implements [`Selectable`] for the enums whose label is their `symbol` (`LogicOp`, `ConditionOp`).
#[macro_export]
macro_rules! selectable_symbol_enum {
    ($($t:ident),* $(,)?) => {
        $(impl $crate::logic::l_statement::Selectable for $t {
            fn label(&self) -> String {
                $crate::logic::l_statement::bundle_enum(stringify!($t), self.name(), Some(self.symbol()))
            }

            fn tip(&self) -> Option<(String, String)> {
                Some((stringify!($t).to_string(), self.name().to_string()))
            }
        })*
    };
}

/// `param(Cell<Label> label)`
pub fn param(statement_name: &str, label: &UiCell<arc_core::scene::ui::label::Label>) {
    let text = format!("{}.{}", statement_name, label.get().get_text().trim());
    LCanvas::tooltip(label, &text);
}

/// `field(Table table, String value, Cons<String> setter)`
pub fn field(table: &Table, value: &str, setter: Rc<dyn Fn(String)>) -> UiCell<TextField> {
    table
        .field_style(Some(value), Styles::node_field(), Some(Rc::new(move |s: String| setter(sanitize(&s)))))
        .size_wh(180.0, 40.0)
        .pad(2.0)
        .color(&table.color())
}

/// `fields(Table table, String desc, String value, Cons<String> setter)`
pub fn fields_desc(st_name: &str, table: &Table, desc: &str, value: &str, setter: Rc<dyn Fn(String)>) -> UiCell<TextField> {
    fields_desc_after(st_name, table, desc, LCanvas::is_compact(), value, setter)
}

/// `fields(Table table, String value, Cons<String> setter)`
pub fn fields(table: &Table, value: &str, setter: Rc<dyn Fn(String)>) -> UiCell<TextField> {
    field(table, value, setter).width(180.0)
}

/// `fields(Table table, String desc, boolean nameAfterField, String value, Cons<String> setter)`
pub fn fields_desc_after(st_name: &str, table: &Table, desc: &str, name_after_field: bool, value: &str, setter: Rc<dyn Fn(String)>) -> UiCell<TextField> {
    let sub = Table::create();
    sub.set_color(&table.color());
    table.add(sub.clone());
    let width = 180.0;
    let text = bundle(desc);
    let st_name = st_name.to_string();

    if name_after_field {
        let result = field(&sub, value, setter).width(width).pad_right(4.0).left();
        let label = sub.add_str(&text).pad_right(12.0);
        param(&st_name, &label);
        result
    } else {
        let label = sub.add_str(&text).pad_left(10.0);
        param(&st_name, &label);
        field(&sub, value, setter).width(width).pad_right(10.0).left()
    }
}

/// Adds color edit button
/// `col(Table table, String value, Cons<Color> setter)`
pub fn col(table: &Table, value: &str, setter: Rc<dyn Fn(Color)>) -> UiCell<Button> {
    let value = value.to_string();
    table
        .button_cons_style(
            move |b| {
                b.image(Some(Icon::pencilSmall()));
                let setter = setter.clone();
                let value = value.clone();
                b.clicked(Rc::new(move || {
                    let mut current = Pal::accent;
                    if let Some(rest) = value.strip_prefix('%') {
                        if let Ok(c) = arc_core::rt::throwable::try_catch(|| Color::value_of(rest)) {
                            current = c;
                        }
                    }

                    if let Some(p) = Vars::ui().picker.borrow().as_ref() {
                        p.show(current, setter.clone());
                    }
                }));
            },
            Rc::new(Styles::logict().button.clone()),
            Rc::new(|| {}),
        )
        .size(40.0)
        .pad_left(-11.0)
        .color(&table.color())
}

/// `showSelect(Button b, T[] values, T current, Cons<T> getter, int cols, Cons<Cell> sizer)`
pub fn show_select<T: Selectable>(b: &Rc<Button>, values: &[T], current: &T, getter: Rc<dyn Fn(T)>, cols: i32, sizer: Rc<dyn Fn(&UiCell<arc_core::scene::ui::text_button::TextButton>)>) {
    let (values, current) = (values.to_vec(), current.clone());
    show_select_table(
        b,
        Rc::new(move |t, hide| {
            let group = ButtonGroup::<Button>::new();
            let mut i = 0;
            t.defaults().size_wh(60.0, 38.0);

            for p in &values {
                let btn_text = p.label();
                let (g, h, pp) = (getter.clone(), hide.clone(), p.clone());
                let c = t.button_style(&btn_text, Styles::logic_togglet(), Some(Rc::new(move || {
                    g(pp.clone());
                    h();
                })));
                sizer(&c);
                if let Some((cls, name)) = p.tip() {
                    LCanvas::tooltip_enum(&c, &cls, &name);
                }
                c.checked(current == *p).group(&group);

                i += 1;
                if i % cols == 0 {
                    t.row();
                }
            }
        }),
    );
}

/// `showSelect(Button b, T[] values, T current, Cons<T> getter)`
pub fn show_select_default<T: Selectable>(b: &Rc<Button>, values: &[T], current: &T, getter: Rc<dyn Fn(T)>) {
    show_select(b, values, current, getter, 4, Rc::new(|_| {}));
}

/// `fieldAlignSelect(Table t, Prov<String> get, Cons<String> set, boolean hor, boolean ver)`
pub fn field_align_select(t: &Table, get: Rc<dyn Fn() -> String>, set: Rc<dyn Fn(String)>, hor: bool, ver: bool) {
    t.button_cons_style(
        move |b| {
            b.image(Some(Icon::pencilSmall()));
            let (get, set, bw) = (get.clone(), set.clone(), Rc::downgrade(b));
            b.clicked(Rc::new(move || {
                let Some(b) = bw.upgrade() else { return };
                let current = get();
                let cur = current.strip_prefix('@').and_then(name_to_align_get).unwrap_or(-1);
                let set = set.clone();
                show_align_select(&b, cur, Rc::new(move |align| set(format!("@{}", align_to_name(align).unwrap_or("")))), hor, ver);
            }));
        },
        Rc::new(Styles::logict().button.clone()),
        Rc::new(|| {}),
    )
    .size(40.0)
    .color(&t.color())
    .left()
    .pad_left(-10.0);
}

const ALIGNS: [&str; 9] = ["topLeft", "top", "topRight", "left", "center", "right", "bottomLeft", "bottom", "bottomRight"];

/// `showAlignSelect(Button b, int current, Intc setter, boolean hor, boolean ver)`
pub fn show_align_select(b: &Rc<Button>, current: i32, setter: Rc<dyn Fn(i32)>, hor: bool, ver: bool) {
    show_select_table(
        b,
        Rc::new(move |t, hide| {
            t.defaults().size_wh(150.0, 40.0);

            let mut i = 0;
            for align in ALIGNS {
                let val = name_to_align_get(align).expect("align");
                if !hor && !Align::is_center_horizontal(val) {
                    continue;
                }
                if !ver && !Align::is_center_vertical(val) {
                    continue;
                }
                let (s, h) = (setter.clone(), hide.clone());
                t.button_style(&bundle(align), Styles::logic_togglet(), Some(Rc::new(move || {
                    s(val);
                    h();
                })))
                .checked(current == val)
                .grow();

                i += 1;
                if i % 3 == 0 {
                    t.row();
                }
            }
        }),
    );
}

/// the select popup (an anonymous `Table` clamping its preferred size to the screen)
struct SelectTable {
    table: Table,
}

impl std::ops::Deref for SelectTable {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}

arc_core::impl_element!(SelectTable, table, SelectTable::VT);

impl SelectTable {
    const VT: ElementVt = ElementVt {
        class_name: "mindustry.logic.LStatement$1",
        get_pref_height: |this| (Table::VT.get_pref_height)(this).min(Core::graphics().get_height() as f32),
        get_pref_width: |this| (Table::VT.get_pref_width)(this).min(Core::graphics().get_width() as f32),
        ..Table::VT
    };
}

/// `showSelectTable(Button b, Cons2<Table, Runnable> hideCons)`
pub fn show_select_table(b: &Rc<Button>, hide_cons: Rc<dyn Fn(&Rc<Table>, Rc<dyn Fn()>)>) {
    show_select_table_cb(b, hide_cons, Rc::new(|| {}));
}

/// `showSelectTable(Button b, Cons2<Table, Runnable> hideCons, Runnable hideCallback)`
pub fn show_select_table_cb(b: &Rc<Button>, hide_cons: Rc<dyn Fn(&Rc<Table>, Rc<dyn Fn()>)>, hide_callback: Rc<dyn Fn()>) {
    let t = new_element(SelectTable { table: Table::new() });
    Table::init(&*t);
    t.set_background(Some(Tex::paneSolid()));
    t.margin(4.0);

    // triggers events behind the element to simulate deselection
    let hitter = arc_core::scene::element::BaseElement::create();

    let hide: Rc<dyn Fn()> = {
        let (hitter, t, cb) = (hitter.clone(), t.clone(), hide_callback.clone());
        Rc::new(move || {
            let h = hitter.clone();
            arc_core::rt::main_post::post(move || {
                h.remove();
            });
            t.actions(vec![Actions::fade_out_interp(0.3, Some(&arc_core::math::interp::fade)) as _, Actions::remove() as _]);
            cb();
        })
    };

    hitter.set_fill_parent(true);
    hitter.tapped(hide.clone());

    Core::scene().add(hitter.clone());
    Core::scene().add(t.clone());

    {
        let (bw, tw, hitter, cb) = (Rc::downgrade(b), Rc::downgrade(&t), hitter.clone(), hide_callback.clone());
        t.update(Rc::new(move || {
            let (Some(b), Some(t)) = (bw.upgrade(), tw.upgrade()) else { return };
            if b.parent().is_none() || !b.is_descendant_of(&*Core::scene().root()) {
                let (hitter, t, cb) = (hitter.clone(), t.clone(), cb.clone());
                arc_core::rt::main_post::post(move || {
                    hitter.remove();
                    t.remove();
                    cb();
                });
                return;
            }

            let mut v = Vec2::new(b.get_width() / 2.0, b.get_height() / 2.0);
            b.local_to_stage_coordinates(&mut v);
            t.set_position_align(v.x, v.y, Align::center);
            if t.get_width() > Core::scene().get_width() {
                t.set_width(Core::graphics().get_width() as f32);
            }
            if t.get_height() > Core::scene().get_height() {
                t.set_height(Core::graphics().get_height() as f32);
            }
            t.keep_in_stage();
            t.invalidate_hierarchy();
            t.pack();
        }));
    }
    t.actions(vec![Actions::alpha(0.0) as _, Actions::fade_in_interp(0.3, Some(&arc_core::math::interp::fade)) as _]);

    {
        let hide = hide.clone();
        t.top()
            .pane_cons(move |inner| {
                inner.top();
                hide_cons(inner, hide.clone());
            })
            .pad(0.0)
            .top()
            .scroll_x(false);
    }

    t.pack();
    let _ = (ButtonStyle::default, ElementRef::clone, RefCell::new(0));
}

/// A weak handle on a statement table (the root of a statement UI may be a `WrapTable`, so it is not an `Rc<Table>`).
#[derive(Clone)]
pub struct TableHandle(std::rc::Weak<dyn Element>);

impl TableHandle {
    pub fn of(table: &Table) -> TableHandle {
        TableHandle(Rc::downgrade(&table.self_ref()))
    }

    /// runs `f` on the table if it still exists
    pub fn with(&self, f: impl FnOnce(&Table)) {
        if let Some(t) = self.0.upgrade() {
            if let Some(tb) = t.find_class::<Table>() {
                f(tb);
            }
        }
    }
}

/// `(v) -> field = v` for a `String` field of the statement behind `ctx`
#[macro_export]
macro_rules! set_str {
    ($ctx:expr, $t:ty, $f:ident) => {{
        let c = $ctx.clone();
        let setter: std::rc::Rc<dyn Fn(String)> = std::rc::Rc::new(move |v: String| {
            c.with::<$t, _>(|s| s.$f = v);
        });
        setter
    }};
}

/// `table.button(b -> { b.label(() -> bundle(get)); b.clicked(() -> showSelect(b, values, get, set, cols, sizer)); }, Styles.logict, () -> {})`
#[allow(clippy::too_many_arguments)]
pub fn select_button<T: Selectable>(table: &Table, get: Rc<dyn Fn() -> T>, values: Rc<dyn Fn() -> Vec<T>>, set: Rc<dyn Fn(T)>, cols: i32, sizer: Rc<dyn Fn(&UiCell<arc_core::scene::ui::text_button::TextButton>)>) -> UiCell<Button> {
    select_button_with(table, get, values, set, cols, sizer, false)
}

/// The same button with `b.label(..).growX().wrap().labelAlign(Align.center)`
#[allow(clippy::too_many_arguments)]
pub fn select_button_wrap<T: Selectable>(table: &Table, get: Rc<dyn Fn() -> T>, values: Rc<dyn Fn() -> Vec<T>>, set: Rc<dyn Fn(T)>, cols: i32, sizer: Rc<dyn Fn(&UiCell<arc_core::scene::ui::text_button::TextButton>)>) -> UiCell<Button> {
    select_button_with(table, get, values, set, cols, sizer, true)
}

#[allow(clippy::too_many_arguments)]
fn select_button_with<T: Selectable>(table: &Table, get: Rc<dyn Fn() -> T>, values: Rc<dyn Fn() -> Vec<T>>, set: Rc<dyn Fn(T)>, cols: i32, sizer: Rc<dyn Fn(&UiCell<arc_core::scene::ui::text_button::TextButton>)>, wrap: bool) -> UiCell<Button> {
    table.button_cons_style(
        move |b| {
            let g2 = get.clone();
            let label = b.label(Rc::new(move || g2().label()));
            if wrap {
                label.grow_x().wrap().label_align(arc_core::util::align::Align::center);
            }
            let (get, values, set, sizer, bw) = (get.clone(), values.clone(), set.clone(), sizer.clone(), Rc::downgrade(b));
            b.clicked(Rc::new(move || {
                let Some(b) = bw.upgrade() else { return };
                show_select(&b, &values(), &get(), set.clone(), cols, sizer.clone());
            }));
        },
        Rc::new(Styles::logict().button.clone()),
        Rc::new(|| {}),
    )
}

/// `showSelect(...)` with the default 4 columns, as a button
pub fn select_button_default<T: Selectable>(table: &Table, get: Rc<dyn Fn() -> T>, values: Rc<dyn Fn() -> Vec<T>>, set: Rc<dyn Fn(T)>) -> UiCell<Button> {
    select_button(table, get, values, set, 4, Rc::new(|_| {}))
}

/// An icon grid row of a select popup: `i.button(new TextureRegionDrawable(item.uiIcon), Styles.flati, iconSmall, () -> pick(item))`, 6 per row.
pub fn icon_grid(i: &Table, entries: &[(arc_core::graphics::g2d::texture_region::TextureRegion, String)], pick: Rc<dyn Fn(String)>, hide: Rc<dyn Fn()>, count: &mut i32) {
    use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
    for (icon, name) in entries {
        let (pick, hide, name) = (pick.clone(), hide.clone(), name.clone());
        i.button_icon_style_size(Some(Rc::new(TextureRegionDrawable::new_region(icon))), Styles::flati(), Vars::iconSmall, Rc::new(move || {
            pick(name.clone());
            hide();
        }))
        .size(40.0);

        *count += 1;
        if *count % 6 == 0 {
            i.row();
        }
    }
}

/// `(ui icon, name)` of the unlocked (and visible) content of the given list
pub fn unlocked_entries<T: ?Sized + crate::ctype::unlockable_content::UnlockableT>(list: Vec<&'static T>, extra: impl Fn(&T) -> bool) -> Vec<(arc_core::graphics::g2d::texture_region::TextureRegion, String)> {
    use crate::ctype::unlockable_content::UnlockableExt;
    list.into_iter()
        .filter(|u| u.unlocked_now() && !u.is_hidden() && extra(u))
        .filter_map(|u| {
            let icon = crate::ctype::unlockable_content::UnlockableT::unlockable(u).ui_icon.borrow().clone()?;
            Some((icon, u.as_mappable()?.name.clone()))
        })
        .collect()
}

/// The tabbed content popup of the `sensor`/`setprop` statements: one icon button per tab on top, the selected tab below.
pub fn tabbed_popup(t: &Rc<Table>, selected: Rc<std::cell::Cell<usize>>, icons: Vec<arc_core::scene::style::drawable::DrawableRef>, tables: Vec<Rc<Table>>) {
    use arc_core::scene::ui::layout::stack::Stack;
    let stack = Stack::new(vec![tables[selected.get()].clone() as ElementRef]);
    let group = ButtonGroup::<Button>::new();

    let n = icons.len();
    for (i, icon) in icons.into_iter().enumerate() {
        let (sel, stack2, tables2, tw) = (selected.clone(), stack.clone(), tables.clone(), Rc::downgrade(t));
        t.button_icon_style(icon, Styles::square_togglei(), Rc::new(move || {
            sel.set(i);

            stack2.clear_children();
            stack2.add_child(tables2[i].clone());

            if let Some(t) = tw.upgrade() {
                if let Some(pp) = t.parent().and_then(|p| p.parent()) {
                    pp.pack();
                    pp.invalidate_hierarchy();
                }
            }
        }))
        .height(50.0)
        .grow_x()
        .checked(selected.get() == i)
        .group(&group);
    }
    t.row();
    t.add(stack).colspan(n as i32).width(240.0).left();
}

/// a column of `bundle(property)` buttons (the sensors / settable properties tab)
pub fn property_buttons(i: &Table, list: Vec<crate::logic::l_access::LAccess>, pick: Rc<dyn Fn(String)>, hide: Rc<dyn Fn()>) {
    for sensor in list {
        let (pick, hide) = (pick.clone(), hide.clone());
        let name = sensor.name().to_string();
        let c = i
            .button_style(&bundle_enum("LAccess", sensor.name(), None), Styles::flatt(), Some(Rc::new(move || {
                pick(format!("@{name}"));
                hide();
            })))
            .size_wh(240.0, 40.0);
        LCanvas::tooltip_enum(&c, "LAccess", sensor.name());
        c.row();
    }
}

/// a column of status effect buttons (the status tab of `setprop`)
pub fn status_buttons(i: &Table, only_shown: bool, pick: Rc<dyn Fn(String)>, hide: Rc<dyn Fn()>) {
    for status in Vars::content().status_effects() {
        let u = crate::ctype::unlockable_content::UnlockableT::unlockable(status);
        if only_shown && (!crate::ctype::unlockable_content::UnlockableExt::unlocked_now(status) || !status.show.get()) {
            continue;
        }
        if std::ptr::eq(status, crate::content::status_effects::StatusEffects::none()) {
            continue;
        }
        let err = Core::atlas().find("error");
        let icon: arc_core::scene::style::drawable::DrawableRef = match u.ui_icon.borrow().clone() {
            Some(r) if !(r.texture.as_ref().zip(err.texture.as_ref()).is_some_and(|(a, b)| Rc::ptr_eq(a, b)) && r.u == err.u && r.v == err.v) => Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&r)),
            _ => Icon::effect(),
        };
        let (pick, hide, name) = (pick.clone(), hide.clone(), u.name.clone());
        i.button_image_style_size(&u.localized_name.borrow(), icon, Styles::flatt(), Vars::iconSmall, Rc::new(move || {
            pick(format!("@status-{name}"));
            hide();
        }))
        .size_wh(240.0, 40.0)
        .margin_left(5.0)
        .row();
    }
}

/// like [`unlocked_entries`] without the `unlockedNow` test (only `hidden` is skipped)
pub fn unlocked_entries_all<T: ?Sized + crate::ctype::unlockable_content::UnlockableT>(list: Vec<&'static T>) -> Vec<(arc_core::graphics::g2d::texture_region::TextureRegion, String)> {
    list.into_iter()
        .filter(|u| !crate::ctype::unlockable_content::UnlockableExt::is_hidden(*u))
        .filter_map(|u| {
            let icon = crate::ctype::unlockable_content::UnlockableT::unlockable(u).ui_icon.borrow().clone()?;
            Some((icon, u.as_mappable()?.name.clone()))
        })
        .collect()
}
