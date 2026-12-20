// port of: Mindustry-160.8/core/src/mindustry/editor/MapProcessorsDialog.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::scene::element::ElementExt;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::TextField;
use arc_core::util::align::Align;

use crate::content::blocks::Blocks;
use crate::game::team::Team;
use crate::gen_::{Buildingc, Icon};
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::icon_select_dialog::IconSelectDialog;
use crate::ui::fonts::Fonts;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::blocks::environment::static_wall::StaticWall;
use crate::world::blocks::logic::logic_block::{LogicBlock, LogicBuild};

struct State {
    icon_select: IconSelectDialog,
    search: RefCell<Option<Rc<TextField>>>,
    processors: RefCell<Vec<Rc<dyn Buildingc>>>,
    list: RefCell<Option<Rc<Table>>>,
    dialog: RefCell<std::rc::Weak<BaseDialog>>,
}

/// `MapProcessorsDialog`
pub struct MapProcessorsDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl MapProcessorsDialog {
    /// `new MapProcessorsDialog()`
    pub fn new() -> Rc<MapProcessorsDialog> {
        let dialog = BaseDialog::new("@editor.worldprocessors");
        let s = Rc::new(State {
            icon_select: IconSelectDialog::new_allow_locked(true),
            search: RefCell::new(None),
            processors: RefCell::new(Vec::new()),
            list: RefCell::new(None),
            dialog: RefCell::new(Rc::downgrade(&dialog)),
        });

        {
            let s2 = s.clone();
            dialog.shown(Rc::new(move || Self::setup(&s2)));
        }

        dialog.add_close_button();
        {
            let s2 = s.clone();
            dialog.buttons.button_image(
                "@add",
                Icon::add(),
                Rc::new(move || {
                    let mut found_any = false;

                    let world = Vars::world();
                    'outer: for y in 0..world.height() {
                        for x in 0..world.width() {
                            let tile = world.raw_tile(x, y);
                            if !tile.synthetic() {
                                found_any = true;
                                tile.set_net(Blocks::world_processor(), Team::sharded(), 0);
                                if Vars::ui().editor.borrow().as_ref().is_some_and(|e| e.is_shown()) {
                                    Vars::editor().renderer.update_static(x, y);
                                }
                                break 'outer;
                            }
                        }
                    }

                    if !found_any {
                        Vars::ui().show_error_message("@editor.worldprocessors.nospace");
                    } else {
                        Self::setup(&s2);
                    }
                }),
            )
            .size_wh(210.0, 64.0);
        }

        dialog.cont.top();
        dialog.dialog.get_cell(&*dialog.cont).map(|c| arc_core::scene::ui::layout::cell::Cell::<Table>::from_data(c).grow());

        {
            let s2 = s.clone();
            dialog
                .cont
                .table_cons(move |st| {
                    st.image(Some(Icon::zoom())).pad_right(8.0);
                    let s3 = s2.clone();
                    let f = st.field(None, Some(Rc::new(move |_text: String| Self::rebuild(&s3)))).grow_x().get();
                    f.set_message_text(Some("@players.search"));
                    *s2.search.borrow_mut() = Some(f);
                })
                .width(440.0)
                .fill_x()
                .pad_bottom(4.0)
                .row();
        }

        {
            let s2 = s.clone();
            dialog.cont.pane_cons(move |t| *s2.list.borrow_mut() = Some(t.clone()));
        }

        Rc::new(MapProcessorsDialog { dialog, s })
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `hide()`
    pub fn hide(&self) {
        self.dialog.hide();
    }

