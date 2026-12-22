// port of: Mindustry-160.8/core/src/mindustry/ui/Menus.java

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::dialog::Dialog;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;
use mindustry_attrs::remote;

use crate::game::event_type::{MenuBuilderOptionChooseEvent, MenuOptionChooseEvent, TextInputEvent, TextureStreamEvent};
use crate::gen_::{Call, Playerc};
use crate::graphics::pal::Pal;
use crate::ui::builder::menu_result::MenuResult;
use crate::ui::builder::ui_builder::NodeBuilder;
use crate::ui::builder::ui_tree_builder::{IdElements, ResultListener, StreamedImages, UiTreeBuilder};
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::fonts::Fonts;
use crate::vars::Vars;

type MenuListener = Rc<dyn Fn(&Rc<dyn Playerc>, i32)>;
type MenuBuilderListener = Rc<dyn Fn(&Rc<dyn Playerc>, &MenuResult)>;
type TextInputListener = Rc<dyn Fn(&Rc<dyn Playerc>, Option<String>)>;

thread_local! {
    static FOLLOW_UP_MENUS: RefCell<HashMap<i32, Rc<Dialog>>> = RefCell::new(HashMap::new());
    static MENU_DIALOGS: RefCell<HashMap<i32, Rc<MenuDialog>>> = RefCell::new(HashMap::new());
    static MENU_BUILDER_LISTENERS: RefCell<Vec<MenuBuilderListener>> = const { RefCell::new(Vec::new()) };
    static MENU_LISTENERS: RefCell<Vec<MenuListener>> = const { RefCell::new(Vec::new()) };
    static TEXT_INPUT_LISTENERS: RefCell<Vec<TextInputListener>> = const { RefCell::new(Vec::new()) };
}

/// Class for handling menus and notifications across the network.
/// `Menus`
pub struct Menus;

impl Menus {
    /// Register a global menu listener. If no option is chosen, the option is returned as -1. This API is soft-deprecated; use MenuBuilder and `registerMenuBuilder` instead.
    /// `registerMenu(MenuListener listener)`
    pub fn register_menu(listener: MenuListener) -> i32 {
        MENU_LISTENERS.with(|l| {
            let mut l = l.borrow_mut();
            l.push(listener);
            l.len() as i32 - 1
        })
    }

    /// Register a global menu builder listener. This is not the same as the 'old' MenuListener API; use it with `MenuBuilder`.
    /// `registerMenuBuilder(MenuBuilderListener listener)`
    pub fn register_menu_builder(listener: MenuBuilderListener) -> i32 {
        MENU_BUILDER_LISTENERS.with(|l| {
            let mut l = l.borrow_mut();
            l.push(listener);
            l.len() as i32 - 1
        })
    }

    /// Register a *global* text input listener. If no text is provided, the text is returned as null.
    /// `registerTextInput(TextInputListener listener)`
    pub fn register_text_input(listener: TextInputListener) -> i32 {
        TEXT_INPUT_LISTENERS.with(|l| {
            let mut l = l.borrow_mut();
            l.push(listener);
            l.len() as i32 - 1
        })
    }

    /// `menu(int menuId, String title, String message, String[][] options)`
    #[remote(variants = both, packet = "MenuCallPacket")]
    pub fn menu(menu_id: i32, title: Option<String>, message: Option<String>, options: Vec<Vec<Option<String>>>) {
        let title = title.unwrap_or_default();
        let message = message.unwrap_or_default();

        Self::show_menu(&title, &message, &options, Rc::new(move |option| Call::menu_choose(Some(Vars::player()), menu_id, option)));
    }

    /// `followUpMenu(int menuId, String title, String message, String[][] options)`
    #[remote(variants = both, packet = "FollowUpMenuCallPacket")]
    pub fn follow_up_menu(menu_id: i32, title: Option<String>, message: Option<String>, options: Vec<Vec<Option<String>>>) {
        let title = title.unwrap_or_default();
        let message = message.unwrap_or_default();

        Self::show_follow_up_menu(menu_id, &title, &message, &options, Rc::new(move |option| Call::menu_choose(Some(Vars::player()), menu_id, option)));
    }

    /// `hideFollowUpMenu(int menuId)`
    #[remote(variants = both, packet = "HideFollowUpMenuCallPacket")]
    pub fn hide_follow_up_menu(menu_id: i32) {
        let d = FOLLOW_UP_MENUS.with(|m| m.borrow_mut().remove(&menu_id));
        if let Some(d) = d {
            d.hide();
        }
    }

