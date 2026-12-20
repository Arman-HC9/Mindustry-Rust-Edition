// port of: Mindustry-160.8/core/src/mindustry/editor/MapObjectivesDialog.java

// PORT-INCOMPLETE: the dialog itself (the field interpreters built by reflection, `MapObjectivesCanvas`); only the static selection helpers
// `showTeamSelect` and `showContentSelect` are ported.

use std::rc::Rc;

use arc_core::scene::element::ElementExt;
use arc_core::scene::event::hand_cursor_listener::HandCursorListener;
use arc_core::util::scaling::Scaling;

use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::{UnlockableExt, UnlockableT};
use crate::game::team::Team;
use crate::gen_::{Icon, Tex};
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `MapObjectivesDialog`
pub struct MapObjectivesDialog;

impl MapObjectivesDialog {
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
