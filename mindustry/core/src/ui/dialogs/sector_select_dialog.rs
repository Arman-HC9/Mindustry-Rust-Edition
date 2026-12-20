// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/SectorSelectDialog.java

//! internal use only!

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::input::key_code::KeyCode;
use arc_core::scene::element::ElementExt;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::TextField;

use crate::content::planets::Planets;
use crate::gen_::Icon;
use crate::type_::planet::Planet;
use crate::type_::sector_preset::SectorPreset;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

struct State {
    sectors: Rc<Table>,
    planet: RefCell<&'static Planet>,
    cons: RefCell<Rc<dyn Fn(&'static SectorPreset)>>,
    search: RefCell<Option<Rc<TextField>>>,
    dialog: RefCell<std::rc::Weak<BaseDialog>>,
}

/// `SectorSelectDialog`
pub struct SectorSelectDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

fn matches(planet: &'static Planet, sector: &'static SectorPreset, text: &str) -> bool {
    sector.planet.get().is_some_and(|p| std::ptr::eq(p, planet))
        && sector.require_unlock.get()
        && (text.is_empty() || sector.name.to_lowercase().contains(text) || sector.localized_name.borrow().to_lowercase().contains(text))
}

impl SectorSelectDialog {
    /// `new SectorSelectDialog()`
    pub fn new() -> SectorSelectDialog {
        let dialog = BaseDialog::new("@database-category.sector");
        let s = Rc::new(State {
            sectors: Table::create(),
            planet: RefCell::new(Planets::serpulo()),
            cons: RefCell::new(Rc::new(|_| {})),
            search: RefCell::new(None),
            dialog: RefCell::new(Rc::downgrade(&dialog)),
        });

        dialog.cont.top();
        {
            let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
            dialog.cont.table_cons(move |t| {
                t.image(Some(Icon::zoom()));
                let s3 = s2.clone();
                let field = t.field(Some(""), Some(Rc::new(move |_: String| Self::rebuild(&s3)))).width(300.0).get();
                let (s4, dw2, f2) = (s2.clone(), dw.clone(), field.clone());
                field.key_down_key(KeyCode::enter, Rc::new(move || {
                    let text = f2.get_text().to_lowercase();
                    let planet = *s4.planet.borrow();
                    let found = Vars::content().sectors().into_iter().find(|sec| matches(planet, sec, &text));
                    if let Some(found) = found {
                        (s4.cons.borrow().clone())(found);
                        if let Some(d) = dw2.upgrade() {
                            d.hide();
                        }
                    }
                }));
                *s2.search.borrow_mut() = Some(field);
            });
        }
        dialog.cont.row();

        dialog.cont.pane(s.sectors.clone()).grow().top();
        s.sectors.top();

        dialog.add_close_button();

        {
            let s2 = s.clone();
            dialog.shown(Rc::new(move || {
                if let Some(search) = s2.search.borrow().as_ref() {
                    search.clear_text();
                    search.request_keyboard();
                    let sc = search.clone();
                    arc_core::rt::main_post::post(move || sc.request_keyboard());
                }
                Self::rebuild(&s2);
            }));
        }

        SectorSelectDialog { dialog, s }
    }

    /// `show(Planet planet, Cons<SectorPreset> cons)`
    pub fn show(&self, planet: &'static Planet, cons: Rc<dyn Fn(&'static SectorPreset)>) {
        *self.s.planet.borrow_mut() = planet;
        *self.s.cons.borrow_mut() = cons;

        self.dialog.show();
    }

    fn rebuild(s: &Rc<State>) {
        s.sectors.clear();

        let text = s.search.borrow().as_ref().map(|f| f.get_text().to_lowercase()).unwrap_or_default();
        let planet = *s.planet.borrow();

        for sector in Vars::content().sectors() {
            if matches(planet, sector, &text) {
                let s2 = s.clone();
                let icon = Rc::new(TextureRegionDrawable::new_region(&sector.ui_icon.borrow().clone().unwrap_or_default())) as arc_core::scene::style::drawable::DrawableRef;
                s.sectors
                    .button_image_style_size(
                        &sector.localized_name.borrow(),
                        icon,
                        Styles::grayt(),
                        32.0,
                        Rc::new(move || {
                            (s2.cons.borrow().clone())(sector);
                            if let Some(d) = s2.dialog.borrow().upgrade() {
                                d.hide();
                            }
                        }),
                    )
                    .size_wh(400.0, 50.0)
                    .margin(4.0)
                    .pad(3.0);
                s.sectors.row();
            }
        }
    }
}

impl Default for SectorSelectDialog {
    fn default() -> Self {
        Self::new()
    }
}