    /// `newMenuDialog(String title, String message, String[][] options, Cons2<Integer, Dialog> buttonListener)`
    fn new_menu_dialog(title: &str, message: &str, options: &[Vec<Option<String>>], button_listener: Rc<dyn Fn(i32, &Rc<Dialog>)>) -> Rc<Dialog> {
        let dialog = Dialog::new(title);
        dialog.set_fill_parent(true);
        dialog.remove_child(&(dialog.title_table.clone() as arc_core::scene::element::ElementRef));
        dialog.cont.add(dialog.title_table.clone()).width(400.0);

        dialog.cont.row();
        dialog.cont.image_color(Some(crate::gen_::Tex::whiteui()), Pal::accent).width(400.0).pad(2.0).colspan(2).height(4.0).bottom();
        dialog.cont.row();
        let (message, options, dw) = (message.to_string(), options.to_vec(), Rc::downgrade(&dialog));
        dialog
            .cont
            .pane_cons(move |table| {
                table.add_str(&message).width(400.0).wrap().get().set_alignment(Align::center);
                table.row();

                let mut option = 0;
                for options_row in &options {
                    if options_row.is_empty() {
                        continue;
                    }
                    table.row();
                    let button_row = table.table().get();
                    table.row();
                    let full_width = 400 - (options_row.len() as i32 - 1) * 8; // adjust to count padding as well
                    let width = full_width / options_row.len() as i32;
                    let last_width = full_width - width * (options_row.len() as i32 - 1); // take the rest of space for uneven table

                    for (i, name) in options_row.iter().enumerate() {
                        let Some(option_name) = name else { continue };

                        let (final_option, bl, dw) = (option, button_listener.clone(), dw.clone());
                        button_row
                            .button(
                                option_name,
                                Some(Rc::new(move || {
                                    if let Some(d) = dw.upgrade() {
                                        bl(final_option, &d);
                                    }
                                })),
                            )
                            .size_wh(if i == options_row.len() - 1 { last_width } else { width } as f32, 50.0)
                            .pad(4.0);
                        option += 1;
                    }
                }
            })
            .grow_x();
        let _ = Table::create;
        dialog
    }

    /// Shows a menu that fires a callback when an option is selected. If nothing is selected, -1 is returned.
    /// `showMenu(String title, String message, String[][] options, Intc callback)`
    fn show_menu(title: &str, message: &str, options: &[Vec<Option<String>>], callback: Rc<dyn Fn(i32)>) {
        let cb = callback.clone();
        let dialog = Self::new_menu_dialog(
            title,
            message,
            options,
            Rc::new(move |option, myself| {
                cb(option);
                myself.hide();
            }),
        );
        dialog.close_on_back_then(Rc::new(move || callback(-1)));
        dialog.show();
    }

    /// Shows a menu that hides when another followUp-menu is shown or when nothing is selected.
    /// `showFollowUpMenu(int menuId, String title, String message, String[][] options, Intc callback)`
    fn show_follow_up_menu(menu_id: i32, title: &str, message: &str, options: &[Vec<Option<String>>], callback: Rc<dyn Fn(i32)>) {
        let cb = callback.clone();
        let dialog = Self::new_menu_dialog(
            title,
            message,
            options,
            Rc::new(move |option, myself| {
                cb(option);
                if !Vars::state().is_game() {
                    myself.hide();
                }
            }),
        );
        dialog.close_on_back_then(Rc::new(move || {
            FOLLOW_UP_MENUS.with(|m| m.borrow_mut().remove(&menu_id));
            callback(-1);
        }));

        let old_dialog = FOLLOW_UP_MENUS.with(|m| m.borrow_mut().remove(&menu_id));
        if let Some(old) = old_dialog {
            dialog.show_action(&Core::scene(), None);
            old.hide_action(None);
        } else {
            dialog.show();
        }
        FOLLOW_UP_MENUS.with(|m| m.borrow_mut().insert(menu_id, dialog));
    }

