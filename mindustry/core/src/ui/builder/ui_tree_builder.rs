// port of: Mindustry-160.8/core/src/mindustry/ui/builder/UiTreeBuilder.java

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::input::key_code::KeyCode;
use arc_core::rt::message_format::FmtArg;
use arc_core::scene::element::{Element, ElementExt, ElementRef};
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::check_box::CheckBox;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::image_button::{ImageButton, ImageButtonStyle};
use arc_core::scene::ui::label::{Label, LabelStyle};
use arc_core::scene::ui::layout::cell::Cell;
use arc_core::scene::ui::layout::stack::Stack;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::layout::wrap_table::WrapTable;
use arc_core::scene::ui::scroll_pane::{ScrollPane, ScrollPaneStyle};
use arc_core::scene::ui::slider::{Slider, SliderStyle};
use arc_core::scene::ui::text_button::{TextButton, TextButtonStyle};
use arc_core::scene::ui::text_field::{TextField, TextFieldStyle};
use arc_core::scene::ui::check_box::CheckBoxStyle;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;
use arc_core::util::strings::Strings;

use crate::mod_::data_image_packer::DataImagePacker;
use crate::ui::builder::menu_result::{MenuResult, MenuValue};
use crate::ui::builder::ui_builder::{Entry, EntryValue, NodeBuilder};
use crate::ui::builder::ui_key::UiKey;
use crate::ui::builder::ui_style_lookup::{StyleClass, UiStyleLookup};
use crate::ui::styles::Styles;
use crate::gen_::Icon;

/// `Cons<MenuResult>`
pub type ResultListener = Rc<dyn Fn(MenuResult)>;

/// Named elements (those with an explicit id), shared with the dialog that shows them.
pub type IdElements = Rc<RefCell<ObjectMap<String, ElementRef>>>;
/// Server-streamed images, keyed by region name.
pub type StreamedImages = Rc<RefCell<ObjectMap<String, Vec<Rc<Image>>>>>;

/// Builds a UI into an existing Table from a NodeBuilder tree.
pub struct UiTreeBuilder;

impl UiTreeBuilder {
    /// `build(Table root, NodeBuilder<?> builder)`
    pub fn build(root: &Table, builder: &NodeBuilder) -> BuildResult {
        Self::build_listener(root, builder, None)
    }

    /// `build(Table root, NodeBuilder<?> builder, Cons<MenuResult> resultListener)`
    pub fn build_listener(root: &Table, builder: &NodeBuilder, result_listener: Option<ResultListener>) -> BuildResult {
        let ctx = BuildContext::new(result_listener);
        build_into(root, &builder.entries, &ctx);
        BuildResult { id_elements: ctx.id_elements.clone(), images: ctx.images.clone() }
    }
}

fn class_cast(what: &str, key: UiKey) -> ! {
    panic!("ClassCastException: value of '{}' is not a {}", key.name(), what)
}

fn as_float(key: UiKey, value: &EntryValue) -> f32 {
    match value {
        EntryValue::Float(f) => *f,
        _ => class_cast("Float", key),
    }
}

fn as_string(key: UiKey, value: &EntryValue) -> &str {
    match value {
        EntryValue::Str(s) => s,
        _ => class_cast("String", key),
    }
}

