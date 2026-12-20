// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/LaunchLoadoutDialog.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;

use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::schematic::Schematic;
use crate::gen_::Icon;
use crate::type_::item::Item;
use crate::type_::item_seq::ItemSeq;
use crate::type_::item_stack::ItemStack;
use crate::type_::sector::Sector;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::loadout_dialog::LoadoutDialog;
use crate::ui::dialogs::planet_dialog::PlanetDialog;
use crate::ui::dialogs::schematics_dialog::SchematicsDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::blocks::storage::core_block::CoreBlock;

type Runnable = Rc<dyn Fn()>;

struct State {
    loadout: LoadoutDialog,
    /// total required items
    total: RefCell<ItemSeq>,
    /// currently selected schematic
    selected: RefCell<Option<Rc<Schematic>>>,
    /// validity of loadout items
    valid: Cell<bool>,
    /// last calculated capacity
    last_capacity: Cell<i32>,
}

/// Dialog for selecting loadout at sector launch.
/// `LaunchLoadoutDialog`
pub struct LaunchLoadoutDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

fn get_max() -> bool {
    Core::settings().get_bool_or("maxresources", true)
}

fn set_max(max: bool) {
    Core::settings().put("maxresources", max);
}

impl LaunchLoadoutDialog {
    /// `new LaunchLoadoutDialog()`
    pub fn new() -> LaunchLoadoutDialog {
        LaunchLoadoutDialog {
            dialog: BaseDialog::new("@configure"),
            s: Rc::new(State {
                loadout: LoadoutDialog::new(),
                total: RefCell::new(ItemSeq::new()),
                selected: RefCell::new(None),
                valid: Cell::new(false),
                last_capacity: Cell::new(0),
            }),
        }
    }