    /// `menuChoose(Player player, int menuId, int option)`
    #[remote(targets = both, called = both, packet = "MenuChooseCallPacket")]
    pub fn menu_choose(player: Option<Rc<dyn Playerc>>, menu_id: i32, option: i32) {
        if let Some(player) = player {
            Events::fire(&MenuOptionChooseEvent { player: player.clone(), menu_id, option });
            let l = MENU_LISTENERS.with(|l| l.borrow().get(menu_id as usize).cloned().filter(|_| menu_id >= 0));
            if let Some(l) = l {
                l(&player, option);
            }
        }
    }

    //use the MenuBuilder version instead of invoking this with Call
    /// `menuBuilder(int id, long token, String title, boolean hideOnClick, boolean hidePrevious, boolean fillScreen, NodeBuilder<?> builder)`
    #[remote(variants = both, packet = "MenuBuilderCallPacket")]
    pub fn menu_builder(id: i32, token: i64, title: Option<String>, hide_on_click: bool, hide_previous: bool, fill_screen: bool, builder: NodeBuilder) {
        let dialog = MenuDialog::new();
        dialog.dialog.set_fill_parent(fill_screen);
        match &title {
            Some(title) => dialog.dialog.title.set_text(title),
            None => {
                dialog.dialog.title_table.remove();
            }
        }

        dialog.dialog.add_close_button();

        let weak = Rc::downgrade(&dialog);
        dialog.dialog.update(Rc::new({
            let weak = weak.clone();
            move || {
                if !Vars::net().active() {
                    if let Some(d) = weak.upgrade() {
                        d.dialog.hide();
                    }
                }
            }
        }));

        dialog.dialog.hidden(Rc::new({
            let weak = weak.clone();
            move || {
                MENU_DIALOGS.with(|m| m.borrow_mut().remove(&id));
                //let the server know nothing was selected
                if let Some(d) = weak.upgrade() {
                    if !d.was_hidden.get() {
                        let mut result = MenuResult::new();
                        result.token = token;
                        if Vars::net().client() {
                            Call::menu_builder_choose(Some(Vars::player()), id, result);
                        }
                    }
                }
            }
        }));

        let original_listener: ResultListener = Rc::new({
            let weak = weak.clone();
            move |mut result: MenuResult| {
                result.token = token;
                if Vars::net().client() {
                    Call::menu_builder_choose(Some(Vars::player()), id, result);
                }

                if hide_on_click {
                    if let Some(d) = weak.upgrade() {
                        d.was_hidden.set(true); //don't trigger the hidden listener
                        d.dialog.hide();
                    }
                }
            }
        });
        *dialog.original_listener.borrow_mut() = Some(original_listener.clone());

        let result = UiTreeBuilder::build_listener(&dialog.dialog.cont, &builder, Some(original_listener));
        *dialog.id_to_element.borrow_mut() = result.id_elements;
        dialog.add_images(&result.images);

        let old_dialog = MENU_DIALOGS.with(|m| m.borrow_mut().remove(&id));

        match old_dialog {
            Some(old) if hide_previous => {
                //old dialog exists, replace it (show with no action)
                dialog.dialog.show_action(&Core::scene(), None);
                old.dialog.hide_action(None);
            }
            _ => dialog.dialog.show(),
        }

        MENU_DIALOGS.with(|m| m.borrow_mut().insert(id, dialog));
    }

    /// `menuBuilderUpdate(int id, String tableId, NodeBuilder<?> builder)`
    #[remote(variants = both, packet = "MenuBuilderUpdateCallPacket")]
    pub fn menu_builder_update(id: i32, table_id: Option<String>, builder: NodeBuilder) {
        let Some(dialog) = MENU_DIALOGS.with(|m| m.borrow().get(&id).cloned()) else { return };
        let element = table_id.and_then(|t| dialog.id_to_element.borrow().borrow().get(&t).cloned());
        let Some(element) = element else { return };
        let table: Option<Rc<dyn arc_core::scene::element::Element>> = if element.find_class::<Table>().is_some() {
            Some(element.clone())
        } else if let Some(pane) = element.find_class::<arc_core::scene::ui::scroll_pane::ScrollPane>() {
            let _ = pane;
            element.get_children().first().filter(|c| c.find_class::<Table>().is_some()).cloned()
        } else {
            None
        };
        let Some(table) = table else { return };
        let table = table.find_class::<Table>().expect("Table");

        table.clear();
        let weak = Rc::downgrade(&dialog);
        let result = UiTreeBuilder::build_listener(
            table,
            &builder,
            Some(Rc::new(move |res: MenuResult| {
                //forward results to original listener
                if let Some(d) = weak.upgrade() {
                    let l = d.original_listener.borrow().clone();
                    if let Some(l) = l {
                        l(res);
                    }
                }
            })),
        );
        //save new element IDs and images
        let new_ids: Vec<_> = result.id_elements.borrow().entries().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (k, v) in new_ids {
            dialog.id_to_element.borrow().borrow_mut().put(k, v);
        }
        dialog.add_images(&result.images);
    }

