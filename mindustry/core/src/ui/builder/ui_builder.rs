// port of: Mindustry-160.8/core/src/mindustry/ui/builder/UiBuilder.java

//! Builder-style API for building dialogs on servers.
//!
//! Port notes: Java's `NodeBuilder<T extends NodeBuilder<T>>` hierarchy is a data struct `NodeBuilder` (type + entries) wrapped by
//! one struct per node kind; the fluent methods are default methods of the trait `NodeBuilderT` (they return `Self`, like Java's `T`).
//! Children are owned by their parent entry (Java shares the reference; builders are not reused after `add` in practice).

use arc_core::graphics::color::Color;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::scaling::Scaling;

use crate::ui::builder::ui_dsl_parser::UiDslParser;
use crate::ui::builder::ui_dsl_writer::UiDslWriter;
use crate::ui::builder::ui_key::UiKey;

/// `parse(String source)`
pub fn parse(source: &str) -> TableBuilder {
    UiDslParser::parse(source)
}
/// `table()`
pub fn table() -> TableBuilder {
    TableBuilder::new()
}
/// `stack()`
pub fn stack() -> StackBuilder {
    StackBuilder::new()
}
/// `pane()`
pub fn pane() -> PaneBuilder {
    PaneBuilder::new()
}
/// `label(String text)`
pub fn label(text: &str) -> LabelBuilder {
    LabelBuilder::new().text(text)
}
/// `image()`
pub fn image() -> ImageBuilder {
    ImageBuilder::new()
}
/// `image(String region)`
pub fn image_region(region: &str) -> ImageBuilder {
    ImageBuilder::new().region(region)
}
/// `button(String text)`
pub fn button(text: &str) -> ButtonBuilder {
    ButtonBuilder::new().text(text)
}
/// `imageButton(String icon)`
pub fn image_button(icon: &str) -> ImageButtonBuilder {
    ImageButtonBuilder::new().icon(icon)
}
/// `field(String text)`
pub fn field(text: &str) -> FieldBuilder {
    FieldBuilder::new().text(text)
}
/// `check()`
pub fn check() -> CheckBuilder {
    CheckBuilder::new()
}
/// `check(String text)`
pub fn check_text(text: &str) -> CheckBuilder {
    CheckBuilder::new().text(text)
}
/// `slider(float min, float max, float step)`
pub fn slider(min: f32, max: f32, step: f32) -> SliderBuilder {
    SliderBuilder::new().min(min).max(max).step(step)
}
/// `space()`
pub fn space() -> SpaceBuilder {
    SpaceBuilder::new()
}
/// `defaults()`
pub fn defaults() -> DefaultsBuilder {
    DefaultsBuilder::new()
}
/// `buttonTable()`
pub fn button_table() -> ButtonTableBuilder {
    ButtonTableBuilder::new()
}

/// The value of an [`Entry`] (Java `Object`: `String`, `Float`, `Boolean` or a child `NodeBuilder`).
#[derive(Clone, Debug, PartialEq)]
pub enum EntryValue {
    Str(String),
    Float(f32),
    Bool(bool),
    Node(NodeBuilder),
}

/// `UiBuilder.Entry`
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub key: UiKey,
    pub value: EntryValue,
}

impl Entry {
    /// `Entry(UiKey key, Object value)`
    pub fn new(key: UiKey, value: EntryValue) -> Entry {
        Entry { key, value }
    }
}

/// `UiBuilder.NodeBuilder` (the data part: node type + ordered entries).
#[derive(Clone, Debug, PartialEq)]
pub struct NodeBuilder {
    pub type_: UiKey,
    pub entries: Vec<Entry>,
}

impl NodeBuilder {
    /// `NodeBuilder(UiKey type)`
    pub fn new(type_: UiKey) -> NodeBuilder {
        NodeBuilder { type_, entries: Vec::new() }
    }

    /// `write(Writes out)`
    pub fn write(&self, out: &mut Writes) {
        out.b(self.type_.ordinal());
        Self::write_entries(out, &self.entries);
    }