fn build_into(table: &Table, entries: &[Entry], ctx: &Rc<BuildContext>) {
    // defaults{} only affects cells added later within this same block, not nested table/pane blocks
    let mut defaults: Vec<Entry> = Vec::new();

    for entry in entries {
        if entry.key == UiKey::row {
            table.row();
        } else if let EntryValue::Node(node) = &entry.value {
            if entry.key == UiKey::defaults {
                for e in &node.entries {
                    defaults.push(e.clone());
                }
                continue;
            }

            if let Some(cond) = node.str(UiKey::condition) {
                if !eval_condition(cond) {
                    continue; // condition false - node is not added at all
                }
            }

            let cell: Cell = if entry.key == UiKey::space {
                table.add_empty()
            } else {
                match add_node(entry.key, node, ctx) {
                    Some(element) => table.add_ref(element),
                    None => table.add_empty(),
                }
            };

            for d in &defaults {
                apply_cell_prop(&cell, d.key, &d.value);
            }
            for e in &node.entries {
                if !matches!(e.value, EntryValue::Node(_)) {
                    apply_cell_prop(&cell, e.key, &e.value);
                }
            }

            if let Some(id) = node.str(UiKey::id) {
                cell.name(id); // assigns element.name via Cell.name()
                let element = cell.data.element().unwrap_or_else(|| panic!("NullPointerException: cell element is null"));
                ctx.id_elements.borrow_mut().put(id.to_string(), element);
            }
        } else {
            apply_table_prop(table, entry.key, &entry.value); // a loose prop on this table's own body (background, margin, ...)
        }
    }
}

/// The `Table` part of a table-like element (`Table`, `WrapTable`, `Button`...).
fn table_of(e: &ElementRef) -> &Table {
    e.find_class::<Table>().unwrap_or_else(|| panic!("ClassCastException: not a Table"))
}

fn image_of_region(region: &str, placeholder: Option<&str>, ctx: &Rc<BuildContext>) -> Rc<Image> {
    let image = Image::new_drawable(Some(find_drawable_placeholder(region, placeholder)));
    // track server-streamed images so that they can be reloaded when streaming finishes
    if region.starts_with(DataImagePacker::serverRegionPrefix) {
        ctx.track_image(region, image.clone());
    }
    image
}