    /// `hideMenuBuilder(int menuId)`
    #[remote(variants = both, packet = "HideMenuBuilderCallPacket")]
    pub fn hide_menu_builder(menu_id: i32) {
        let d = MENU_DIALOGS.with(|m| m.borrow_mut().remove(&menu_id));
        if let Some(d) = d {
            d.dialog.hide();
        }
    }

    //do not invoke any of the methods below directly, use Call

    /// `menuBuilderChoose(Player player, int menuId, MenuResult results)`
    #[remote(targets = both, called = both, packet = "MenuBuilderChooseCallPacket")]
    pub fn menu_builder_choose(player: Option<Rc<dyn Playerc>>, menu_id: i32, results: MenuResult) {
        if let Some(player) = player {
            Events::fire(&MenuBuilderOptionChooseEvent { player: player.clone(), menu_id, result: results.clone() });

            let l = MENU_BUILDER_LISTENERS.with(|l| l.borrow().get(menu_id as usize).cloned().filter(|_| menu_id >= 0));
            if let Some(l) = l {
                l(&player, &results);
            }
        }
    }

    /// `textInput(int textInputId, String title, String message, int textLength, String def, boolean numeric)`
    #[remote(variants = both, packet = "TextInputCallPacket")]
    pub fn text_input(text_input_id: i32, title: Option<String>, message: Option<String>, text_length: i32, def: Option<String>, numeric: bool) {
        Self::text_input_allow_empty(text_input_id, title, message, text_length, def, numeric, false);
    }

    /// `textInput(int textInputId, String title, String message, int textLength, String def, boolean numeric, boolean allowEmpty)`
    #[remote(variants = both, packet = "TextInputCallPacket2")]
    pub fn text_input_allow_empty(text_input_id: i32, title: Option<String>, message: Option<String>, text_length: i32, def: Option<String>, numeric: bool, allow_empty: bool) {
        let title = title.unwrap_or_default();
        let message = message.unwrap_or_default();
        let def = def.unwrap_or_default();

        Vars::ui().show_text_input_full(
            &title,
            &message,
            text_length,
            &def,
            numeric,
            allow_empty,
            Rc::new(move |text| Call::text_input_result(Some(Vars::player()), text_input_id, Some(text))),
            Rc::new(move || Call::text_input_result(Some(Vars::player()), text_input_id, None)),
        );
    }

    /// `textInputResult(Player player, int textInputId, String text)`
    #[remote(targets = both, called = both, packet = "TextInputResultCallPacket")]
    pub fn text_input_result(player: Option<Rc<dyn Playerc>>, text_input_id: i32, text: Option<String>) {
        if let Some(player) = player {
            Events::fire(&TextInputEvent { player: player.clone(), text_input_id, text: text.clone() });
            let l = TEXT_INPUT_LISTENERS.with(|l| l.borrow().get(text_input_id as usize).cloned().filter(|_| text_input_id >= 0));
            if let Some(l) = l {
                l(&player, text);
            }
        }
    }

    /// `setHudText(String message)`
    #[remote(variants = both, unreliable, packet = "SetHudTextCallPacket")]
    pub fn set_hud_text(message: Option<String>) {
        let Some(message) = message else { return };

        if let Some(h) = Vars::ui().hudfrag.borrow().as_ref() {
            h.set_hud_text(&message);
        }
    }

    /// `hideHudText()`
    #[remote(variants = both, packet = "HideHudTextCallPacket")]
    pub fn hide_hud_text() {
        if let Some(h) = Vars::ui().hudfrag.borrow().as_ref() {
            h.toggle_hud_text(false);
        }
    }

    /// TCP version
    /// `setHudTextReliable(String message)`
    #[remote(variants = both, packet = "SetHudTextReliableCallPacket")]
    pub fn set_hud_text_reliable(message: Option<String>) {
        Self::set_hud_text(message);
    }

