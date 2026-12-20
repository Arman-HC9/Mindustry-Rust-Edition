// port of: Mindustry-160.8/core/src/mindustry/editor/MapInfoDialog.java

// PORT-INCOMPLETE: the generation filters are not persisted in `genfilters` (the JSON form of filters).

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::table::Table;

use crate::editor::map_generate_dialog::MapGenerateDialog;
use crate::editor::data::map_assets_dialog::MapAssetsDialog;
use crate::editor::map_locales_dialog::MapLocalesDialog;
use crate::editor::map_objectives_dialog::MapObjectivesDialog;
use crate::editor::map_processors_dialog::MapProcessorsDialog;
use crate::editor::wave_info_dialog::WaveInfoDialog;
use crate::game::rules::Rules;
use crate::gen_::{Icon, Tex};
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::custom_rules_dialog::CustomRulesDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `MapInfoDialog`
pub struct MapInfoDialog {
    pub dialog: Rc<BaseDialog>,
    wave_info: Rc<WaveInfoDialog>,
    generate: Rc<MapGenerateDialog>,
    processors: Rc<MapProcessorsDialog>,
    locales: Rc<MapLocalesDialog>,
    objectives: Rc<MapObjectivesDialog>,
    patches: Rc<MapAssetsDialog>,
    rule_info: CustomRulesDialog,
    /// the rules being edited by `ruleInfo` (`state.rules` is a plain field here: they are written back when the dialog hides)
    rules: Rc<RefCell<Rules>>,
}