/// Constructs the element for one node, adds it to the parent table, and returns its cell.
fn add_node(type_: UiKey, node: &NodeBuilder, ctx: &Rc<BuildContext>) -> Option<ElementRef> {
    Some(match type_ {
        UiKey::table => {
            let bg = node.str(UiKey::background);
            let t: ElementRef = if node.bool(UiKey::wrap) { WrapTable::new() } else { Table::create() };
            let tt = table_of(&t);
            if let Some(bg) = bg {
                tt.background(Some(find_drawable(bg)));
            }
            if let Some(margin) = node.num(UiKey::margin) {
                tt.margin(margin);
            }

            build_into(tt, &node.entries, ctx); // recurse with a fresh defaults scope
            t
        }
        UiKey::stack => {
            let stack = Stack::new(vec![]);
            stack.set_touchable(Touchable::childrenOnly);

            //simplified creation compared to table; no cells are involved
            for entry in &node.entries {
                if let EntryValue::Node(child) = &entry.value {
                    if let Some(cond) = child.str(UiKey::condition) {
                        if !eval_condition(cond) {
                            continue;
                        }
                    }

                    let Some(element) = add_node(entry.key, child, ctx) else { continue }; // unknown/unsupported node - skip for forward compat
                    if let Some(id) = child.str(UiKey::id) {
                        element.set_name(Some(id));
                        ctx.id_elements.borrow_mut().put(id.to_string(), element.clone());
                    }
                    if let Some(color_str) = child.str(UiKey::color) {
                        // Apply color if provided
                        element.set_color(&Strings::parse_color_or(color_str, Color::white));
                    }

                    stack.add(element);
                }
            }
            stack
        }
        UiKey::pane => {
            let inner = Table::create();
            build_into(&inner, &node.entries, ctx);
            let pane = ScrollPane::new(Some(inner));
            apply_style(node, |s: Rc<ScrollPaneStyle>| pane.set_style(s));
            pane
        }
        UiKey::label => {
            let label = Label::new(node.str_or(UiKey::text, ""));
            label.set_wrap(node.bool(UiKey::wrap));
            if let Some(label_align) = node.str(UiKey::labelAlign) {
                label.set_alignment(parse_align(label_align));
            }
            apply_style(node, |s: Rc<LabelStyle>| label.set_style(s));
            label
        }
        UiKey::image => {
            let region = node.str(UiKey::region).unwrap_or_else(|| node.str_or(UiKey::icon, "error"));
            let image = image_of_region(region, node.str(UiKey::placeholder), ctx);
            if let Some(scl) = node.str(UiKey::scaling) {
                if let Some(scaling) = Scaling::value_of(scl) {
                    image.set_scaling(scaling);
                }
            }
            image
        }
        UiKey::button => {
            let btn = TextButton::new(node.str_or(UiKey::text, ""));
            apply_style(node, |s: Rc<TextButtonStyle>| btn.set_style(s));

            if let Some(icon) = node.str(UiKey::icon) {
                let icon_image = image_of_region(icon, node.str(UiKey::placeholder), ctx);
                icon_image.set_scaling(Scaling::fit);
                let table = table_of_class(&*btn);
                table.add(icon_image).size(32.0);
                table.get_cells().reverse();
            }
            wire_button(&(btn.clone() as ElementRef), node, ctx);
            btn
        }
        UiKey::imageButton => {
            let icon = node.str(UiKey::icon);
            let btn = ImageButton::new_icon(icon.map(|icon| find_drawable_placeholder(icon, node.str(UiKey::placeholder))));
            // track server-streamed images so that they can be reloaded when streaming finishes
            if let Some(icon) = icon {
                if icon.starts_with(DataImagePacker::serverRegionPrefix) {
                    ctx.track_image(icon, btn.get_image());
                }
            }
            apply_style(node, |s: Rc<ImageButtonStyle>| btn.set_style(s));
            wire_button(&(btn.clone() as ElementRef), node, ctx);
            btn
        }
        UiKey::field => {
            let field = TextField::new(Some(node.str_or(UiKey::text, "")));
            if let Some(hint) = node.str(UiKey::hint) {
                field.set_message_text(Some(hint));
            }
            field.set_max_length(match node.num(UiKey::maxLength) {
                None => 1000,
                Some(max_len) => (max_len as i32).min(1000),
            });
            if let Some(enter) = node.str(UiKey::enter) {
                let enter = enter.to_string();
                let ctx = ctx.fire_handle();
                field.key_down_key(KeyCode::enter, Rc::new(move || ctx.fire_result(&enter)));
            }
            apply_style(node, |s: Rc<TextFieldStyle>| field.set_style(s));
            field
        }
        UiKey::check => {
            let box_ = CheckBox::new(node.str_or(UiKey::text, ""));
            box_.set_checked(node.bool(UiKey::checked));
            if let Some(group) = node.str(UiKey::group) {
                ctx.group(group).add(box_.clone());
            }
            apply_style(node, |s: Rc<CheckBoxStyle>| box_.set_style(s));
            box_
        }
        UiKey::slider => {
            let slider = Slider::new(node.num_or(UiKey::min, 0.0), node.num_or(UiKey::max, 1.0), node.num_or(UiKey::step, 0.1), false);
            if let Some(def) = node.num(UiKey::defaultValue) {
                slider.set_value(def);
            }
            apply_style(node, |s: Rc<SliderStyle>| slider.set_style(s));

            let text = node.str(UiKey::text).map(str::to_string);
            let use_bundle = text.as_ref().is_some_and(|t| t.starts_with('@'));
            let bundle_key = if use_bundle { text.as_ref().map(|t| t[1..].to_string()) } else { None };

            let weak = Rc::downgrade(&slider);
            let label = Label::new_prov(Rc::new(move || {
                let value = weak.upgrade().map_or(0.0, |s| s.get_value());
                let formatted = Strings::auto_fixed(value, 2);
                if let Some(bundle_key) = &bundle_key {
                    Core::bundle().format(bundle_key, &[FmtArg::Str(formatted)])
                } else if let Some(text) = &text {
                    format!("{text}: {formatted}")
                } else {
                    formatted
                }
            }));
            label.set_alignment(Align::center);
            label.set_touchable(Touchable::disabled);
            label.set_style(Styles::outline_label());
            Stack::new(vec![slider as ElementRef, label as ElementRef])
        }
        UiKey::buttonTable => {
            let btn = Button::new();
            //can use any button style
            if !apply_style(node, |s: Rc<TextButtonStyle>| btn.set_style(Rc::new(s.button.clone()))) {
                apply_style(node, |s: Rc<ImageButtonStyle>| btn.set_style(Rc::new(s.button.clone())));
            }
            if let Some(margin) = node.num(UiKey::margin) {
                btn.margin(margin);
            }
            build_into(table_of_class(&*btn), &node.entries, ctx); // build the button's own contents into it, like table/pane
            wire_button(&(btn.clone() as ElementRef), node, ctx);
            btn
        }
        _ => return None,
    })
}

