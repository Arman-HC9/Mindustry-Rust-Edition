// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/ChatFragment.java

// PORT-INCOMPLETE: `ui.minimapfrag.shown()` / `ui.consolefrag.shown()` checks, the mobile `TextInput` (Android/iOS text dialog).

//! Port notes: `ChatFragment extends Table` and overrides `draw()`; here the fragment is a fill-parent group made of three parts in draw order:
//! the shadow behind the field, the input row (`Table`), then the messages — each a child of one group that carries the visibility and the update.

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
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;

use crate::core::ui::UI;
use crate::game::event_type::ClientChatEvent;
use crate::gen_::{Call, Iconc};
use crate::input::binding::Binding;
use crate::ui::fonts::Fonts;
use crate::vars::Vars;

const MESSAGES_SHOWN: i32 = 10;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChatMode {
    Normal,
    Team,
    Admin,
}

impl ChatMode {
    const ALL: [ChatMode; 3] = [ChatMode::Normal, ChatMode::Team, ChatMode::Admin];

    fn prefix(self) -> &'static str {
        match self {
            ChatMode::Normal => "",
            ChatMode::Team => "/t",
            ChatMode::Admin => "/a",
        }
    }

    fn next(self) -> ChatMode {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    fn normalized_prefix(self) -> String {
        if self.prefix().is_empty() { String::new() } else { format!("{} ", self.prefix()) }
    }

    fn is_valid(self) -> bool {
        match self {
            ChatMode::Admin => Vars::player().admin(),
            _ => true,
        }
    }
}

struct State {
    messages: RefCell<Vec<String>>,
    fadetime: Cell<f32>,
    shown: Cell<bool>,
    chatfield: RefCell<Option<Rc<TextField>>>,
    fieldlabel: RefCell<Option<Rc<Label>>>,
    mode: Cell<ChatMode>,
    history: RefCell<Vec<String>>,
    history_pos: Cell<i32>,
    scroll_pos: Cell<i32>,
    last_frame_had_focus: Cell<bool>,
    root: RefCell<Option<Rc<WidgetGroup>>>,
    input_table: RefCell<Option<Rc<Table>>>,
}

/// `ChatFragment`
pub struct ChatFragment {
    s: Rc<State>,
}

impl Default for ChatFragment {
    fn default() -> Self {
        Self::new()
    }
}