    /// `announce(String message)`
    #[remote(variants = both, packet = "AnnounceCallPacket")]
    pub fn announce(message: Option<String>) {
        let Some(message) = message else { return };

        Vars::ui().announce(&message);
    }

    /// `infoMessage(String message)`
    #[remote(variants = both, packet = "InfoMessageCallPacket")]
    pub fn info_message(message: Option<String>) {
        let Some(message) = message else { return };

        Vars::ui().show_text("", &message);
    }

    /// `infoPopup(String message, String id, float duration, int align, int top, int left, int bottom, int right)`
    #[remote(variants = both, unreliable, packet = "InfoPopupCallPacket2")]
    #[allow(clippy::too_many_arguments)]
    pub fn info_popup(message: Option<String>, id: Option<String>, duration: f32, align: i32, top: i32, left: i32, bottom: i32, right: i32) {
        Vars::ui().show_info_popup(message.as_deref(), id.as_deref(), duration, align, top, left, bottom, right);
    }

    /// `infoPopupReliable(String message, String id, float duration, int align, int top, int left, int bottom, int right)`
    #[remote(variants = both, packet = "InfoPopupReliableCallPacket2")]
    #[allow(clippy::too_many_arguments)]
    pub fn info_popup_reliable(message: Option<String>, id: Option<String>, duration: f32, align: i32, top: i32, left: i32, bottom: i32, right: i32) {
        Self::info_popup(message, id, duration, align, top, left, bottom, right);
    }

    /// `infoPopup(String message, float duration, int align, int top, int left, int bottom, int right)`
    #[remote(variants = both, unreliable, packet = "InfoPopupCallPacket")]
    pub fn info_popup_no_id(message: Option<String>, duration: f32, align: i32, top: i32, left: i32, bottom: i32, right: i32) {
        Self::info_popup(message, None, duration, align, top, left, bottom, right);
    }

    /// `infoPopupReliable(String message, float duration, int align, int top, int left, int bottom, int right)`
    #[remote(variants = both, packet = "InfoPopupReliableCallPacket")]
    pub fn info_popup_reliable_no_id(message: Option<String>, duration: f32, align: i32, top: i32, left: i32, bottom: i32, right: i32) {
        Self::info_popup_no_id(message, duration, align, top, left, bottom, right);
    }

    /// `label(String message, int id, float duration, float worldx, float worldy, int flags)`
    #[remote(variants = both, unreliable, packet = "LabelCallPacket3")]
    pub fn label(message: Option<String>, id: i32, duration: f32, worldx: f32, worldy: f32, flags: i32) {
        Vars::ui().show_label(message.as_deref(), id, duration, worldx, worldy, flags);
    }

    /// `labelReliable(String message, int id, float duration, float worldx, float worldy, int flags)`
    #[remote(variants = both, packet = "LabelReliableCallPacket3")]
    pub fn label_reliable(message: Option<String>, id: i32, duration: f32, worldx: f32, worldy: f32, flags: i32) {
        Self::label(message, id, duration, worldx, worldy, flags);
    }

    /// `label(String message, int id, float duration, float worldx, float worldy)`
    #[remote(variants = both, unreliable, packet = "LabelCallPacket2")]
    pub fn label_default_flags(message: Option<String>, id: i32, duration: f32, worldx: f32, worldy: f32) {
        use crate::entities::comp::world_label_comp::WorldLabelComp as W;
        Self::label(message, id, duration, worldx, worldy, (W::flagBackground | W::flagAutoscale | W::flagOutline) as i32);
    }

    /// `labelReliable(String message, int id, float duration, float worldx, float worldy)`
    #[remote(variants = both, packet = "LabelReliableCallPacket2")]
    pub fn label_reliable_default_flags(message: Option<String>, id: i32, duration: f32, worldx: f32, worldy: f32) {
        Self::label_default_flags(message, id, duration, worldx, worldy);
    }

    /// `label(String message, float duration, float worldx, float worldy)`
    #[remote(variants = both, unreliable, packet = "LabelCallPacket")]
    pub fn label_no_id(message: Option<String>, duration: f32, worldx: f32, worldy: f32) {
        Self::label_default_flags(message, -1, duration, worldx, worldy);
    }

    /// `labelReliable(String message, float duration, float worldx, float worldy)`
    #[remote(variants = both, packet = "LabelReliableCallPacket")]
    pub fn label_reliable_no_id(message: Option<String>, duration: f32, worldx: f32, worldy: f32) {
        Self::label_default_flags(message, -1, duration, worldx, worldy);
    }