    /// `rebuild()`
    fn rebuild(s: &Rc<State>) {
        let Some(list) = s.list.borrow().clone() else { return };
        list.clear_children();

        if s.processors.borrow().is_empty() {
            list.add_str("@editor.worldprocessors.none");
            return;
        }

        let t = list;
        let text = s.search.borrow().as_ref().map(|f| f.get_text().to_lowercase()).unwrap_or_default();

        t.defaults().pad(4.0);
        let h = 50.0;
        let processors = s.processors.borrow().clone();
        for build in processors {
            let Some(log) = build.find_class::<LogicBuild>() else { continue };
            let tag = log.tag.borrow().clone();
            if !(text.is_empty() || tag.as_ref().is_some_and(|t| t.to_lowercase().contains(&text))) {
                continue;
            }

            let icon_tag = log.icon_tag.get();
            let icon: arc_core::scene::style::drawable::DrawableRef = if icon_tag == 0 {
                Styles::none()
            } else {
                Rc::new(TextureRegionDrawable::new_region(&Fonts::get_large_icon(&Fonts::unicode_to_name(icon_tag as i32).unwrap_or_default())))
            };
            {
                let (s2, b2) = (s.clone(), build.clone());
                t.button_icon_style_size(
                    Some(icon),
                    Styles::gray_squarei(),
                    Vars::iconMed,
                    Rc::new(move || {
                        let (s3, b3) = (s2.clone(), b2.clone());
                        s2.icon_select.show(Rc::new(move |ic| {
                            if let Some(l) = b3.find_class::<LogicBuild>() {
                                l.icon_tag.set(ic as u16);
                            }
                            Self::rebuild(&s3);
                        }));
                    }),
                )
                .size(h);
            }

            {
                let b2 = build.clone();
                let tile = build.tile();
                let label = format!("{}[lightgray][[{}, {}]", match &tag { None => "<no name>\n".to_string(), Some(t) => format!("[accent]{t}\n") }, tile.x.get(), tile.y.get());
                let b = t
                    .button_style(
                        &label,
                        Styles::grayt(),
                        Some(Rc::new(move || {
                            // TODO: bug: if you edit name inside of the edit dialog, it won't show up in the list properly
                            if let Some(l) = b2.find_class::<LogicBuild>() {
                                l.show_edit_dialog(true);
                            }
                        })),
                    )
                    .size_wh(if Vars::mobile() { 390.0 } else { 450.0 }, h)
                    .margin(10.0)
                    .get();
                b.get_label().set_alignment2(Align::left, Align::left);
            }

            {
                let (s2, b2) = (s.clone(), build.clone());
                let cur = tag.clone().unwrap_or_default();
                t.button_icon_style_size(
                    Some(Icon::pencil()),
                    Styles::gray_squarei(),
                    Vars::iconMed,
                    Rc::new(move || {
                        let (s3, b3) = (s2.clone(), b2.clone());
                        Vars::ui().show_text_input_full(
                            "",
                            "@editor.name",
                            LogicBlock::maxNameLength,
                            &cur,
                            false,
                            true,
                            Rc::new(move |tag: String| {
                                // bypass configuration and set it directly in case privileged checks mess things up
                                if let Some(l) = b3.find_class::<LogicBuild>() {
                                    *l.tag.borrow_mut() = Some(tag);
                                }
                                Self::setup(&s3);
                            }),
                            Rc::new(|| {}),
                        );
                    }),
                )
                .size(h);
            }

            if Vars::state().is_game() && Vars::state().is_editor() {
                let (d, b2) = (s.dialog.borrow().upgrade(), build.clone());
                t.button_icon_style_size(
                    Some(Icon::eyeSmall()),
                    Styles::gray_squarei(),
                    Vars::iconMed,
                    Rc::new(move || {
                        if let Some(d) = &d {
                            d.hide();
                        }
                        let input = Vars::control().input();
                        crate::ui::fragments::block_config_fragment::BlockConfigFragment::show_config(&input.config, b2.clone());
                        let tile = b2.tile();
                        input.pan_camera(&arc_core::math::geom::vec2::Vec2::new(b2.x(), b2.y()));
                        let _ = tile;
                    }),
                )
                .size(h);
            }

            {
                let (s2, b2) = (s.clone(), build.clone());
                t.button_icon_style_size(
                    Some(Icon::trash()),
                    Styles::gray_squarei(),
                    Vars::iconMed,
                    Rc::new(move || {
                        let (s3, b3) = (s2.clone(), b2.clone());
                        Vars::ui().show_confirm_text(
                            "@editor.worldprocessors.delete.confirm",
                            Rc::new(move || {
                                let tile = b3.tile();
                                let mut surrounded = true;
                                for i in 0..4 {
                                    let other = tile.nearby_rot(i);
                                    if let Some(o) = other {
                                        if !(o.block().privileged.get() || o.block().is_static()) {
                                            surrounded = false;
                                            break;
                                        }
                                    }
                                }
                                if surrounded {
                                    let wall = tile.floor().wall.get();
                                    match wall {
                                        Some(w) if (w as &dyn crate::ctype::content::ContentT).find_class::<StaticWall>().is_some() => tile.set_net_block(w),
                                        _ => tile.set_net_block(Blocks::stone_wall()),
                                    }
                                } else {
                                    tile.set_net_block(Blocks::air());
                                }
                                s3.processors.borrow_mut().retain(|p| !Rc::ptr_eq(p, &b3));
                                Self::rebuild(&s3);
                            }),
                        );
                    }),
                )
                .size(h);
            }

            t.row();
        }
    }

    /// `setup()`
    fn setup(s: &Rc<State>) {
        s.processors.borrow_mut().clear();

        // scan the entire world for processors (Groups.build can be empty, indexer is probably inaccurate)
        Vars::world().tiles().each_tile(|t| {
            if t.is_center() && std::ptr::addr_eq(t.block() as *const _, Blocks::world_processor() as *const _) {
                if let Some(b) = t.build() {
                    s.processors.borrow_mut().push(b);
                }
            }
        });

        Self::rebuild(s);
    }
}
