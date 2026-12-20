// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/LanguageDialog.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::text_button::TextButton;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::element::ElementExt;
use arc_core::util::log::Log;

use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `LanguageDialog.displayNames`
pub const DISPLAY_NAMES: &[(&str, &str)] = &[
    ("ca", "Català"),
    ("id_ID", "Bahasa Indonesia"),
    ("da", "Dansk"),
    ("de", "Deutsch"),
    ("et", "Eesti"),
    ("en", "English"),
    ("es", "Español"),
    ("eu", "Euskara"),
    ("fil", "Filipino"),
    ("fr", "Français"),
    ("it", "Italiano"),
    ("lt", "Lietuvių"),
    ("hu", "Magyar"),
    ("nl", "Nederlands"),
    ("nl_BE", "Nederlands (België)"),
    ("pl", "Polski"),
    ("pt_BR", "Português (Brasil)"),
    ("pt_PT", "Português (Portugal)"),
    ("ro", "Română"),
    ("fi", "Suomi"),
    ("sv", "Svenska"),
    ("vi", "Tiếng Việt"),
    ("tk", "Türkmen dili"),
    ("tr", "Türkçe"),
    ("cs", "Čeština"),
    ("be", "Беларуская"),
    ("bg", "Български"),
    ("ru", "Русский"),
    ("sr", "Српски"),
    ("uk_UA", "Українська"),
    ("th", "ไทย"),
    ("zh_CN", "简体中文"),
    ("zh_TW", "正體中文"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("router", "router"),
];

/// `LanguageDialog`
pub struct LanguageDialog {
    pub dialog: Rc<BaseDialog>,
    last_locale: Rc<RefCell<Option<String>>>,
}

impl LanguageDialog {
    /// `getDisplayName(Locale locale)`
    pub fn get_display_name(locale: &str) -> String {
        let s = locale.replace("in_ID", "id_ID");
        DISPLAY_NAMES.iter().find(|(k, _)| *k == s).map_or(s.clone(), |(_, v)| v.to_string())
    }

    /// `new LanguageDialog()`
    pub fn new() -> LanguageDialog {
        let dialog = BaseDialog::new("@settings.language");
        dialog.add_close_button();
        let last_locale = Rc::new(RefCell::new(None));
        let this = LanguageDialog { dialog, last_locale };
        this.setup();
        this
    }

    /// `setup()`
    fn setup(&self) {
        let langs = Table::create();
        langs.margin_right(24.0).margin_left(24.0);
        let pane = ScrollPane::new(Some(langs.clone()));
        pane.set_scrolling_disabled(true, false);

        let group = ButtonGroup::<TextButton>::new();

        for loc in Vars::locales().iter() {
            let button = TextButton::new_style(&Self::get_display_name(loc), Styles::flat_togglet());
            let loc_c = loc.clone();
            button.clicked(Rc::new(move || {
                if Self::current_locale() == loc_c {
                    return;
                }
                Core::settings().put("locale", loc_c.clone());
                Log::info("Setting locale: @", &[&loc_c.as_str()]);
                Vars::player().set_locale(loc_c.clone());
                Vars::ui().show_info("@language.restart");
            }));
            let loc_c = loc.clone();
            langs.add(button).group(&group).update(move |t| t.set_checked(loc_c == Self::current_locale())).size_wh(400.0, 50.0).row();
        }

        self.dialog.cont.add(pane);
    }

    /// `getLocale()` (the locale as its `toString()`)
    pub fn current_locale() -> String {
        let mut loc = Core::settings().get_string("locale").unwrap_or_else(|| "default".into());

        if loc == "default" {
            Self::find_closest_locale();
            loc = Core::settings().get_string("locale").unwrap_or_else(|| "en".into());
        }
        loc
    }

    /// `findClosestLocale()`
    fn find_closest_locale() {
        let default = arc_core::rt::locale::Locale::get_default().to_string();
        let default_lang = arc_core::rt::locale::Locale::get_default().get_language().to_string();
        // check exact locale
        for l in Vars::locales().iter() {
            if *l == default {
                Core::settings().put("locale", l.clone());
                return;
            }
        }

        // find by language
        for l in Vars::locales().iter() {
            if l.split('_').next() == Some(&default_lang[..]) {
                Core::settings().put("locale", l.clone());
                return;
            }
        }

        Core::settings().put("locale", "en");
    }
}

impl Default for LanguageDialog {
    fn default() -> Self {
        Self::new()
    }
}