fn table_of_class(e: &dyn Element) -> &Table {
    e.find_class::<Table>().unwrap_or_else(|| panic!("ClassCastException: not a Table"))
}

/// Looks up a style by the node's "style" value (if set) and applies it via the given setter; no-op if absent/unknown.
/// `applyStyle(NodeBuilder<?> node, Class<S> styleType, Cons<S> setter)`
fn apply_style<S: StyleClass>(node: &NodeBuilder, setter: impl FnOnce(Rc<S>)) -> bool {
    let Some(name) = node.str(UiKey::style) else { return false };
    match UiStyleLookup::get::<S>(name) {
        Some(style) => {
            setter(style);
            true
        }
        None => false,
    }
}

/// Sets up the click callback and button group, if present.
/// `wireButton(Button element, NodeBuilder<?> node, BuildContext ctx)`
fn wire_button(element: &ElementRef, node: &NodeBuilder, ctx: &Rc<BuildContext>) {
    if let Some(group) = node.str(UiKey::group) {
        ctx.group(group).add(element.clone());
    }

    let button = element.find_class::<Button>().unwrap_or_else(|| panic!("ClassCastException: not a Button"));
    button.set_checked(node.bool(UiKey::checked));

    if let (Some(result), Some(_)) = (node.str(UiKey::clicked), &ctx.result_listener) {
        let result = result.to_string();
        let ctx = ctx.fire_handle();
        element.clicked(Rc::new(move || ctx.fire_result(&result)));
    }
}

/// Properties that apply to the table itself rather than to a cell (found loose in a table's body).
fn apply_table_prop(table: &Table, key: UiKey, value: &EntryValue) {
    match key {
        UiKey::background => table.set_background(Some(find_drawable(as_string(key, value)))),
        UiKey::margin => {
            table.margin(as_float(key, value));
        }
        UiKey::align => {
            table.align(parse_align(as_string(key, value)));
        }
        _ => {}
    }
}

