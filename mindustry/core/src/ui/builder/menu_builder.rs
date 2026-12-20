// port of: Mindustry-160.8/core/src/mindustry/ui/builder/MenuBuilder.java

use std::rc::Rc;

use crate::gen_::{Call, Playerc};
use crate::ui::builder::ui_builder::{NodeBuilder, NodeBuilderT};
use crate::ui::builder::ui_dsl_parser::UiDslParser;

/// Builder for presenting a complex menu to the player.
#[derive(Clone)]
pub struct MenuBuilder {
    /// Title string; if null, no title is shown at all (the orange bar is removed too)
    pub title: Option<String>,
    /// If false, the dialog will not immediately be hidden when a button with a click listener is clicked. keep in mind that users will be able to spam buttons.
    pub hide_on_click: bool,
    /// If true (default), existing menus with this ID are hidden.
    pub hide_existing: bool,
    /// If true (default), the dialog fills the screen. If you're showing something small, make it false. For large complex menus, this has to be true in order to work properly.
    pub fill_screen: bool,
    /// Unique value that is passed to the result after menu is closed.
    pub token: i64,
    /// ID for menu callback; you can reuse this as long as you have unique keys for button results.
    pub id: i32,
    /// contents of the dialog, must not be null
    pub ui: NodeBuilder,
}

impl MenuBuilder {
    /// The fields of `new MenuBuilder()` (the Java `ui` starts null: here an empty table).
    fn new() -> MenuBuilder {
        MenuBuilder { title: None, hide_on_click: true, hide_existing: true, fill_screen: true, token: 0, id: 0, ui: NodeBuilder::new(crate::ui::builder::ui_key::UiKey::table) }
    }

    /// @return a menu constructed from a builder.
    /// `of(NodeBuilder<?> ui)`
    pub fn of(ui: impl NodeBuilderT) -> MenuBuilder {
        let mut builder = MenuBuilder::new();
        builder.ui = ui.into_node();
        builder
    }

    /// @return a menu constructed from a DSL string (see UI DSL docs).
    /// `of(String dslString)`
    pub fn of_dsl(dsl_string: &str) -> MenuBuilder {
        let mut builder = MenuBuilder::new();
        builder.ui = UiDslParser::parse(dsl_string).0;
        builder
    }

    /// Submits this menu to the relevant player.
    /// `show(Player player)`
    pub fn show(&self, player: &Rc<dyn Playerc>) {
        let con = player.con().clone().expect("NullPointerException: player.con is null");
        Call::menu_builder_con(&*con, self.id, self.token, self.title.clone(), self.hide_on_click, self.hide_existing, self.fill_screen, self.ui.clone());
    }

    /// Submits this menu to all players.
    /// `showAll()`
    pub fn show_all(&self) {
        Call::menu_builder(self.id, self.token, self.title.clone(), self.hide_on_click, self.hide_existing, self.fill_screen, self.ui.clone());
    }

    /// Rebuilds a specific Table with the specified elementId. This can be used for updating dialog content based on user interaction.
    /// `update(Player player, String elementId)`
    pub fn update(&self, player: &Rc<dyn Playerc>, element_id: &str) {
        let con = player.con().clone().expect("NullPointerException: player.con is null");
        Call::menu_builder_update_con(&*con, self.id, Some(element_id.to_string()), self.ui.clone());
    }

    /// `hideExisting(boolean hideExisting)`
    pub fn hide_existing(mut self, hide_existing: bool) -> MenuBuilder {
        self.hide_existing = hide_existing;
        self
    }

    /// `token(long token)`
    pub fn token(mut self, token: i64) -> MenuBuilder {
        self.token = token;
        self
    }

    /// `title(String title)`
    pub fn title(mut self, title: &str) -> MenuBuilder {
        self.title = Some(title.to_string());
        self
    }

    /// `hideOnClick(boolean hideOnClick)`
    pub fn hide_on_click(mut self, hide_on_click: bool) -> MenuBuilder {
        self.hide_on_click = hide_on_click;
        self
    }

    /// `fillScreen(boolean fillScreen)`
    pub fn fill_screen(mut self, fill_screen: bool) -> MenuBuilder {
        self.fill_screen = fill_screen;
        self
    }

    /// `id(int id)`
    pub fn id(mut self, id: i32) -> MenuBuilder {
        self.id = id;
        self
    }
}

