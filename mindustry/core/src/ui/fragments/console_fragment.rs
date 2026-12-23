// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/ConsoleFragment.java

// PORT-INCOMPLETE: `injectConsoleVariables` (the script API has no `Vars.player`/`Vars.world` yet, so no variables are injected).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::font::Font;
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::input_class::TextInput;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{Element, ElementExt, ElementVt, new_element};
use arc_core::scene::ui::label::{Label, LabelStyle};
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::{TextField, TextFieldStyle};
use arc_core::util::align::Align;
use arc_core::util::log::Log;

use crate::game::event_type::Trigger;
use crate::gen_::Icon;
use crate::input::binding::Binding;
use crate::ui::file_chooser::FileChooser;
use crate::ui::fonts::Fonts;
use crate::ui::styles::Styles;
use crate::vars::Vars;

const MESSAGES_SHOWN: i32 = 30;

/// `ConsoleFragment`
pub struct ConsoleFragment {
    table: Table,
    messages: RefCell<Vec<String>>,
    open: Cell<bool>,
    shown: Cell<bool>,
    chatfield: Rc<TextField>,
    fieldlabel: Rc<Label>,
    font: Rc<Font>,
    layout: RefCell<GlyphLayout>,
    offsetx: f32,
    offsety: f32,
    fontoffsetx: f32,
    chatspace: f32,
    shadow_color: Color,
    textspacing: f32,
    history: RefCell<Vec<String>>,
    history_pos: Cell<i32>,
    scroll_pos: Cell<i32>,
}

impl std::ops::Deref for ConsoleFragment {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}

arc_core::impl_element!(ConsoleFragment, table, ConsoleFragment::VT);

impl ConsoleFragment {
    const VT: ElementVt = ElementVt { class_name: "mindustry.ui.fragments.ConsoleFragment", draw: Self::draw, ..Table::VT };

    /// `new ConsoleFragment()`
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Rc<ConsoleFragment> {
        let font = Fonts::def();

        let fieldlabel = Label::new(">");
        let mut style = LabelStyle::copy(&fieldlabel.get_style().expect("label style"));
        style.font = Some(font.clone());
        fieldlabel.set_style(Rc::new(style));

        let mut style = TextFieldStyle::copy(&Core::scene().get_style::<TextFieldStyle>());
        style.background = None;
        style.font_color = Some(Color::white);
        let chatfield = TextField::new_style(Some(""), Rc::new(style));

        let this = new_element(ConsoleFragment {
            table: Table::new(),
            messages: RefCell::new(Vec::new()),
            open: Cell::new(false),
            shown: Cell::new(false),
            chatfield,
            fieldlabel,
            font,
            layout: RefCell::new(GlyphLayout::new()),
            offsetx: Scl::scl(4.0),
            offsety: Scl::scl(4.0),
            fontoffsetx: Scl::scl(2.0),
            chatspace: if Vars::mobile() { Scl::scl(60.0) } else { Scl::scl(50.0) },
            shadow_color: Color::rgbaf(0.0, 0.0, 0.0, 0.7),
            textspacing: Scl::scl(10.0),
            history: RefCell::new(Vec::new()),
            history_pos: Cell::new(0),
            scroll_pos: Cell::new(0),
        });
        Table::init(&*this);

        this.set_fill_parent(true);

        let t = Rc::downgrade(&this);
        this.visible_by(Rc::new(move || {
            let Some(this) = t.upgrade() else { return false };
            let (scene, input) = (Core::scene(), Core::input());
            if input.key_tap_bind(&Binding::console())
                && (Core::settings().get_bool("console") || this.shown.get())
                && (this.chatfield.has_keyboard() || !scene.has_field())
                && !Vars::ui().chatfrag.borrow().as_ref().is_some_and(|c| c.shown())
            {
                this.shown.set(!this.shown.get());
                if this.shown.get() && !this.open.get() && Core::settings().get_bool("console") {
                    this.toggle();
                }
                if this.shown.get() {
                    this.to_front();
                    this.chatfield.request_keyboard();
                } else if this.chatfield.has_keyboard() {
                    scene.set_keyboard_focus(None);
                    scene.set_scroll_focus(None);
                }
                this.clear_chat_input();
            }

            if Vars::mobile() {
                this.open.set(false);
            }

            this.shown.get()
        }));

        let t = Rc::downgrade(&this);
        this.update(Rc::new(move || {
            let Some(this) = t.upgrade() else { return };
            let input = Core::input();
            if input.key_tap_bind(&Binding::chat()) && Core::settings().get_bool("console") && (this.chatfield.has_keyboard() || !Core::scene().has_field()) {
                this.toggle();
            }

            if this.open.get() {
                if input.key_tap_bind(&Binding::chat_history_prev()) && this.history_pos.get() < this.history.borrow().len() as i32 - 1 {
                    if this.history_pos.get() == 0 {
                        this.history.borrow_mut()[0] = this.chatfield.get_text();
                    }
                    this.history_pos.set(this.history_pos.get() + 1);
                    this.update_chat();
                }
                if input.key_tap_bind(&Binding::chat_history_next()) && this.history_pos.get() > 0 {
                    this.history_pos.set(this.history_pos.get() - 1);
                    this.update_chat();
                }
            }

            let max = this.messages.borrow().len() as f32;
            this.scroll_pos.set(Mathf::clamp(this.scroll_pos.get() as f32 + input.axis_bind(&Binding::chat_scroll()), 0.0, max) as i32);
        }));

        this.history.borrow_mut().insert(0, String::new());
        this.setup();
        this
    }