impl MapInfoDialog {
    /// `new MapInfoDialog()`
    pub fn new() -> Rc<MapInfoDialog> {
        let dialog = BaseDialog::new("@editor.mapinfo");
        dialog.add_close_button();

        let this = Rc::new(MapInfoDialog { dialog: dialog.clone(), wave_info: WaveInfoDialog::new(), generate: MapGenerateDialog::new(false), processors: MapProcessorsDialog::new(), locales: MapLocalesDialog::new(), objectives: MapObjectivesDialog::new(), patches: MapAssetsDialog::new(), rule_info: CustomRulesDialog::new(), rules: Rc::new(RefCell::new(Rules::default())) });

        {
            let r = this.rules.clone();
            this.rule_info.dialog.hidden(Rc::new(move || {
                Vars::state().rules = r.borrow().clone();
            }));
        }

        let t2 = this.clone();
        dialog.shown(Rc::new(move || Self::setup(&t2)));

        this
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `setup()`
    fn setup(this: &Rc<MapInfoDialog>) {
        let dialog = &this.dialog;
        dialog.cont.clear();

        let this2 = this.clone();
        dialog
            .cont
            .pane_cons(move |t| {
                let this = this2.clone();
                t.add_str("@editor.mapname").pad_right(8.0).left();
                t.defaults().pad_top(15.0);

                let name_text = Vars::editor().tags.borrow().get(&"name".to_string()).cloned().unwrap_or_default();
                let name = t
                    .field(
                        Some(&name_text),
                        Some(Rc::new(move |text: String| {
                            Vars::editor().tags.borrow_mut().put("name".to_string(), text);
                        })),
                    )
                    .size_wh(400.0, 55.0)
                    .max_text_length(50)
                    .get();
                name.set_message_text(Some("@unknown"));

                t.row();
                t.add_str("@editor.description").pad_right(8.0).left();

                let desc_text = Vars::editor().tags.borrow().get(&"description".to_string()).cloned().unwrap_or_default();
                let description = t
                    .area_style(
                        Some(&desc_text),
                        Styles::area_field(),
                        Rc::new(move |text: String| {
                            Vars::editor().tags.borrow_mut().put("description".to_string(), text);
                        }),
                    )
                    .size_wh(400.0, 140.0)
                    .max_text_length(1000)
                    .get();

                t.row();
                t.add_str("@editor.author").pad_right(8.0).left();

                let author_text = Vars::editor().tags.borrow().get(&"author".to_string()).cloned().unwrap_or_default();
                let author = t
                    .field(
                        Some(&author_text),
                        Some(Rc::new(move |text: String| {
                            Vars::editor().tags.borrow_mut().put("author".to_string(), text);
                        })),
                    )
                    .size_wh(400.0, 55.0)
                    .max_text_length(50)
                    .get();
                author.set_message_text(Some("@unknown"));

                t.row();

                t.table_cons(move |r| {
                    r.set_background(Some(Tex::button()));
                    r.defaults().width(230.0).height(60.0);

                    let style = Styles::flatt();

                    {
                        let this = this.clone();
                        r.button_image_style(
                            "@editor.rules",
                            Icon::list(),
                            style.clone(),
                            Rc::new(move || {
                                *this.rules.borrow_mut() = Vars::state().rules.clone();
                                this.rule_info.show(this.rules.clone(), Rc::new(Rules::default));
                                this.dialog.hide();
                            }),
                        )
                        .margin_left(10.0);
                    }

                    {
                        let this = this.clone();
                        r.button_image_style(
                            "@editor.waves",
                            Icon::units(),
                            style.clone(),
                            Rc::new(move || {
                                this.wave_info.show();
                                this.dialog.hide();
                            }),
                        )
                        .margin_left(10.0);
                    }

                    r.row();

                    {
                        let this = this.clone();
                        r.button_image_style(
                            "@editor.objectives",
                            Icon::info(),
                            style.clone(),
                            Rc::new(move || {
                                this.objectives.show_objectives(
                                    Vars::state().rules.objectives.all.clone(),
                                    Rc::new(|all| Vars::state().rules.objectives.all = all),
                                );
                                this.dialog.hide();
                            }),
                        )
                        .margin_left(10.0);
                    }

                    r.row();

                    {
                        let this = this.clone();
                        r.button_image_style(
                            "@editor.generation",
                            Icon::terrain(),
                            style.clone(),
                            Rc::new(move || {
                                // randomize so they're not all the same seed
                                let tag = Vars::editor().tags.borrow().get(&"genfilters".to_string()).cloned().unwrap_or_default();
                                let res = Vars::maps().read_filters(Some(&tag));
                                for f in res.iter() {
                                    f.randomize();
                                }

                                this.generate.show_with(
                                    res,
                                    Rc::new(|filters| {
                                        // reset seed to 0 so it is not written
                                        for f in filters.iter() {
                                            f.filter().seed.set(0);
                                        }
                                        // PORT-INCOMPLETE: `editor.tags.put("genfilters", JsonIO.write(filters))`
                                    }),
                                );
                                this.dialog.hide();
                            }),
                        )
                        .margin_left(10.0);
                    }

                    {
                        let this = this.clone();
                        r.button_image_style(
                            "@editor.locales",
                            Icon::fileText(),
                            style.clone(),
                            Rc::new(move || {
                                let json = Vars::editor().tags.borrow().get(&"locales".to_string()).cloned().unwrap_or_else(|| "{}".to_string());
                                match std::panic::catch_unwind(|| crate::type_::map_locales::MapLocales::from_json(&json)) {
                                    Ok(res) => this.locales.show(res),
                                    Err(e) => {
                                        this.locales.show(crate::type_::map_locales::MapLocales::new());
                                        let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|m| m.to_string())).unwrap_or_default();
                                        Vars::ui().show_exception("", &msg, "");
                                    }
                                }
                                this.dialog.hide();
                            }),
                        )
                        .margin_left(10.0);
                    }

                    {
                        let this = this.clone();
                        r.button_image_style(
                            "@editor.worldprocessors",
                            Icon::logic(),
                            style.clone(),
                            Rc::new(move || {
                                this.dialog.hide();
                                this.processors.show();
                            }),
                        )
                        .margin_left(10.0);
                    }

                    r.row();

                    {
                        let this = this.clone();
                        r.button_image_style(
                            "@asset.title",
                            Icon::fileCode(),
                            style.clone(),
                            Rc::new(move || {
                                this.dialog.hide();
                                this.patches.show();
                            }),
                        )
                        .margin_left(10.0)
                        .colspan(2)
                        .width(460.0);
                        r.row();
                    }
                })
                .colspan(2)
                .center();

                name.change();
                description.change();
                author.change();

                t.margin(16.0);
            })
            .grow_x()
            .scroll_x(false);
    }
}

#[allow(dead_code)]
fn _unused(_: &Table) {}