    /// `show(CoreBlock core, Sector sector, Sector destination, Runnable confirm)`
    pub fn show(&self, core: &'static CoreBlock, sector: Rc<Sector>, destination: Rc<Sector>, confirm: Runnable) {
        let (dialog, s) = (&self.dialog, &self.s);
        dialog.cont.clear();
        dialog.buttons.clear();

        dialog.buttons.defaults().size_wh(160.0, 64.0);
        {
            let dw = Rc::downgrade(dialog);
            dialog.buttons.button_image("@back", Icon::left(), Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }));
        }

        dialog.add_close_listener();

        let sitems = sector.items();

        // hide nonsensical items
        let mut launch = Vars::universe().get_launch_resources();
        if sector.planet.allow_launch_loadout.get() {
            for item in Vars::content().items() {
                if !item.is_on_planet(Some(sector.planet)) {
                    launch.set(item, 0);
                }
            }
            Vars::universe().update_launch_resources(launch);
        }

        // updates sum requirements
        let update: Runnable = {
            let (s, sector, destination, sitems) = (s.clone(), sector.clone(), destination.clone(), sitems.clone());
            Rc::new(move || {
                let selected = s.selected.borrow().clone().expect("selected");
                let cap = (sector.planet.launch_capacity_multiplier.get() * selected.find_core().item_capacity.get() as f32) as i32;
                s.last_capacity.set(cap);

                // cap resources based on core type
                let schems = selected.requirements();
                let mut resources = Vars::universe().get_launch_resources();
                resources.min(cap);

                let capacity = s.last_capacity.get();

                if !destination.allow_launch_loadout() {
                    resources.clear();
                    if let Some(preset) = destination.preset.get() {
                        let rules = preset.generator().map().rules();
                        for stack in rules.loadout.items.iter() {
                            if stack.item.is_on_planet(Some(sector.planet)) {
                                resources.add_amount(stack.item, stack.amount);
                            }
                        }
                    }
                } else if get_max() {
                    for item in Vars::content().items() {
                        resources.set(item, Mathf::clamp_int(sitems.get(item) - schems.get(item), 0, capacity));
                    }
                }

                Vars::universe().update_launch_resources(resources);

                let mut total = s.total.borrow_mut();
                total.clear();
                selected.requirements().each(|i, a| total.add_amount(i, a));
                Vars::universe().get_launch_resources().each(|i, a| total.add_amount(i, a));
                s.valid.set(sitems.has_seq(&total) || PlanetDialog::debug_select());
            })
        };

        let items = Table::create();

        let rebuild_items: Runnable = {
            let (s, items, sitems, destination) = (s.clone(), items.clone(), sitems.clone(), destination.clone());
            Rc::new(move || {
                let table = &items;
                table.clear_children();
                let mut i = 0;

                let selected = s.selected.borrow().clone().expect("selected");
                let schems = selected.requirements();
                let launches = Vars::universe().get_launch_resources();

                for st in s.total.borrow().iter() {
                    let (as_, al) = (schems.get(st.item), launches.get(st.item));

                    if as_ + al == 0 {
                        continue;
                    }

                    table.image(Some(st.item.ui_icon.borrow().clone().map(|r| Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&r)) as arc_core::scene::style::drawable::DrawableRef).expect("uiIcon"))).left().size(Vars::iconSmall);

                    let amount_str = format!(
                        "{}{}",
                        al + as_,
                        if destination.allow_launch_loadout() { format!("[gray] ({} + {})", al, as_) } else { String::new() }
                    );

                    table
                        .add_str(&if sitems.has_amount(st.item, st.amount) {
                            amount_str
                        } else {
                            format!("[scarlet]{}[lightgray]/{}", sitems.get(st.item).min(st.amount), amount_str)
                        })
                        .pad_left(2.0)
                        .left()
                        .pad_right(4.0);

                    i += 1;
                    if i % 4 == 0 {
                        table.row();
                    }
                }
            })
        };

        if destination.allow_launch_loadout() {
            {
                let (update, rebuild_items) = (update.clone(), rebuild_items.clone());
                dialog
                    .buttons
                    .button_image_style(
                        "@resources.max",
                        Icon::add(),
                        Styles::togglet(),
                        Rc::new(move || {
                            set_max(!get_max());
                            update();
                            rebuild_items();
                        }),
                    )
                    .checked_by(|_| get_max());
            }

            {
                let (s, update, rebuild_items, sitems, sector) = (s.clone(), update.clone(), rebuild_items.clone(), sitems.clone(), sector.clone());
                dialog
                    .buttons
                    .button_image(
                        "@resources",
                        Icon::edit(),
                        Rc::new(move || {
                            let stacks = Vars::universe().get_launch_resources();
                            let out: Rc<RefCell<Vec<ItemStack>>> = Rc::new(RefCell::new(stacks.to_seq().items));

                            let mut real_items = sitems.copy();
                            s.selected.borrow().as_ref().expect("selected").requirements().each(|i, a| real_items.remove_amount(i, a));

                            let (out_reset, out_hide, update2, rebuild2) = (out.clone(), out.clone(), update.clone(), rebuild_items.clone());
                            let planet = sector.planet;
                            let _ = &real_items;
                            s.loadout.show_total(
                                s.last_capacity.get(),
                                Some(real_items),
                                out,
                                Rc::new(move |i: &'static Item| i.unlocked() && i.is_on_planet(Some(planet))),
                                Rc::new(move || out_reset.borrow_mut().clear()),
                                Rc::new(|| {}),
                                Rc::new(move || {
                                    let seq = ItemSeq::from_stacks(&arc_core::struct_::seq::Seq::with(out_hide.borrow().clone()));
                                    Vars::universe().update_launch_resources(seq);
                                    update2();
                                    rebuild2();
                                }),
                            );
                        }),
                    )
                    .disabled_by(|_| get_max());
            }
        }

        let rows = Core::graphics().is_portrait() && Vars::mobile();

        if rows {
            dialog.buttons.row();
        }

        let cell = {
            let (s2, confirm, dw) = (s.clone(), confirm.clone(), Rc::downgrade(dialog));
            let s3 = s.clone();
            dialog
                .buttons
                .button_image(
                    "@launch.text",
                    Icon::ok(),
                    Rc::new(move || {
                        Vars::universe().update_loadout_schem(core, s2.selected.borrow().clone().expect("selected"));
                        confirm();
                        if let Some(d) = dw.upgrade() {
                            d.hide();
                        }
                    }),
                )
                .disabled_by(move |_| !s3.valid.get())
        };

        if rows {
            cell.colspan(2).size_wh(160.0 + 160.0 + 4.0, 64.0);
        }

        let cols = ((Core::graphics().get_width() as f32 / Scl::scl(230.0)) as i32).max(1);
        let group = ButtonGroup::<Button>::new();
        *s.selected.borrow_mut() = Vars::universe().get_loadout(core).or_else(|| Vars::schematics().get_loadouts(crate::content::blocks::Blocks::core_shard()).first().cloned());

        dialog.cont.add_str(&Core::bundle().format("launch.from", &[sector.name().into()])).row();

        if destination.allow_launch_schematics() {
            let (s2, update2, rebuild2, sector2, destination2) = (s.clone(), update.clone(), rebuild_items.clone(), sector.clone(), destination.clone());
            dialog
                .cont
                .pane_cons(move |t| {
                    let i = Rc::new(Cell::new(0));

                    let handler = {
                        let (t, s2, update2, rebuild2, sector2, group, i) = (t.clone(), s2.clone(), update2.clone(), rebuild2.clone(), sector2.clone(), group.clone(), i.clone());
                        move |sc: &Rc<Schematic>| {
                            if sc.tiles.iter().any(|tile| !tile.block.supports_env(sector2.planet.default_env.get()) ||
                                // make sure block can be built here.
                                !tile.block.is_on_planet(Some(sector2.planet)))
                            {
                                return;
                            }

                            let (s3, u3, r3, sc2) = (s2.clone(), update2.clone(), rebuild2.clone(), sc.clone());
                            let checked = s2.selected.borrow().as_ref().is_some_and(|x| Rc::ptr_eq(x, sc));
                            let img = SchematicsDialog::schematic_image(sc, None);
                            let b = t.button_cons_style(
                                move |b| {
                                    b.add(img.clone());
                                },
                                Rc::new(Styles::togglet().button.clone()),
                                Rc::new(move || {
                                    *s3.selected.borrow_mut() = Some(sc2.clone());
                                    u3();
                                    r3();
                                }),
                            );
                            b.group(&group).pad(4.0).size(200.0);
                            if checked {
                                b.get().set_checked(true);
                            }

                            i.set(i.get() + 1);
                            if i.get() % cols == 0 {
                                t.row();
                            }
                        }
                    };

                    let schematics = Vars::schematics();
                    if destination2.allow_launch_schematics() || schematics.get_default_loadout(core).is_none() {
                        for (key, value) in schematics.loadouts_entries() {
                            if key.size.get() <= core.size.get() {
                                for sc in value {
                                    handler(&sc);
                                }
                            }
                        }
                    } else {
                        // only allow launching with the standard loadout schematic
                        handler(&schematics.get_default_loadout(core).unwrap());
                    }
                })
                .grow_x()
                .scroll_x(false);

            dialog.cont.row();

            {
                let s2 = s.clone();
                dialog.cont.label(Rc::new(move || Core::bundle().format("launch.capacity", &[s2.last_capacity.get().into()]))).row();
            }
            dialog.cont.row();
        } else if let Some(desc) = destination.preset.get().and_then(|p| p.description.borrow().clone()) {
            dialog
                .cont
                .pane_cons(move |p| {
                    p.add_str(&desc).grow().wrap().label_align(Align::center);
                })
                .pad(10.0)
                .grow()
                .row();
        }

        dialog.cont.pane_cons({
            let items = items.clone();
            move |t| {
                t.add(items.clone());
            }
        });
        dialog.cont.row();
        {
            let s2 = s.clone();
            dialog.cont.add_str("@sector.missingresources").visible_by(Rc::new(move || !s2.valid.get()));
        }

        update();
        rebuild_items();

        dialog.show();
    }
}

impl Default for LaunchLoadoutDialog {
    fn default() -> Self {
        Self::new()
    }
}