    /// `build(Group parent)`
    pub fn build(&self, _parent: &dyn Element) {
        Core::scene().add((self as &dyn Element).self_ref());
    }

    /// `clearMessages()`
    pub fn clear_messages(&self) {
        self.messages.borrow_mut().clear();
        *self.history.borrow_mut() = vec![String::new()];
    }

    fn weak(&self) -> std::rc::Weak<ConsoleFragment> {
        let this: Rc<dyn std::any::Any> = (self as &dyn Element).self_ref();
        Rc::downgrade(&this.downcast::<ConsoleFragment>().unwrap_or_else(|_| panic!("ClassCastException: ConsoleFragment")))
    }

    /// `setup()`
    fn setup(&self) {
        let (table, offsetx, offsety) = (&self.table, self.offsetx, self.offsety);
        table.bottom().left().margin_bottom(offsety).margin_left(offsetx * 2.0).add(self.fieldlabel.clone()).pad_bottom(6.0);

        if Vars::mobile() {
            let s = 58.0;
            let weak = self.weak();
            // a listener that works on the fragment
            let on = |f: fn(&ConsoleFragment)| -> Rc<dyn Fn()> {
                let this = weak.clone();
                Rc::new(move || {
                    if let Some(this) = this.upgrade() {
                        f(&this);
                    }
                })
            };
            let max = |c: &ConsoleFragment| c.messages.borrow().len() as i32;

            table
                .button_icon_style(
                    Icon::chat(),
                    Styles::cleari(),
                    on(|c| {
                        let this = c.weak();
                        Core::input().get_text_input(TextInput {
                            accepted: Rc::new(move |text: String| {
                                let Some(this) = this.upgrade() else { return };
                                this.chatfield.set_text(Some(&text));
                                this.send_message();
                                this.clear_chat_input();
                                Core::input().set_onscreen_keyboard_visible(false);
                            }),
                            ..TextInput::default()
                        });
                    }),
                )
                .left()
                .pad_left(-offsetx * 2.0 - 5.0)
                .size(s);

            let this = weak.clone();
            table
                .button_icon_style(Icon::upOpen(), Styles::cleari(), on(|c| c.scroll_pos.set((c.scroll_pos.get() + 1).clamp(0, c.messages.borrow().len() as i32))))
                .disabled_by(move |_| this.upgrade().is_some_and(|c| c.scroll_pos.get() >= max(&c)))
                .size(s)
                .pad_left(4.0);

            let this = weak.clone();
            table
                .button_icon_style(Icon::downOpen(), Styles::cleari(), on(|c| c.scroll_pos.set((c.scroll_pos.get() - 1).clamp(0, c.messages.borrow().len() as i32))))
                .disabled_by(move |_| this.upgrade().is_some_and(|c| c.scroll_pos.get() <= 0))
                .size(s)
                .pad_left(4.0);

            table
                .button_icon_style(
                    Icon::fileText(),
                    Styles::cleari(),
                    on(|_| {
                        FileChooser::open(&["js"]).submit(Rc::new(|file| {
                            let r = arc_core::rt::throwable::try_catch(|| Vars::mods().get_scripts().run_console(&file.read_string()));
                            if let Err(e) = r {
                                Log::err_throwable(&e);
                            }
                        }));
                    }),
                )
                .size(s)
                .pad_left(4.0);

            table.button_icon_style(Icon::cancel(), Styles::cleari(), on(|c| c.shown.set(false))).size(s).pad_left(4.0);
        } else {
            table.add(self.chatfield.clone()).pad_bottom(offsety).pad_left(offsetx).grow_x().pad_right(offsetx).height(28.0);
        }
    }

    /// `rect(float x, float y, float w, float h)`
    fn rect(x: f32, y: f32, w: f32, h: f32) {
        Draw::rect_name_wh("whiteui", x + w / 2.0, y + h / 2.0, w, h);
    }