fn apply_cell_prop(cell: &Cell, key: UiKey, value: &EntryValue) {
    if matches!(value, EntryValue::Bool(true)) {
        match key {
            UiKey::grow => {
                cell.grow();
            }
            UiKey::growX => {
                cell.grow_x();
            }
            UiKey::growY => {
                cell.grow_y();
            }
            UiKey::fill => {
                cell.fill();
            }
            UiKey::fillX => {
                cell.fill_x();
            }
            UiKey::fillY => {
                cell.fill_y();
            }
            UiKey::expand => {
                cell.expand();
            }
            UiKey::expandX => {
                cell.expand_x();
            }
            UiKey::expandY => {
                cell.expand_y();
            }
            UiKey::uniform => {
                cell.uniform();
            }
            UiKey::uniformX => {
                cell.uniform_x();
            }
            UiKey::uniformY => {
                cell.uniform_y();
            }
            //not a cell property, technically, only applies to buttons/sliders/text fields
            UiKey::disabled => {
                if let Some(e) = cell.data.element() {
                    if let Some(f) = e.vt().set_disabled {
                        f(&*e, true);
                    }
                }
            }
            _ => {}
        }
    } else {
        match key {
            UiKey::width => {
                cell.width(as_float(key, value));
            }
            UiKey::height => {
                cell.height(as_float(key, value));
            }
            UiKey::size => {
                cell.size(as_float(key, value));
            }
            UiKey::minWidth => {
                cell.min_width(as_float(key, value));
            }
            UiKey::maxWidth => {
                cell.max_width(as_float(key, value));
            }
            UiKey::minHeight => {
                cell.min_height(as_float(key, value));
            }
            UiKey::maxHeight => {
                cell.max_height(as_float(key, value));
            }
            UiKey::pad => {
                cell.pad(as_float(key, value));
            }
            UiKey::padTop => {
                cell.pad_top(as_float(key, value));
            }
            UiKey::padLeft => {
                cell.pad_left(as_float(key, value));
            }
            UiKey::padBottom => {
                cell.pad_bottom(as_float(key, value));
            }
            UiKey::padRight => {
                cell.pad_right(as_float(key, value));
            }
            UiKey::align => {
                cell.align(parse_align(as_string(key, value)));
            }
            UiKey::colspan => {
                cell.colspan(as_float(key, value) as i32);
            }
            UiKey::color => {
                //technically not a layout property, but all elements have it, so it's applied here
                if let EntryValue::Str(s) = value {
                    cell.color(&Strings::parse_color_or(s, Color::white));
                }
            }
            _ => {}
        }
    }
}

/// `findDrawable(String name)`
fn find_drawable(name: &str) -> DrawableRef {
    find_drawable_placeholder(name, Some("error"))
}

/// @param placeholder shown instead of the error sprite if `name` isn't streamed from the server yet
/// `findDrawable(String name, String placeholder)`
fn find_drawable_placeholder(name: &str, placeholder: Option<&str>) -> DrawableRef {
    let atlas = Core::atlas();
    if atlas.has(name) {
        return atlas.drawable(name);
    }
    //icons are a fallback (TODO: bad idea?)
    if let Some(result) = Icon::icons().get(&name.to_string()) {
        return result.clone();
    }

    if let Some(placeholder) = placeholder {
        return find_drawable_placeholder(placeholder, None);
    }
    atlas.drawable("nomap") // no placeholder provided, use the default of the map preview texture
}

/// Evaluates a condition string: "portrait", "landscape", or "width|height >=|>|<|<= number".
/// `evalCondition(String cond)`
fn eval_condition(cond: &str) -> bool {
    let cond = cond.trim_matches(|c: char| c <= ' ');
    if cond == "portrait" {
        return Core::graphics().is_portrait();
    }
    if cond == "landscape" {
        return !Core::graphics().is_portrait();
    }

    let parts: Vec<&str> = cond.split([' ', '\t', '\n', '\u{0B}', '\u{0C}', '\r']).filter(|p| !p.is_empty()).collect();
    if parts.len() != 3 {
        return true; // malformed - don't block layout
    }

    let dim = match parts[0] {
        "width" => Core::scene().get_width() / arc_core::scene::ui::layout::scl::Scl::scl(1.0),
        "height" => Core::scene().get_height() / arc_core::scene::ui::layout::scl::Scl::scl(1.0),
        _ => 0.0,
    };
    let num = Strings::parse_float_or(parts[2], f32::NAN);

    if num.is_nan() {
        return true;
    }

    match parts[1] {
        ">=" => dim >= num,
        ">" => dim > num,
        "<=" => dim <= num,
        "<" => dim < num,
        _ => true,
    }
}

/// `parseAlign(String value)`
fn parse_align(value: &str) -> i32 {
    match value {
        "center" => Align::center,
        "top" => Align::top,
        "bottom" => Align::bottom,
        "left" => Align::left,
        "right" => Align::right,
        "topLeft" => Align::topLeft,
        "topRight" => Align::topRight,
        "bottomLeft" | "botLeft" => Align::bottomLeft,
        "bottomRight" | "botRight" => Align::bottomRight,
        _ => Align::center,
    }
}