    /// `writeEntries(Writes out, Seq<Entry> entries)`
    pub fn write_entries(out: &mut Writes, entries: &[Entry]) {
        out.s(entries.len() as i32);
        for e in entries {
            Self::write_entry(out, e);
        }
    }

    /// `read(Reads in)`
    pub fn read(r#in: &mut Reads) -> NodeBuilder {
        let ord = r#in.ub();
        let type_ = *UiKey::all.get(ord as usize).unwrap_or_else(|| panic!("ArrayIndexOutOfBoundsException: Index {ord} out of bounds for length {}", UiKey::all.len()));
        let mut node = Self::create(type_);
        Self::read_entries(r#in, &mut node.entries);
        node
    }

    /// `readEntries(Reads in, Seq<Entry> entries)`
    pub fn read_entries(r#in: &mut Reads, entries: &mut Vec<Entry>) {
        let count = r#in.us();
        for _ in 0..count {
            entries.push(Self::read_entry(r#in));
        }
    }

    /// `create(UiKey type)`: an empty node of the given type (the Java subclass only matters for the fluent API).
    pub fn create(type_: UiKey) -> NodeBuilder {
        match type_ {
            UiKey::table | UiKey::pane | UiKey::stack | UiKey::label | UiKey::image | UiKey::button | UiKey::imageButton | UiKey::field | UiKey::check | UiKey::slider | UiKey::space | UiKey::defaults | UiKey::buttonTable => NodeBuilder::new(type_),
            _ => panic!("IllegalArgumentException: Unknown node type {type_}"),
        }
    }

    /// `writeEntry(Writes out, Entry e)`
    pub fn write_entry(out: &mut Writes, e: &Entry) {
        out.s(e.key.ordinal());
        match &e.value {
            EntryValue::Str(s) => {
                out.b(0);
                out.str(s);
            }
            EntryValue::Float(f) => {
                out.b(1);
                out.f(*f);
            }
            EntryValue::Bool(b) => {
                out.b(2);
                out.bool(*b);
            }
            EntryValue::Node(node) => {
                out.b(3);
                node.write(out);
            }
        }
    }

    /// `readEntry(Reads in)`
    pub fn read_entry(r#in: &mut Reads) -> Entry {
        let ord = r#in.us();
        let key = *UiKey::all.get(ord as usize).unwrap_or_else(|| panic!("ArrayIndexOutOfBoundsException: Index {ord} out of bounds for length {}", UiKey::all.len()));
        let tag = r#in.ub();
        let value = match tag {
            0 => EntryValue::Str(r#in.str()),
            1 => EntryValue::Float(r#in.f()),
            2 => EntryValue::Bool(r#in.bool()),
            3 => EntryValue::Node(NodeBuilder::read(r#in)),
            _ => panic!("ArcRuntimeException: Unknown entry value tag {tag}"),
        };
        Entry::new(key, value)
    }

    /// `str(UiKey key)`
    pub fn str(&self, key: UiKey) -> Option<&str> {
        self.entries.iter().find_map(|e| match &e.value {
            EntryValue::Str(s) if e.key == key => Some(s.as_str()),
            _ => None,
        })
    }

    /// `str(UiKey key, String def)`
    pub fn str_or<'a>(&'a self, key: UiKey, def: &'a str) -> &'a str {
        self.str(key).unwrap_or(def)
    }

    /// `num(UiKey key)`
    pub fn num(&self, key: UiKey) -> Option<f32> {
        self.entries.iter().find_map(|e| match &e.value {
            EntryValue::Float(f) if e.key == key => Some(*f),
            _ => None,
        })
    }

    /// `num(UiKey key, float def)`
    pub fn num_or(&self, key: UiKey, def: f32) -> f32 {
        self.num(key).unwrap_or(def)
    }

    /// `bool(UiKey key)`
    pub fn bool(&self, key: UiKey) -> bool {
        self.bool_or(key, false)
    }

    /// `bool(UiKey key, boolean def)`
    pub fn bool_or(&self, key: UiKey, def: bool) -> bool {
        self.entries
            .iter()
            .find_map(|e| match &e.value {
                EntryValue::Bool(b) if e.key == key => Some(*b),
                _ => None,
            })
            .unwrap_or(def)
    }
}

impl std::fmt::Display for NodeBuilder {
    /// `toString()`
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&UiDslWriter::write(self))
    }
}

/// The fluent methods of `NodeBuilder<T>`; `Self` plays the part of `T`.
pub trait NodeBuilderT: Sized {
    /// The node data of this builder.
    fn node(&self) -> &NodeBuilder;
    /// The node data of this builder.
    fn node_mut(&mut self) -> &mut NodeBuilder;
    /// The node data, consuming the builder.
    fn into_node(self) -> NodeBuilder;

    /// `prop(UiKey key, String value)`
    fn prop_str(mut self, key: UiKey, value: &str) -> Self {
        self.node_mut().entries.push(Entry::new(key, EntryValue::Str(value.to_string())));
        self
    }
    /// `prop(UiKey key, float value)`
    fn prop_float(mut self, key: UiKey, value: f32) -> Self {
        self.node_mut().entries.push(Entry::new(key, EntryValue::Float(value)));
        self
    }
    /// `prop(UiKey key, boolean value)`
    fn prop_bool(mut self, key: UiKey, value: bool) -> Self {
        self.node_mut().entries.push(Entry::new(key, EntryValue::Bool(value)));
        self
    }

    /// `id(String id)`
    fn id(self, id: &str) -> Self {
        self.prop_str(UiKey::id, id)
    }
    /// `condition(String cond)`
    fn condition(self, cond: &str) -> Self {
        self.prop_str(UiKey::condition, cond)
    }
    /// `grow()`
    fn grow(self) -> Self {
        self.prop_bool(UiKey::grow, true)
    }
    /// `growX()`
    fn grow_x(self) -> Self {
        self.prop_bool(UiKey::growX, true)
    }
    /// `growY()`
    fn grow_y(self) -> Self {
        self.prop_bool(UiKey::growY, true)
    }
    /// `fill()`
    fn fill(self) -> Self {
        self.prop_bool(UiKey::fill, true)
    }
    /// `fillX()`
    fn fill_x(self) -> Self {
        self.prop_bool(UiKey::fillX, true)
    }
    /// `fillY()`
    fn fill_y(self) -> Self {
        self.prop_bool(UiKey::fillY, true)
    }
    /// `expand()`
    fn expand(self) -> Self {
        self.prop_bool(UiKey::expand, true)
    }
    /// `expandX()`
    fn expand_x(self) -> Self {
        self.prop_bool(UiKey::expandX, true)
    }
    /// `expandY()`
    fn expand_y(self) -> Self {
        self.prop_bool(UiKey::expandY, true)
    }
    /// `width(float w)`
    fn width(self, w: f32) -> Self {
        self.prop_float(UiKey::width, w)
    }
    /// `height(float h)`
    fn height(self, h: f32) -> Self {
        self.prop_float(UiKey::height, h)
    }
    /// `size(float s)`
    fn size(self, s: f32) -> Self {
        self.prop_float(UiKey::size, s)
    }
    /// `minWidth(float w)`
    fn min_width(self, w: f32) -> Self {
        self.prop_float(UiKey::minWidth, w)
    }
    /// `maxWidth(float w)`
    fn max_width(self, w: f32) -> Self {
        self.prop_float(UiKey::maxWidth, w)
    }
    /// `minHeight(float h)`
    fn min_height(self, h: f32) -> Self {
        self.prop_float(UiKey::minHeight, h)
    }
    /// `maxHeight(float h)`
    fn max_height(self, h: f32) -> Self {
        self.prop_float(UiKey::maxHeight, h)
    }
    /// `pad(float p)`
    fn pad(self, p: f32) -> Self {
        self.prop_float(UiKey::pad, p)
    }
    /// `padTop(float p)`
    fn pad_top(self, p: f32) -> Self {
        self.prop_float(UiKey::padTop, p)
    }
    /// `padLeft(float p)`
    fn pad_left(self, p: f32) -> Self {
        self.prop_float(UiKey::padLeft, p)
    }
    /// `padBottom(float p)`
    fn pad_bottom(self, p: f32) -> Self {
        self.prop_float(UiKey::padBottom, p)
    }
    /// `padRight(float p)`
    fn pad_right(self, p: f32) -> Self {
        self.prop_float(UiKey::padRight, p)
    }
    /// `align(String align)`
    fn align(self, align: &str) -> Self {
        self.prop_str(UiKey::align, align)
    }
    /// `colspan(int c)`
    fn colspan(self, c: i32) -> Self {
        self.prop_float(UiKey::colspan, c as f32)
    }
    /// `uniform()`
    fn uniform(self) -> Self {
        self.prop_bool(UiKey::uniform, true)
    }
    /// `uniformX()`
    fn uniform_x(self) -> Self {
        self.prop_bool(UiKey::uniformX, true)
    }
    /// `uniformY()`
    fn uniform_y(self) -> Self {
        self.prop_bool(UiKey::uniformY, true)
    }
    /// `color(Color color)`
    fn color(self, color: &Color) -> Self {
        self.prop_str(UiKey::color, &color.to_string())
    }
    /// `color(String colorHex)`
    fn color_hex(self, color_hex: &str) -> Self {
        self.prop_str(UiKey::color, color_hex)
    }

    /// `write(Writes out)`
    fn write(&self, out: &mut Writes) {
        self.node().write(out);
    }
}

/// `UiBuilder.ContainerBuilder`: shared behavior for node types that can contain children (table, pane).
pub trait ContainerBuilderT: NodeBuilderT {
    /// `row()`
    fn row(mut self) -> Self {
        self.node_mut().entries.push(Entry::new(UiKey::row, EntryValue::Bool(true)));
        self
    }

    /// Generic nesting point - append any already-configured node as a child.
    /// `add(NodeBuilder<?> child)`
    fn add<C: NodeBuilderT>(mut self, child: C) -> Self {
        let child = child.into_node();
        self.node_mut().entries.push(Entry::new(child.type_, EntryValue::Node(child)));
        self
    }
}

impl NodeBuilderT for NodeBuilder {
    fn node(&self) -> &NodeBuilder {
        self
    }
    fn node_mut(&mut self) -> &mut NodeBuilder {
        self
    }
    fn into_node(self) -> NodeBuilder {
        self
    }
}

macro_rules! builder {
    ($(#[$m:meta])* $name:ident, $key:ident) => {
        $(#[$m])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name(pub NodeBuilder);

        impl $name {
            pub fn new() -> $name {
                $name(NodeBuilder::new(UiKey::$key))
            }
        }

        impl Default for $name {
            fn default() -> $name {
                $name::new()
            }
        }

        impl NodeBuilderT for $name {
            fn node(&self) -> &NodeBuilder {
                &self.0
            }
            fn node_mut(&mut self) -> &mut NodeBuilder {
                &mut self.0
            }
            fn into_node(self) -> NodeBuilder {
                self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

macro_rules! container {
    ($name:ident) => {
        impl ContainerBuilderT for $name {}
    };
}

builder!(
    /// `UiBuilder.StackBuilder`
    StackBuilder, stack
);
container!(StackBuilder);

builder!(
    /// `UiBuilder.TableBuilder`
    TableBuilder, table
);
container!(TableBuilder);

impl TableBuilder {
    /// `background(String name)`
    pub fn background(self, name: &str) -> TableBuilder {
        self.prop_str(UiKey::background, name)
    }
    /// `margin(float m)`
    pub fn margin(self, m: f32) -> TableBuilder {
        self.prop_float(UiKey::margin, m)
    }
    /// `wrap(boolean wrap)`
    pub fn wrap(self, wrap: bool) -> TableBuilder {
        self.prop_bool(UiKey::wrap, wrap)
    }
}

builder!(
    /// `UiBuilder.PaneBuilder`
    PaneBuilder, pane
);
container!(PaneBuilder);

impl PaneBuilder {
    /// `style(String style)`
    pub fn style(self, style: &str) -> PaneBuilder {
        self.prop_str(UiKey::style, style)
    }
}

builder!(
    /// `UiBuilder.LabelBuilder`
    LabelBuilder, label
);

impl LabelBuilder {
    /// `text(String text)`
    pub fn text(self, text: &str) -> LabelBuilder {
        self.prop_str(UiKey::text, text)
    }
    /// `wrap()`
    pub fn wrap(self) -> LabelBuilder {
        self.prop_bool(UiKey::wrap, true)
    }
    /// `style(String style)`
    pub fn style(self, style: &str) -> LabelBuilder {
        self.prop_str(UiKey::style, style)
    }
    /// `labelAlign(String align)`
    pub fn label_align(self, align: &str) -> LabelBuilder {
        self.prop_str(UiKey::labelAlign, align)
    }
}

builder!(
    /// `UiBuilder.ImageBuilder`
    ImageBuilder, image
);

impl ImageBuilder {
    /// `region(String region)`
    pub fn region(self, region: &str) -> ImageBuilder {
        self.prop_str(UiKey::region, region)
    }
    /// `placeholder(String placeholder)`
    pub fn placeholder(self, placeholder: &str) -> ImageBuilder {
        self.prop_str(UiKey::placeholder, placeholder)
    }
    /// `scaling(Scaling scaling)`
    pub fn scaling(self, scaling: Scaling) -> ImageBuilder {
        self.prop_str(UiKey::scaling, scaling.name())
    }
}

builder!(
    /// `UiBuilder.ButtonBuilder`
    ButtonBuilder, button
);

impl ButtonBuilder {
    /// `text(String text)`
    pub fn text(self, text: &str) -> ButtonBuilder {
        self.prop_str(UiKey::text, text)
    }
    /// `icon(String icon)`
    pub fn icon(self, icon: &str) -> ButtonBuilder {
        self.prop_str(UiKey::icon, icon)
    }
    /// `placeholder(String placeholder)`
    pub fn placeholder(self, placeholder: &str) -> ButtonBuilder {
        self.prop_str(UiKey::placeholder, placeholder)
    }
    /// `style(String style)`
    pub fn style(self, style: &str) -> ButtonBuilder {
        self.prop_str(UiKey::style, style)
    }
    /// `clicked(String result)`
    pub fn clicked(self, result: &str) -> ButtonBuilder {
        self.prop_str(UiKey::clicked, result)
    }
    /// `disabled(boolean disabled)`
    pub fn disabled(self, disabled: bool) -> ButtonBuilder {
        self.prop_bool(UiKey::disabled, disabled)
    }
    /// `group(String group)`
    pub fn group(self, group: &str) -> ButtonBuilder {
        self.prop_str(UiKey::group, group)
    }
    /// `checked(boolean checked)`
    pub fn checked(self, checked: bool) -> ButtonBuilder {
        self.prop_bool(UiKey::checked, checked)
    }
}

builder!(
    /// `UiBuilder.ImageButtonBuilder`
    ImageButtonBuilder, imageButton
);

impl ImageButtonBuilder {
    /// `icon(String icon)`
    pub fn icon(self, icon: &str) -> ImageButtonBuilder {
        self.prop_str(UiKey::icon, icon)
    }
    /// `placeholder(String placeholder)`
    pub fn placeholder(self, placeholder: &str) -> ImageButtonBuilder {
        self.prop_str(UiKey::placeholder, placeholder)
    }
    /// `style(String style)`
    pub fn style(self, style: &str) -> ImageButtonBuilder {
        self.prop_str(UiKey::style, style)
    }
    /// `clicked(String result)`
    pub fn clicked(self, result: &str) -> ImageButtonBuilder {
        self.prop_str(UiKey::clicked, result)
    }
    /// `disabled(boolean disabled)`
    pub fn disabled(self, disabled: bool) -> ImageButtonBuilder {
        self.prop_bool(UiKey::disabled, disabled)
    }
    /// `group(String group)`
    pub fn group(self, group: &str) -> ImageButtonBuilder {
        self.prop_str(UiKey::group, group)
    }
    /// `checked(boolean checked)`
    pub fn checked(self, checked: bool) -> ImageButtonBuilder {
        self.prop_bool(UiKey::checked, checked)
    }
}

builder!(
    /// `UiBuilder.FieldBuilder`
    FieldBuilder, field
);

impl FieldBuilder {
    /// `text(String text)`
    pub fn text(self, text: &str) -> FieldBuilder {
        self.prop_str(UiKey::text, text)
    }
    /// `hint(String hint)`
    pub fn hint(self, hint: &str) -> FieldBuilder {
        self.prop_str(UiKey::hint, hint)
    }
    /// `maxLength(int length)`
    pub fn max_length(self, length: i32) -> FieldBuilder {
        self.prop_float(UiKey::maxLength, length as f32)
    }
    /// `style(String style)`
    pub fn style(self, style: &str) -> FieldBuilder {
        self.prop_str(UiKey::style, style)
    }
    /// `enter(String result)`
    pub fn enter(self, result: &str) -> FieldBuilder {
        self.prop_str(UiKey::enter, result)
    }
    /// `disabled(boolean disabled)`
    pub fn disabled(self, disabled: bool) -> FieldBuilder {
        self.prop_bool(UiKey::disabled, disabled)
    }
}

builder!(
    /// `UiBuilder.CheckBuilder`
    CheckBuilder, check
);

impl CheckBuilder {
    /// `text(String text)`
    pub fn text(self, text: &str) -> CheckBuilder {
        self.prop_str(UiKey::text, text)
    }
    /// `checked(boolean checked)`
    pub fn checked(self, checked: bool) -> CheckBuilder {
        self.prop_bool(UiKey::checked, checked)
    }
    /// `style(String style)`
    pub fn style(self, style: &str) -> CheckBuilder {
        self.prop_str(UiKey::style, style)
    }
    /// `disabled(boolean disabled)`
    pub fn disabled(self, disabled: bool) -> CheckBuilder {
        self.prop_bool(UiKey::disabled, disabled)
    }
    /// `group(String group)`
    pub fn group(self, group: &str) -> CheckBuilder {
        self.prop_str(UiKey::group, group)
    }
}

builder!(
    /// `UiBuilder.SliderBuilder`
    SliderBuilder, slider
);

impl SliderBuilder {
    /// `min(float min)`
    pub fn min(self, min: f32) -> SliderBuilder {
        self.prop_float(UiKey::min, min)
    }
    /// `max(float max)`
    pub fn max(self, max: f32) -> SliderBuilder {
        self.prop_float(UiKey::max, max)
    }
    /// `step(float step)`
    pub fn step(self, step: f32) -> SliderBuilder {
        self.prop_float(UiKey::step, step)
    }
    /// `defaultValue(float value)`
    pub fn default_value(self, value: f32) -> SliderBuilder {
        self.prop_float(UiKey::defaultValue, value)
    }
    /// `style(String style)`
    pub fn style(self, style: &str) -> SliderBuilder {
        self.prop_str(UiKey::style, style)
    }
    /// `disabled(boolean disabled)`
    pub fn disabled(self, disabled: bool) -> SliderBuilder {
        self.prop_bool(UiKey::disabled, disabled)
    }
}

builder!(
    /// `UiBuilder.SpaceBuilder`
    SpaceBuilder, space
);

builder!(
    /// `UiBuilder.DefaultsBuilder`
    DefaultsBuilder, defaults
);

builder!(
    /// `UiBuilder.ButtonTableBuilder`
    ButtonTableBuilder, buttonTable
);
container!(ButtonTableBuilder);

impl ButtonTableBuilder {
    /// `style(String style)`
    pub fn style(self, style: &str) -> ButtonTableBuilder {
        self.prop_str(UiKey::style, style)
    }
    /// `clicked(String result)`
    pub fn clicked(self, result: &str) -> ButtonTableBuilder {
        self.prop_str(UiKey::clicked, result)
    }
    /// `margin(float m)`
    pub fn margin(self, m: f32) -> ButtonTableBuilder {
        self.prop_float(UiKey::margin, m)
    }
    /// `disabled(boolean disabled)`
    pub fn disabled(self, disabled: bool) -> ButtonTableBuilder {
        self.prop_bool(UiKey::disabled, disabled)
    }
    /// `group(String group)`
    pub fn group(self, group: &str) -> ButtonTableBuilder {
        self.prop_str(UiKey::group, group)
    }
    /// `checked(boolean checked)`
    pub fn checked(self, checked: bool) -> ButtonTableBuilder {
        self.prop_bool(UiKey::checked, checked)
    }
}
