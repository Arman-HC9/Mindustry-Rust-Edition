// port of: Mindustry-160.8/core/src/mindustry/maps/filters/FilterOption.java

//! Port notes: the abstract class and its three nested classes are one enum; the getters and setters close over the
//! filter (`Rc`).

use std::rc::Rc;

use arc_core::scene::ui::layout::table::Table;

use arc_core::core::Core;

use crate::content::blocks::Blocks;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::blocks::environment::overlay_floor::OverlayFloor;

/// `Boolf<Block>`
pub type BlockFilter = fn(&'static dyn BlockT) -> bool;

fn is<T: 'static>(b: &'static dyn BlockT) -> bool {
    (b as &dyn crate::ctype::content::ContentT).find_class::<T>().is_some()
}

fn found(b: &'static dyn BlockT) -> bool {
    !Vars::headless() && b.full_icon.borrow().as_ref().is_some_and(|r| Core::atlas().is_found(r))
}

fn is_air(b: &'static dyn BlockT) -> bool {
    std::ptr::addr_eq(b as *const dyn BlockT, Blocks::air() as *const dyn BlockT)
}

/// `floorsOnly`
pub fn floors_only(b: &'static dyn BlockT) -> bool {
    (is::<Floor>(b) && !is::<OverlayFloor>(b)) && found(b)
}

/// `wallsOnly`
pub fn walls_only(b: &'static dyn BlockT) -> bool {
    (!b.synthetic() && !is::<Floor>(b)) && found(b) && b.in_editor.get()
}

/// `floorsOptional`
pub fn floors_optional(b: &'static dyn BlockT) -> bool {
    is_air(b) || ((is::<Floor>(b) && !is::<OverlayFloor>(b)) && found(b))
}

/// `wallsOptional`
pub fn walls_optional(b: &'static dyn BlockT) -> bool {
    (is_air(b) || ((!b.synthetic() && !is::<Floor>(b)) && found(b))) && b.in_editor.get()
}

/// `wallsOresOptional`
pub fn walls_ores_optional(b: &'static dyn BlockT) -> bool {
    is_air(b) || (((!b.synthetic() && !is::<Floor>(b)) || is::<OverlayFloor>(b)) && found(b)) && b.in_editor.get()
}

/// `oresOnly`
pub fn ores_only(b: &'static dyn BlockT) -> bool {
    is::<OverlayFloor>(b) && found(b)
}

/// `oresFloorsOptional`
pub fn ores_floors_optional(b: &'static dyn BlockT) -> bool {
    is::<Floor>(b) && found(b)
}

/// `anyOptional`
pub fn any_optional(b: &'static dyn BlockT) -> bool {
    (floors_only(b) || walls_only(b) || ores_only(b) || is_air(b)) && b.in_editor.get()
}

/// The kind of a `FilterOption`.
pub enum FilterOptionKind {
    /// `SliderOption`
    Slider { name: String, getter: Rc<dyn Fn() -> f32>, setter: Rc<dyn Fn(f32)>, min: f32, max: f32, step: f32, display: bool },
    /// `BlockOption`
    Block { name: String, supplier: Rc<dyn Fn() -> &'static dyn BlockT>, consumer: Rc<dyn Fn(&'static dyn BlockT)>, filter: BlockFilter },
    /// `ToggleOption`
    Toggle { name: String, getter: Rc<dyn Fn() -> bool>, setter: Rc<dyn Fn(bool)> },
    /// `new FilterOption(){ build(Table table){ … } }`
    Custom { build: Rc<dyn Fn(&Rc<Table>)> },
}

/// `FilterOption`
pub struct FilterOption {
    pub kind: FilterOptionKind,
    /// `changed`
    pub changed: Rc<dyn Fn()>,
}

impl FilterOption {
    fn of(kind: FilterOptionKind) -> FilterOption {
        FilterOption { kind, changed: Rc::new(|| {}) }
    }

    /// `SliderOption(String name, Floatp getter, Floatc setter, float min, float max)`
    pub fn slider(name: &str, getter: impl Fn() -> f32 + 'static, setter: impl Fn(f32) + 'static, min: f32, max: f32) -> FilterOption {
        Self::slider_step(name, getter, setter, min, max, 0.00001)
    }

    /// `SliderOption(String name, Floatp getter, Floatc setter, float min, float max, float step)`
    pub fn slider_step(name: &str, getter: impl Fn() -> f32 + 'static, setter: impl Fn(f32) + 'static, min: f32, max: f32, step: f32) -> FilterOption {
        Self::of(FilterOptionKind::Slider { name: name.into(), getter: Rc::new(getter), setter: Rc::new(setter), min, max, step, display: true })
    }

    /// `SliderOption.display()`
    pub fn display(mut self) -> FilterOption {
        if let FilterOptionKind::Slider { display, .. } = &mut self.kind {
            *display = true;
        }
        self
    }