    /// internal use only
    /// `removeWorldLabel(int id)`
    #[remote(variants = both, packet = "RemoveWorldLabelCallPacket")]
    pub fn remove_world_label(id: i32) {
        let label = crate::gen_::Groups::sync().get_by_id(id);
        if let Some(l) = label {
            if l.as_world_labelc().is_some() {
                l.remove();
            }
        }
    }

    /// `infoToast(String message, float duration)`
    #[remote(variants = both, packet = "InfoToastCallPacket")]
    pub fn info_toast(message: Option<String>, duration: f32) {
        let Some(message) = message else { return };

        Vars::ui().show_info_toast(&message, duration);
    }

    /// `warningToast(int unicode, String text)`
    #[remote(variants = both, packet = "WarningToastCallPacket")]
    pub fn warning_toast(unicode: i32, text: Option<String>) {
        let Some(text) = text else { return };
        let icon = Fonts::icon();
        if icon.get_data().get_glyph(unicode as u16).is_none() {
            return;
        }

        if let Some(h) = Vars::ui().hudfrag.borrow().as_ref() {
            h.show_toast_icon(Fonts::get_glyph(&icon, unicode as u16), &text);
        }
    }

    /// `openURI(String uri)`
    #[remote(variants = both, packet = "OpenURICallPacket")]
    pub fn open_uri(uri: Option<String>) {
        let Some(uri) = uri else { return };

        Vars::ui().show_confirm_text(&Core::bundle().format("linkopen", &[uri.clone().into()]), Rc::new(move || {
            Core::app().open_uri(&uri);
        }));
    }

    /// `copyToClipboard(String text)`
    #[remote(variants = both, packet = "CopyToClipboardCallPacket")]
    pub fn copy_to_clipboard(text: Option<String>) {
        let Some(text) = text else { return };

        Vars::ui().show_confirm_text(&Core::bundle().format("clipboardcopy", &[text.clone().into()]), Rc::new(move || {
            Core::app().set_clipboard_text(&text);
        }));
    }
}

/// `Menus.MenuDialog`: composition over a `BaseDialog`.
struct MenuDialog {
    dialog: Rc<BaseDialog>,
    //retained for easy lookup if an element needs to be replaced
    id_to_element: RefCell<IdElements>,
    // every streamed image built into this dialog, keyed by the region name
    images: StreamedImages,
    original_listener: RefCell<Option<ResultListener>>,
    was_hidden: std::cell::Cell<bool>,
}

thread_local! {
    static TEXTURE_STREAM_LISTENER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl MenuDialog {
    /// `MenuDialog()`, with the class initializer (`static{}`) run the first time.
    fn new() -> Rc<MenuDialog> {
        if !TEXTURE_STREAM_LISTENER.with(|f| f.replace(true)) {
            // refresh images that are received after the dialog is already opened
            std::mem::forget(Events::on(|e: &TextureStreamEvent| {
                let dialogs: Vec<Rc<MenuDialog>> = MENU_DIALOGS.with(|m| m.borrow().values().cloned().collect());
                for dialog in dialogs {
                    let imgs = dialog.images.borrow().get(&e.name).cloned();
                    if let Some(imgs) = imgs {
                        let drawable = Core::atlas().drawable(&e.name);
                        for img in imgs {
                            img.set_drawable(Some(drawable.clone()));
                        }
                    }
                }
            }));
        }
        Rc::new(MenuDialog {
            dialog: BaseDialog::new(""),
            id_to_element: RefCell::new(Rc::new(RefCell::new(arc_core::struct_::object_map::ObjectMap::new()))),
            images: Rc::new(RefCell::new(arc_core::struct_::object_map::ObjectMap::new())),
            original_listener: RefCell::new(None),
            was_hidden: std::cell::Cell::new(false),
        })
    }

    /// `addImages(ObjectMap<String, Seq<Image>> images)`
    fn add_images(&self, images: &StreamedImages) {
        let entries: Vec<(String, Vec<_>)> = images.borrow().entries().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (region, imgs) in entries {
            let mut mine = self.images.borrow_mut();
            if let Some(list) = mine.get_mut(&region) {
                list.extend(imgs);
            } else {
                mine.put(region, imgs);
            }
        }
    }
}
