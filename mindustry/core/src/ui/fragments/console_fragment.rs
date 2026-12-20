// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/ConsoleFragment.java

// PORT-INCOMPLETE: `injectConsoleVariables` (the script API has no `Vars.player`/`Vars.world` yet, so no variables are injected), the mobile
// buttons (`TextInput`, `FileChooser.open("js")`).

//! Port notes: like `ChatFragment`, the Java `Table` that overrides `draw()` is a fill-parent group made of the input row and a messages element.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{Element, ElementExt, FnElement};
use arc_core::scene::ui::label::{Label, LabelStyle};
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::layout::widget_group::WidgetGroup;
use arc_core::scene::ui::text_field::{TextField, TextFieldStyle};
use arc_core::util::align::Align;

use crate::game::event_type::Trigger;
use crate::input::binding::Binding;
use crate::ui::fonts::Fonts;
use crate::vars::Vars;

const MESSAGES_SHOWN: i32 = 30;

struct State {
    messages: RefCell<Vec<String>>,
    open: Cell<bool>,
    shown: Cell<bool>,
    chatfield: RefCell<Option<Rc<TextField>>>,
    fieldlabel: RefCell<Option<Rc<Label>>>,
    history: RefCell<Vec<String>>,
    history_pos: Cell<i32>,
    scroll_pos: Cell<i32>,
    root: RefCell<Option<Rc<WidgetGroup>>>,
    input_table: RefCell<Option<Rc<Table>>>,
}

/// `ConsoleFragment`
pub struct ConsoleFragment {
    s: Rc<State>,
}

impl Default for ConsoleFragment {
    fn default() -> Self {
        Self::new()
    }
}

impl ConsoleFragment {
    /// `new ConsoleFragment()`
    pub fn new() -> ConsoleFragment {
        ConsoleFragment {
            s: Rc::new(State {
                messages: RefCell::new(Vec::new()),
                open: Cell::new(false),
                shown: Cell::new(false),
                chatfield: RefCell::new(None),
                fieldlabel: RefCell::new(None),
                history: RefCell::new(vec![String::new()]),
                history_pos: Cell::new(0),
                scroll_pos: Cell::new(0),
                root: RefCell::new(None),
                input_table: RefCell::new(None),
            }),
        }
    }