    /// `draw()`
    fn draw(this: &dyn Element) {
        let c = this.find_class::<ConsoleFragment>().unwrap();
        let scene = Core::scene();
        let opacity = 1.0f32;
        let (offsetx, offsety, shadow_color) = (c.offsetx, c.offsety, c.shadow_color);
        let text_width = Core::graphics().get_width() as f32 - offsetx * 2.0;

        Draw::color_c(&shadow_color);

        if c.open.get() {
            Self::rect(offsetx, c.chatfield.base().y.get() + scene.margin_bottom.get(), c.chatfield.get_width() + 15.0, c.chatfield.get_height() - 1.0);
        }

        (Table::VT.draw)(this);

        let spacing = c.chatspace;

        c.chatfield.base().visible.set(c.open.get());
        c.fieldlabel.base().visible.set(c.open.get());

        Draw::color_c(&shadow_color);
        Draw::alpha(shadow_color.a * opacity);

        let mut theight = offsety + spacing + c.table.get_margin_bottom() + scene.margin_bottom.get();
        let messages = c.messages.borrow();
        let mut layout = c.layout.borrow_mut();
        let scroll_pos = c.scroll_pos.get();
        let mut i = scroll_pos;
        while i < messages.len() as i32 && i < MESSAGES_SHOWN + scroll_pos {
            let message = &messages[i as usize];

            layout.set_text_wrap(&c.font, message, &Color::white, text_width, Align::bottomLeft, true);
            theight += layout.height + c.textspacing;
            if i - scroll_pos == 0 {
                theight -= c.textspacing + 1.0;
            }

            {
                let mut cache = c.font.get_cache();
                cache.clear();
                cache.set_color(&Color::white);
                cache.add_text_wrap(message, c.fontoffsetx + offsetx, offsety + theight, text_width, Align::bottomLeft, true);

                cache.set_alphas(opacity);
                if !c.open.get() {
                    Draw::color_rgba(0.0, 0.0, 0.0, shadow_color.a * opacity);
                }
            }

            Self::rect(offsetx, theight - layout.height - 2.0, text_width + Scl::scl(4.0), layout.height + c.textspacing);
            Draw::color_c(&shadow_color);
            Draw::alpha(opacity * shadow_color.a);

            c.font.get_cache().draw();
            i += 1;
        }

        Draw::color();
    }

    /// `sendMessage()`
    fn send_message(&self) {
        let message = self.chatfield.get_text();
        self.clear_chat_input();

        if message.replace(' ', "").is_empty() {
            return;
        }

        // special case for 'clear' command
        if message == "clear" {
            self.clear_messages();
            return;
        }

        {
            let mut history = self.history.borrow_mut();
            if history.len() < 2 || history[1] != message {
                history.insert(1, message.clone());
            }
        }

        self.add_message(&format!("[lightgray]> {}", message.replace('[', "[[")));
        let out = Vars::mods().get_scripts().run_console(&format!("{}{}", self.inject_console_variables(), message));
        self.add_message(&out.replace('[', "[["));
    }

    /// `injectConsoleVariables()`
    pub fn inject_console_variables(&self) -> String {
        String::new()
    }

    /// `toggleMobile()`
    pub fn toggle_mobile(&self) {
        self.shown.set(!self.shown.get());
        self.open.set(false); // never true on mobile
    }

    /// `close()`
    pub fn close(&self) {
        self.shown.set(false);
        self.open.set(false);
    }

    /// `toggle()`
    pub fn toggle(&self) {
        if !self.open.get() {
            Events::fire_enum(Trigger::openConsole);
            Core::scene().set_keyboard_focus(Some(self.chatfield.clone()));
            self.open.set(true);
            self.chatfield.fire_click();
        } else {
            Core::scene().set_keyboard_focus(None);
            self.open.set(false);
            self.scroll_pos.set(0);
            self.send_message();
        }
    }

    /// `hide()`
    pub fn hide(&self) {
        Core::scene().set_keyboard_focus(None);
        self.open.set(false);
        self.clear_chat_input();
    }

    /// `updateChat()`
    pub fn update_chat(&self) {
        let text = self.history.borrow()[self.history_pos.get() as usize].clone();
        self.chatfield.set_text(Some(&text));
        self.chatfield.set_cursor_position(self.chatfield.get_text().encode_utf16().count() as i32);
    }

    /// `clearChatInput()`
    pub fn clear_chat_input(&self) {
        self.history_pos.set(0);
        self.history.borrow_mut()[0] = String::new();
        self.chatfield.set_text(Some(""));
    }

    /// `open()`
    pub fn open(&self) -> bool {
        self.open.get()
    }

    /// `shown()`
    pub fn shown(&self) -> bool {
        self.shown.get()
    }

    /// `addMessage(String message)`
    pub fn add_message(&self, message: &str) {
        self.messages.borrow_mut().insert(0, message.to_string());
    }
}