    /// `BlockOption(String name, Prov<Block> supplier, Cons<Block> consumer, Boolf<Block> filter)`
    pub fn block(name: &str, supplier: impl (Fn() -> &'static dyn BlockT) + 'static, consumer: impl Fn(&'static dyn BlockT) + 'static, filter: BlockFilter) -> FilterOption {
        Self::of(FilterOptionKind::Block { name: name.into(), supplier: Rc::new(supplier), consumer: Rc::new(consumer), filter })
    }

    /// `ToggleOption(String name, Boolp getter, Boolc setter)`
    pub fn toggle(name: &str, getter: impl Fn() -> bool + 'static, setter: impl Fn(bool) + 'static) -> FilterOption {
        Self::of(FilterOptionKind::Toggle { name: name.into(), getter: Rc::new(getter), setter: Rc::new(setter) })
    }

    /// `new FilterOption(){ build(Table table){ … } }`
    pub fn custom(build: impl Fn(&Rc<Table>) + 'static) -> FilterOption {
        Self::of(FilterOptionKind::Custom { build: Rc::new(build) })
    }
}

impl FilterOption {
    /// `build(Table table)`
    pub fn build(&self, table: &Rc<Table>) {
        use arc_core::input::key_code::KeyCode;
        use arc_core::scene::element::ElementExt;
        use arc_core::scene::event::touchable::Touchable;
        use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
        use arc_core::scene::ui::label::Label;
        use arc_core::scene::ui::slider::Slider;
        use arc_core::util::align::Align;
        use arc_core::util::strings::Strings;

        use crate::gen_::Icon;
        use crate::ui::dialogs::base_dialog::BaseDialog;
        use crate::ui::styles::Styles;

        match &self.kind {
            FilterOptionKind::Custom { build } => build(table),
            FilterOptionKind::Slider { name, getter, setter, min, max, step, display } => {
                let base: arc_core::scene::element::ElementRef = if !*display {
                    let l = Label::new(&format!("@filter.option.{name}"));
                    l.set_wrap(true);
                    l.set_style(Styles::outline_label());
                    l
                } else {
                    let t = Table::create();
                    t.margin_left(11.0).margin_right(11.0);
                    t.add_str(&format!("@filter.option.{name}")).grow_x().wrap().style(Some(&*Styles::outline_label()));
                    let g = getter.clone();
                    t.label(Rc::new(move || Strings::auto_fixed(g(), 2))).style(Some(&*Styles::outline_label())).right().label_align(Align::right).pad_left(6.0);
                    t
                };
                base.set_touchable(Touchable::disabled);

                let slider = Slider::new(*min, *max, *step, false);
                let s2 = setter.clone();
                slider.moved(Rc::new(move |v| s2(v)));
                slider.set_value(getter());
                let changed = self.changed.clone();
                if Vars::update_editor_on_change() {
                    slider.changed(Rc::new(move || changed()));
                } else {
                    slider.released(Rc::new(move || changed()));
                }

                table.stack(vec![slider as _, base]).colspan(2).pad(3.0).grow_x().row();
            }
            FilterOptionKind::Block { name, supplier, consumer, filter } => {
                let sup = supplier.clone();
                let sup2 = supplier.clone();
                let filter: BlockFilter = *filter;
                let consumer_btn = consumer.clone();
                let (name2, consumer, changed) = (name.clone(), consumer.clone(), self.changed.clone());
                let button = table
                    .button_cons(
                        move |b| {
                            let icon = sup().ui_icon.borrow().clone().unwrap_or_default();
                            b.image_region(&icon).update(move |i| {
                                let r = if is_air(sup2()) { Icon::none().as_texture_region_drawable().and_then(|d| d.get_region()) } else { sup2().ui_icon.borrow().clone() };
                                if let Some(r) = r {
                                    i.set_drawable(Some(Rc::new(TextureRegionDrawable::new_region(&r))));
                                }
                            }).size(Vars::iconSmall);
                        },
                        Rc::new(move || {
                            let dialog = BaseDialog::new(&format!("@filter.option.{name2}"));
                            let (d2, consumer, changed) = (dialog.clone(), consumer.clone(), changed.clone());
                            dialog
                                .cont
                                .pane_cons(move |t| {
                                    let mut i = 0;
                                    for block in Vars::content().blocks() {
                                        if !filter(block) {
                                            continue;
                                        }

                                        let region = if is_air(block) { Icon::none().as_texture_region_drawable().and_then(|d| d.get_region()) } else { block.ui_icon.borrow().clone() };
                                        let (c2, d3, ch2) = (consumer.clone(), d2.clone(), changed.clone());
                                        let img = t.image_region(&region.unwrap_or_default()).size(Vars::iconMed).pad(3.0);
                                        img.tooltip(&if is_air(block) { "@none".to_string() } else { block.localized_name.borrow().clone() });
                                        img.get().clicked(Rc::new(move || {
                                            c2(block);
                                            d3.hide();
                                            ch2();
                                        }));
                                        i += 1;
                                        if i % 10 == 0 {
                                            t.row();
                                        }
                                    }
                                    d2.dialog.set_fill_parent(i > 100);
                                })
                                .scroll_x(false);

                            dialog.add_close_button();
                            dialog.show();
                        }),
                    )
                    .pad(4.0)
                    .margin(12.0)
                    .get();

                {
                    let supplier = supplier.clone();
                    button.clicked_button(
                        KeyCode::mouseMiddle,
                        Rc::new(move || {
                            Core::app().set_clipboard_text(&supplier().name);
                            Vars::ui().show_info_fade("@copied");
                        }),
                    );
                }

                {
                    let (consumer, changed) = (consumer_btn, self.changed.clone());
                    button.clicked_button(
                        KeyCode::mouseRight,
                        Rc::new(move || {
                            let clip = Core::app().get_clipboard_text().unwrap_or_default();
                            if let Some(b) = Vars::content().block_by_name(&clip) {
                                if filter(b) {
                                    consumer(b);
                                    changed();
                                }
                            }
                        }),
                    );
                }

                table.add_str(&format!("@filter.option.{name}"));
            }
            FilterOptionKind::Toggle { name, getter, setter } => {
                table.row();
                let s2 = setter.clone();
                let check = table.check(&format!("@filter.option.{name}"), Some(Rc::new(move |b| s2(b)))).grow_x().pad_bottom(5.0).pad_top(5.0).center().get();
                check.set_checked(getter());
                let changed = self.changed.clone();
                check.changed(Rc::new(move || changed()));
            }
        }
    }
}