/// `BuildContext`
struct BuildContext {
    result_listener: Option<ResultListener>,
    id_elements: IdElements,
    button_groups: RefCell<ObjectMap<String, Rc<ButtonGroup<dyn Element>>>>,
    images: StreamedImages,
}

/// What a click/enter callback keeps of its [`BuildContext`]: the result listener and a weak handle on the id map (the map owns the
/// elements that own the callback, so a strong reference would be a cycle; the dialog that shows the menu keeps the map alive).
struct FireHandle {
    result_listener: ResultListener,
    id_elements: Weak<RefCell<ObjectMap<String, ElementRef>>>,
}

impl BuildContext {
    /// `BuildContext(Cons<MenuResult> resultListener)`
    fn new(result_listener: Option<ResultListener>) -> Rc<BuildContext> {
        Rc::new(BuildContext {
            result_listener,
            id_elements: Rc::new(RefCell::new(ObjectMap::new())),
            button_groups: RefCell::new(ObjectMap::new()),
            images: Rc::new(RefCell::new(ObjectMap::new())),
        })
    }

    /// `group(String name)`
    fn group(&self, name: &str) -> Rc<ButtonGroup<dyn Element>> {
        let key = name.to_string();
        if let Some(g) = self.button_groups.borrow().get(&key) {
            return g.clone();
        }
        let g = ButtonGroup::<dyn Element>::new();
        self.button_groups.borrow_mut().put(key, g.clone());
        g
    }

    /// `ctx.images.get(region, Seq::new).add(image)`
    fn track_image(&self, region: &str, image: Rc<Image>) {
        let key = region.to_string();
        let mut images = self.images.borrow_mut();
        if let Some(list) = images.get_mut(&key) {
            list.push(image);
        } else {
            images.put(key, vec![image]);
        }
    }

    fn fire_handle(&self) -> FireHandle {
        FireHandle {
            result_listener: self.result_listener.clone().unwrap_or_else(|| panic!("NullPointerException: resultListener is null")),
            id_elements: Rc::downgrade(&self.id_elements),
        }
    }
}

impl FireHandle {
    /// `fireResult(BuildContext ctx, String result)`
    fn fire_result(&self, result: &str) {
        let Some(id_elements) = self.id_elements.upgrade() else { return };
        let mut res = MenuResult::new_result(Some(result.to_string()));
        let elements: Vec<(String, ElementRef)> = id_elements.borrow().entries().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (key, el) in elements {
            if let Some(s) = el.find_class::<Slider>() {
                res.values.put(key, MenuValue::Float(s.get_value()));
            } else if let Some(slider) = el.find_class::<Stack>().and_then(|stack| {
                let children = stack.get_children();
                children.first().and_then(|c| c.find_class::<Slider>()).map(|s| s.get_value())
            }) {
                res.values.put(key, MenuValue::Float(slider));
            } else if let Some(f) = el.find_class::<TextField>() {
                res.values.put(key, MenuValue::Str(f.get_text()));
            } else if let Some(c) = el.find_class::<CheckBox>() {
                res.values.put(key, MenuValue::Bool(c.is_checked()));
            }
            //the only thing distinguishing buttons that can be checked is that they have a style for it; it's just not visible otherwise.
            else if let Some(b) = el.find_class::<Button>() {
                if b.get_style().checked.is_some() {
                    res.values.put(key, MenuValue::Bool(b.is_checked()));
                }
            }
        }
        (self.result_listener)(res);
    }
}

/// Result of building a NodeBuilder: named elements (those with an explicit id), plus any server-streamed images, keyed by region name
pub struct BuildResult {
    pub id_elements: IdElements,
    pub images: StreamedImages,
}