impl ChatFragment {
    /// `new ChatFragment()`
    pub fn new() -> ChatFragment {
        let s = Rc::new(State {
            messages: RefCell::new(Vec::new()),
            fadetime: Cell::new(0.0),
            shown: Cell::new(false),
            chatfield: RefCell::new(None),
            fieldlabel: RefCell::new(None),
            mode: Cell::new(ChatMode::Normal),
            history: RefCell::new(vec![String::new()]),
            history_pos: Cell::new(0),
            scroll_pos: Cell::new(0),
            last_frame_had_focus: Cell::new(false),
            root: RefCell::new(None),
            input_table: RefCell::new(None),
        });
        ChatFragment { s }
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
        let chatspace = Scl::scl(50.0);
        let text_spacing = Scl::scl(10.0);
        let shadow_color = Color::rgbaf(0.0, 0.0, 0.0, 0.5);

        // the shadow behind the field
        {
            let s2 = s.clone();
            let shadow = FnElement::new(move |_this| {
                let Some(field) = s2.chatfield.borrow().clone() else { return };
                Draw::color_c(&shadow_color);
                if s2.shown.get() {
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
                let opacity = Core::settings().get_int("chatopacity") as f32 / 100.0;
                let text_width = (Core::graphics().get_width() as f32 / 1.5).min(Scl::scl(700.0));
                let font = Fonts::def();

                if let Some(f) = s2.chatfield.borrow().as_ref() {
                    f.base().visible.set(s2.shown.get());
                }
                if let Some(l) = s2.fieldlabel.borrow().as_ref() {
                    l.base().visible.set(s2.shown.get());
                }

                Draw::color_c(&shadow_color);
                Draw::alpha(shadow_color.a * opacity);

                let mut theight = offsety + chatspace + it.get_margin_bottom() + Core::scene().margin_bottom.get();
                let msgs = s2.messages.borrow().clone();
                let (mut i, scroll_pos) = (s2.scroll_pos.get(), s2.scroll_pos.get());
                while (i as usize) < msgs.len() && i < MESSAGES_SHOWN + scroll_pos && ((i as f32) < s2.fadetime.get() || s2.shown.get()) {
                    let message = &msgs[i as usize];

                    let mut layout = GlyphLayout::new();
                    layout.set_text_wrap(&font, message, &Color::white, text_width, Align::bottomLeft, true);
                    theight += layout.height + text_spacing;
                    if i - scroll_pos == 0 {
                        theight -= text_spacing + 1.0;
                    }

                    {
                        let mut cache = font.get_cache();
                        cache.clear();
                        cache.set_color(&Color::white);
                        cache.add_text_wrap(message, fontoffsetx + offsetx, offsety + theight, text_width, Align::bottomLeft, true);

                        if !s2.shown.get() && s2.fadetime.get() - (i as f32) < 1.0 && s2.fadetime.get() - (i as f32) >= 0.0 {
                            cache.set_alphas((s2.fadetime.get() - i as f32) * opacity);
                            Draw::color_rgba(0.0, 0.0, 0.0, shadow_color.a * (s2.fadetime.get() - i as f32) * opacity);
                        } else {
                            cache.set_alphas(opacity);
                        }
                    }

                    Self::rect(offsetx, theight - layout.height - 2.0, text_width + Scl::scl(4.0), layout.height + text_spacing);
                    Draw::color_c(&shadow_color);
                    Draw::alpha(opacity * shadow_color.a);

                    font.get_cache().draw();
                    i += 1;
                }

                Draw::color();

                if s2.fadetime.get() > 0.0 && !s2.shown.get() {
                    s2.fadetime.set(s2.fadetime.get() - Time::get().delta / 180.0);
                }
            });
            messages.set_touchable(arc_core::scene::event::touchable::Touchable::disabled);
            root.add_child(messages);
        }

        {
            let s2 = s.clone();
            root.visible_by(Rc::new(move || {
                if !Vars::net().active() && !s2.messages.borrow().is_empty() {
                    Self::clear_messages(&s2);

                    if s2.shown.get() {
                        Self::hide_of(&s2);
                    }
                }

                Vars::net().active() && Vars::ui().hudfrag.borrow().as_ref().is_some_and(|h| h.shown())
            }));
        }

        {
            let s2 = s.clone();
            root.update(Rc::new(move || {
                let scene = Core::scene();
                let input = Core::input();
                let has_other_focus = scene.get_keyboard_focus().is_some_and(|_| !s2.chatfield.borrow().as_ref().is_some_and(|c| c.has_keyboard()));
                // PORT-INCOMPLETE: `&& !(ui.minimapfrag.shown() && !(focus instanceof TextField))`

                // PORT-INCOMPLETE: `!ui.consolefrag.shown()`
                if Vars::net().active() && input.key_tap_bind(&Binding::chat()) && !has_other_focus && !s2.last_frame_had_focus.get() {
                    Self::toggle_of(&s2);
                }

                if s2.shown.get() {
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
                    if input.key_tap_bind(&Binding::chat_mode()) {
                        Self::next_mode(&s2);
                    }
                    s2.scroll_pos.set(Mathf::clamp(s2.scroll_pos.get() as f32 + input.axis_bind(&Binding::chat_scroll()), 0.0, 0.0_f32.max(s2.messages.borrow().len() as f32 - MESSAGES_SHOWN as f32)) as i32);
                }

                s2.last_frame_had_focus.set(has_other_focus);
            }));
        }

        Core::scene().add(root);
    }

    fn rect(x: f32, y: f32, w: f32, h: f32) {
        // prevents texture bindings; the string lookup is irrelevant as it is only called <10 times per frame, and maps are very fast anyway
        Draw::rect_name_wh("whiteui", x + w / 2.0, y + h / 2.0, w, h);
    }

    /// `clearMessages()`
    fn clear_messages(s: &Rc<State>) {
        s.messages.borrow_mut().clear();
        *s.history.borrow_mut() = vec![String::new()];
    }

    /// `clearMessages()`
    pub fn clear_messages_pub(&self) {
        Self::clear_messages(&self.s);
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
        chatfield.set_max_length(Vars::maxTextLength);
        *s.chatfield.borrow_mut() = Some(chatfield.clone());

        chatfield.typed(Rc::new(Self::handle_type_fn(Rc::downgrade(&chatfield))));

        let offsetx = Scl::scl(4.0);
        let offsety = Scl::scl(4.0);
        table.bottom().left().margin_bottom(offsety).margin_left(offsetx * 2.0).add(fieldlabel).pad_bottom(6.0);

        table.add(chatfield).pad_bottom(offsety).pad_left(offsetx).grow_x().pad_right(offsetx).height(28.0);

        if Vars::mobile() {
            table.margin_bottom(105.0);
            table.margin_right(240.0);
        }
    }

    /// `handleType(char c)` (no mobile support)
    fn handle_type_fn(field: std::rc::Weak<TextField>) -> impl Fn(u16) {
        move |c: u16| {
            let Some(chatfield) = field.upgrade() else { return };
            let cursor = chatfield.get_cursor_position();
            if c == ':' as u16 {
                let text16: Vec<u16> = chatfield.get_text().encode_utf16().collect();
                let from = (cursor - 2).max(-1);
                let index = if from >= 0 { text16[..=(from as usize).min(text16.len().saturating_sub(1))].iter().rposition(|u| *u == ':' as u16).map(|i| i as i32).unwrap_or(-1) } else { -1 };
                if index >= 0 && index < cursor {
                    let text = String::from_utf16_lossy(&text16[(index + 1) as usize..(cursor - 1) as usize]);
                    let mut uni = Fonts::get_unicode_str(&text);
                    if uni.is_empty() && Iconc::codes().contains_key(&text) {
                        uni = char::from_u32(Iconc::codes().get(&text) as u32).map(|c| c.to_string()).unwrap_or_default();
                    }
                    if !uni.is_empty() {
                        let new_text = format!("{}{}{}", String::from_utf16_lossy(&text16[..index as usize]), uni, String::from_utf16_lossy(&text16[cursor as usize..]));
                        chatfield.set_text(Some(&new_text));
                        chatfield.set_cursor_position(index + uni.encode_utf16().count() as i32);
                    }
                }
            }
        }
    }

    /// ping format: "x,y [text]"
    fn check_ping(message: &str) {
        if let Some(comma) = message.find(',') {
            let mut space = message[comma + 1..].find(' ').map(|i| i + comma + 1);
            // handle a space after the comma
            let mut extra = false;
            if space == Some(comma + 1) {
                extra = true;
                space = message[comma + 2..].find(' ').map(|i| i + comma + 2);
            }
            if let Some(space) = space {
                let x = Strings::parse_int_radix(&message[..comma], 10, -1);
                let y = Strings::parse_int_radix(&message[comma + 1 + usize::from(extra)..space], 10, -1);
                if Vars::world().tiles().in_(x, y) {
                    Call::ping_location(Some(Vars::player()), x as f32 * Vars::tilesize as f32, y as f32 * Vars::tilesize as f32, Some(message[space..].trim().to_string()));
                }
            }
        }
    }

    /// `sendMessage()`
    fn send_message(s: &Rc<State>) {
        let message = s.chatfield.borrow().as_ref().map(|c| c.get_text()).unwrap_or_default().trim().to_string();
        Self::clear_chat_input(s);

        // avoid sending prefix-empty messages
        let prefix = s.mode.get().prefix();
        if message.is_empty() || (message.starts_with(prefix) && message[prefix.len()..].is_empty()) {
            return;
        }

        {
            let mut h = s.history.borrow_mut();
            if h.len() < 2 || h[1] != message {
                h.insert(1, message.clone());
            }
        }

        let message = UI::format_icons(&message);

        Self::check_ping(&message);

        Events::fire(&ClientChatEvent { message: message.clone() });

        Call::send_chat_message(Some(message));
    }

    fn toggle_of(s: &Rc<State>) {
        let scene = Core::scene();
        if !s.shown.get() {
            if let Some(f) = s.chatfield.borrow().clone() {
                scene.set_keyboard_focus(Some(f.clone()));
                s.shown.set(true);
                // PORT-INCOMPLETE: the mobile `TextInput`
                f.fire_click();
            }
        } else {
            // sending chat has a delay; workaround for issue #1943
            let s2 = s.clone();
            Time::run_task(2.0, move || {
                Core::scene().set_keyboard_focus(None);
                s2.shown.set(false);
                s2.scroll_pos.set(0);
                Self::send_message(&s2);
            });
        }
    }

    /// `toggle()`
    pub fn toggle(&self) {
        Self::toggle_of(&self.s);
    }

    fn hide_of(s: &Rc<State>) {
        Core::scene().set_keyboard_focus(None);
        s.shown.set(false);
        Self::clear_chat_input(s);
    }

    /// `hide()`
    pub fn hide(&self) {
        Self::hide_of(&self.s);
    }

    fn update_chat(s: &Rc<State>) {
        let text = format!("{}{}", s.mode.get().normalized_prefix(), s.history.borrow()[s.history_pos.get() as usize]);
        if let Some(f) = s.chatfield.borrow().as_ref() {
            f.set_text(Some(&text));
        }
        Self::update_cursor(s);
    }

    fn next_mode(s: &Rc<State>) {
        let prev = s.mode.get();

        let mut mode = prev;
        loop {
            mode = mode.next();
            if mode.is_valid() {
                break;
            }
        }
        s.mode.set(mode);

        if let Some(f) = s.chatfield.borrow().clone() {
            let text = f.get_text();
            if text.starts_with(&prev.normalized_prefix()) {
                f.set_text(Some(&format!("{}{}", mode.normalized_prefix(), &text[prev.normalized_prefix().len()..])));
            } else {
                f.set_text(Some(&mode.normalized_prefix()));
            }
        }

        Self::update_cursor(s);
    }

    fn clear_chat_input(s: &Rc<State>) {
        s.history_pos.set(0);
        s.history.borrow_mut()[0] = String::new();
        if let Some(f) = s.chatfield.borrow().as_ref() {
            f.set_text(Some(&s.mode.get().normalized_prefix()));
        }
        Self::update_cursor(s);
    }

    fn update_cursor(s: &Rc<State>) {
        if let Some(f) = s.chatfield.borrow().as_ref() {
            f.set_cursor_position(f.get_text().encode_utf16().count() as i32);
        }
    }

    /// `shown()`
    pub fn shown(&self) -> bool {
        self.s.shown.get()
    }

    /// `addMessage(String message)`
    pub fn add_message(&self, message: Option<&str>) {
        let Some(message) = message else { return };
        let s = &self.s;
        s.messages.borrow_mut().insert(0, message.to_string());

        s.fadetime.set(s.fadetime.get() + 1.0);
        s.fadetime.set(s.fadetime.get().min(MESSAGES_SHOWN as f32) + 1.0);

        if s.scroll_pos.get() > 0 {
            s.scroll_pos.set(s.scroll_pos.get() + 1);
        }
    }
}
