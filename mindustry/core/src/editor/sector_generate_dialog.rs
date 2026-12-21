// port of: Mindustry-160.8/core/src/mindustry/editor/SectorGenerateDialog.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::scene::element::ElementExt;
use arc_core::util::align::Align;
use arc_core::util::strings::Strings;

use crate::content::planets::Planets;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::type_::planet::Planet;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::world_params::WorldParams;

struct State {
    planet: Cell<&'static Planet>,
    sector: Cell<i32>,
    seed: Cell<i32>,
    /// kept alive so the dialogs' closures can reach each other
    _unused: RefCell<()>,
}

/// `SectorGenerateDialog`
pub struct SectorGenerateDialog {
    pub dialog: Rc<BaseDialog>,
    _s: Rc<State>,
}

impl SectorGenerateDialog {
    /// `new SectorGenerateDialog()`
    pub fn new() -> Rc<SectorGenerateDialog> {
        let dialog = BaseDialog::new("@editor.sectorgenerate");
        let s = Rc::new(State { planet: Cell::new(Planets::erekir()), sector: Cell::new(0), seed: Cell::new(0), _unused: RefCell::new(()) });
        Self::setup(&dialog, &s);
        Rc::new(SectorGenerateDialog { dialog, _s: s })
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        dialog.cont.clear();
        dialog.buttons.clear();

        dialog.add_close_button();

        dialog.cont.defaults().left();

        dialog.cont.add_str("@editor.planet").pad_right(10.0);

        {
            let s2 = s.clone();
            let b = dialog
                .cont
                .button(
                    &s.planet.get().localized_name.borrow(),
                    Some(Rc::new(move || {
                        let d = BaseDialog::new("");
                        let (s3, d3) = (s2.clone(), d.clone());
                        d.cont.pane_cons(move |p| {
                            p.set_background(Some(Tex::button()));
                            p.margin(10.0);
                            let mut i = 0;

                            for plan in Vars::content().planets() {
                                if plan.generator.get().is_none() || plan.sectors.borrow().is_empty() || !plan.accessible.get() {
                                    continue;
                                }

                                let (s4, d4) = (s3.clone(), d3.clone());
                                p.button_style(
                                    &plan.localized_name.borrow(),
                                    Styles::flat_togglet(),
                                    Some(Rc::new(move || {
                                        s4.planet.set(plan);
                                        s4.sector.set(s4.sector.get().min(plan.sectors.borrow().len() as i32 - 1));
                                        s4.seed.set(0);
                                        d4.hide();
                                    })),
                                )
                                .size_wh(110.0, 45.0)
                                .checked(std::ptr::eq(s3.planet.get(), plan));

                                i += 1;
                                if i % 4 == 0 {
                                    p.row();
                                }
                            }
                        });
                        d.dialog.set_fill_parent(false);
                        d.add_close_button();
                        d.show();
                    })),
                )
                .size_wh(200.0, 40.0)
                .get();
            let s3 = s.clone();
            b.get_label().set_text_prov(Rc::new(move || s3.planet.get().localized_name.borrow().clone()));
        }

        dialog.cont.row();

        dialog.cont.add_str("@editor.sector").pad_right(10.0);

        {
            let (s2, s3) = (s.clone(), s.clone());
            dialog
                .cont
                .field(
                    Some(&s.sector.get().to_string()),
                    Some(Rc::new(move |text: String| s2.sector.set(Strings::parse_int(&text)))),
                )
                .width(200.0)
                .valid(Rc::new(move |text: &str| (s3.planet.get().sectors.borrow().len() as i32) > Strings::parse_int_or(text, 99999) && Strings::parse_int_or(text, 9999) >= 0));
        }

        dialog.cont.row();

        dialog.cont.add_str("@editor.seed").pad_right(10.0);

        {
            let s2 = s.clone();
            dialog
                .cont
                .field(Some(&s.seed.get().to_string()), Some(Rc::new(move |text: String| s2.seed.set(Strings::parse_int(&text)))))
                .width(200.0)
                .valid(Rc::new(|text: &str| Strings::can_parse_int(text)));
        }

        dialog.cont.row();

        {
            let s2 = s.clone();
            dialog
                .cont
                .label(Rc::new(move || {
                    let size = s2.planet.get().sectors.borrow()[s2.sector.get() as usize].get_size();
                    format!("[ {size}x{size} ]")
                }))
                .color(&Pal::accent)
                .center()
                .label_align(Align::center)
                .pad_top(5.0)
                .colspan(2);
        }

        {
            let (d, s2) = (dialog.clone(), s.clone());
            dialog.buttons.button_image(
                "@editor.apply",
                Icon::ok(),
                Rc::new(move || {
                    let (d, s2) = (d.clone(), s2.clone());
                    Vars::ui().load_and(move || {
                        Self::apply(&s2);
                        d.hide();
                    });
                }),
            );
        }
    }

    /// `apply()`
    fn apply(s: &Rc<State>) {
        let s = s.clone();
        Vars::ui().load_and(move || {
            Vars::editor().clear_op();
            Vars::editor().load(|| {
                let sectorobj = s.planet.get().sectors.borrow()[s.sector.get() as usize].clone();

                // remove presets during generation: massive hack, but it works
                let preset = sectorobj.preset.get();
                sectorobj.preset.set(None);

                // TODO: is this a good idea? all rules and map state are cleared, but it fixes inconsistent gen
                Vars::logic().reset();
                let mut params = WorldParams::new();
                params.seed_offset = s.seed.get();
                Vars::world().load_sector_params(&sectorobj, &params);

                sectorobj.preset.set(preset);

                Vars::editor().update_renderer();
                Vars::state().rules.sector = None.into();
                // clear extra filters
                Vars::editor().tags.borrow_mut().put("genfilters".to_string(), "{}".to_string());
            });
        });
    }
}