    /// `build(Group parent)`: `scene.add(this)`
    pub fn build(&self, _parent: &dyn Element) {
        let s = self.s.clone();
        let root = WidgetGroup::create(vec![]);
        root.set_fill_parent(true);
        *s.root.borrow_mut() = Some(root.clone());

        let input_table = Table::create();
        input_table.set_fill_parent(true);
        *s.input_table.borrow_mut() = Some(input_table.clone());
        Self::setup(&s, &input_table);

        let offsetx = Scl::scl(4.0);
        let offsety = Scl::scl(4.0);
        let fontoffsetx = Scl::scl(2.0);
        let chatspace = if Vars::mobile() { Scl::scl(60.0) } else { Scl::scl(50.0) };
        let textspacing = Scl::scl(10.0);
        let shadow_color = Color::rgbaf(0.0, 0.0, 0.0, 0.7);

        // the shadow behind the field
        {
            let s2 = s.clone();
            let shadow = FnElement::new(move |_this| {
                let Some(field) = s2.chatfield.borrow().clone() else { return };
                Draw::color_c(&shadow_color);
                if s2.open.get() {
                    Self::rect(offsetx, field.base().y.get() + Core::scene().margin_bottom.get(), field.get_width() + 15.0, field.get_height() - 1.0);
                }
            });
            root.add_child(shadow);
        }

        root.add_child(input_table.clone());

        // the messages
        {
            let (s2, it) = (s.clone(), input_table.clone());
            let messages = FnElement::new(move |_this| {
                let opacity = 1.0f32;
                let text_width = Core::graphics().get_width() as f32 - offsetx * 2.0;
                let font = Fonts::def();

                if let Some(f) = s2.chatfield.borrow().as_ref() {
                    f.base().visible.set(s2.open.get());
                }
                if let Some(l) = s2.fieldlabel.borrow().as_ref() {
                    l.base().visible.set(s2.open.get());
                }

                Draw::color_c(&shadow_color);
                Draw::alpha(shadow_color.a * opacity);

                let mut theight = offsety + chatspace + it.get_margin_bottom() + Core::scene().margin_bottom.get();
                let msgs = s2.messages.borrow().clone();
                let scroll_pos = s2.scroll_pos.get();
                let mut i = scroll_pos;
                while (i as usize) < msgs.len() && i < MESSAGES_SHOWN + scroll_pos {
                    let message = &msgs[i as usize];

                    let mut layout = GlyphLayout::new();
                    layout.set_text_wrap(&font, message, &Color::white, text_width, Align::bottomLeft, true);
                    theight += layout.height + textspacing;
                    if i - scroll_pos == 0 {
                        theight -= textspacing + 1.0;
                    }

                    {
                        let mut cache = font.get_cache();
                        cache.clear();
                        cache.set_color(&Color::white);
                        cache.add_text_wrap(message, fontoffsetx + offsetx, offsety + theight, text_width, Align::bottomLeft, true);

                        if !s2.open.get() {
                            cache.set_alphas(opacity);
                            Draw::color_rgba(0.0, 0.0, 0.0, shadow_color.a * opacity);
                        } else {
                            cache.set_alphas(opacity);
                        }
                    }

                    Self::rect(offsetx, theight - layout.height - 2.0, text_width + Scl::scl(4.0), layout.height + textspacing);
                    Draw::color_c(&shadow_color);
                    Draw::alpha(opacity * shadow_color.a);

                    font.get_cache().draw();
                    i += 1;
                }

                Draw::color();
            });
            messages.set_touchable(arc_core::scene::event::touchable::Touchable::disabled);
            root.add_child(messages);
        }

        {
            let s2 = s.clone();
            root.visible_by(Rc::new(move || {
                let scene = Core::scene();
                let input = Core::input();
                let focus_ok = s2.chatfield.borrow().as_ref().is_some_and(|c| c.has_keyboard()) || !scene.has_field();
                let chat_shown = Vars::ui().chatfrag.borrow().as_ref().is_some_and(|c| c.shown());
                if input.key_tap_bind(&Binding::console()) && (Core::settings().get_bool("console") || s2.shown.get()) && focus_ok && !chat_shown {
                    s2.shown.set(!s2.shown.get());
                    if s2.shown.get() && !s2.open.get() && Core::settings().get_bool("console") {
                        Self::toggle_of(&s2);
                    }
                    if s2.shown.get() {
                        if let Some(r) = s2.root.borrow().as_ref() {
                            r.to_front();
                        }
                        if let Some(f) = s2.chatfield.borrow().as_ref() {
                            f.request_keyboard();
                        }
                    } else if s2.chatfield.borrow().as_ref().is_some_and(|c| c.has_keyboard()) {
                        scene.set_keyboard_focus(None);
                        scene.set_scroll_focus(None);
                    }
                    Self::clear_chat_input(&s2);
                }

                if Vars::mobile() {
                    s2.open.set(false);
                }

                s2.shown.get()
            }));
        }

        {
            let s2 = s.clone();
            root.update(Rc::new(move || {
                let scene = Core::scene();
                let input = Core::input();
                let focus_ok = s2.chatfield.borrow().as_ref().is_some_and(|c| c.has_keyboard()) || !scene.has_field();
                if input.key_tap_bind(&Binding::chat()) && Core::settings().get_bool("console") && focus_ok {
                    Self::toggle_of(&s2);
                }

                if s2.open.get() {
                    if input.key_tap_bind(&Binding::chat_history_prev()) && s2.history_pos.get() < s2.history.borrow().len() as i32 - 1 {
                        if s2.history_pos.get() == 0 {
                            let t = s2.chatfield.borrow().as_ref().map(|c| c.get_text()).unwrap_or_default();
                            s2.history.borrow_mut()[0] = t;
                        }
                        s2.history_pos.set(s2.history_pos.get() + 1);
                        Self::update_chat(&s2);
                    }
                    if input.key_tap_bind(&Binding::chat_history_next()) && s2.history_pos.get() > 0 {
                        s2.history_pos.set(s2.history_pos.get() - 1);
                        Self::update_chat(&s2);
                    }
                }

                s2.scroll_pos.set(Mathf::clamp(s2.scroll_pos.get() as f32 + input.axis_bind(&Binding::chat_scroll()), 0.0, s2.messages.borrow().len() as f32) as i32);
            }));
        }

        Core::scene().add(root);
    }

    fn rect(x: f32, y: f32, w: f32, h: f32) {
        Draw::rect_name_wh("whiteui", x + w / 2.0, y + h / 2.0, w, h);
    }

    /// `clearMessages()`
    pub fn clear_messages(&self) {
        self.s.messages.borrow_mut().clear();
        *self.s.history.borrow_mut() = vec![String::new()];
    }

    /// `setup()`
    fn setup(s: &Rc<State>, table: &Rc<Table>) {
        let font = Fonts::def();
        let fieldlabel = Label::new(">");
        let mut style = LabelStyle::copy(&fieldlabel.get_style().expect("label style"));
        style.font = Some(font);
        fieldlabel.set_style(Rc::new(style));
        *s.fieldlabel.borrow_mut() = Some(fieldlabel.clone());

        let mut fstyle = TextFieldStyle::copy(&Core::scene().get_style::<TextFieldStyle>());
        fstyle.background = None;
        fstyle.font_color = Some(Color::white);
        let chatfield = TextField::new_style(Some(""), Rc::new(fstyle));
        *s.chatfield.borrow_mut() = Some(chatfield.clone());

        let offsetx = Scl::scl(4.0);
        let offsety = Scl::scl(4.0);
        table.bottom().left().margin_bottom(offsety).margin_left(offsetx * 2.0).add(fieldlabel).pad_bottom(6.0);

        // PORT-INCOMPLETE: the mobile buttons (`TextInput`, `FileChooser`)
        table.add(chatfield).pad_bottom(offsety).pad_left(offsetx).grow_x().pad_right(offsetx).height(28.0);
    }

    /// `sendMessage()`
    fn send_message(s: &Rc<State>) {
        let message = s.chatfield.borrow().as_ref().map(|c| c.get_text()).unwrap_or_default();
        Self::clear_chat_input(s);

        if message.replace(' ', "").is_empty() {
            return;
        }

        //special case for 'clear' command
        if message == "clear" {
            s.messages.borrow_mut().clear();
            *s.history.borrow_mut() = vec![String::new()];
            return;
        }

        {
            let mut h = s.history.borrow_mut();
            if h.len() < 2 || h[1] != message {
                h.insert(1, message.clone());
            }
        }

        Self::add_message_of(s, format!("[lightgray]> {}", message.replace('[', "[[")));
        let out = Vars::mods().get_scripts().run_console(&format!("{}{}", Self::inject_console_variables(), message));
        Self::add_message_of(s, out.replace('[', "[["));
    }

    /// `injectConsoleVariables()`
    pub fn inject_console_variables() -> String {
        String::new()
    }

    /// `toggleMobile()`
    pub fn toggle_mobile(&self) {
        self.s.shown.set(!self.s.shown.get());
        self.s.open.set(false); //never true on mobile
    }

    /// `close()`
    pub fn close(&self) {
        self.s.shown.set(false);
        self.s.open.set(false);
    }

    fn toggle_of(s: &Rc<State>) {
        let scene = Core::scene();
        if !s.open.get() {
            Events::fire_enum(Trigger::openConsole);
            if let Some(f) = s.chatfield.borrow().clone() {
                scene.set_keyboard_focus(Some(f.clone()));
                s.open.set(true);
                f.fire_click();
            }
        } else {
            scene.set_keyboard_focus(None);
            s.open.set(false);
            s.scroll_pos.set(0);
            Self::send_message(s);
        }
    }

    /// `toggle()`
    pub fn toggle(&self) {
        Self::toggle_of(&self.s);
    }

    /// `hide()`
    pub fn hide(&self) {
        Core::scene().set_keyboard_focus(None);
        self.s.open.set(false);
        Self::clear_chat_input(&self.s);
    }

    fn update_chat(s: &Rc<State>) {
        if let Some(f) = s.chatfield.borrow().as_ref() {
            f.set_text(Some(&s.history.borrow()[s.history_pos.get() as usize]));
            f.set_cursor_position(f.get_text().encode_utf16().count() as i32);
        }
    }

    fn clear_chat_input(s: &Rc<State>) {
        s.history_pos.set(0);
        s.history.borrow_mut()[0] = String::new();
        if let Some(f) = s.chatfield.borrow().as_ref() {
            f.set_text(Some(""));
        }
    }

    /// `open()`
    pub fn open(&self) -> bool {
        self.s.open.get()
    }

    /// `shown()`
    pub fn shown(&self) -> bool {
        self.s.shown.get()
    }

    fn add_message_of(s: &Rc<State>, message: String) {
        s.messages.borrow_mut().insert(0, message);
    }

    /// `addMessage(String message)`
    pub fn add_message(&self, message: &str) {
        Self::add_message_of(&self.s, message.to_string());
    }
}
