// port of: Mindustry-160.8/core/src/mindustry/editor/MapGenerateDialog.java

// Port notes: the content belongs to the main thread, so the preview is generated there, a few columns at each frame (Java submits it to `mainExecutor` and posts
// the result back: same pixels, no race).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{new_element, same, Element, ElementExt, ElementVt};
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::input_listener::InputListener;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;
use arc_core::util::time::Time;

use crate::editor::map_editor::MapEditor;
use crate::game::team::Team;
use crate::gen_::{Icon, PackTile, Tex};
use crate::graphics::pal::Pal;
use crate::io::map_io::MapIO;
use crate::maps::filters::generate_filter::{GenerateFilterT, GenerateInput};
use crate::maps::filters::mirror_filter::MirrorFilter;
use crate::maps::maps::Maps;
use crate::ui::border_image::BorderImage;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::cached_tile::CachedTile;
use crate::world::tile::Tile;

type Filters = Rc<RefCell<Vec<Rc<dyn GenerateFilterT>>>>;

/// `new BorderImage(texture){ draw(){ super.draw(); for(filter) filter.draw(this); } }`
struct PreviewImage {
    border: BorderImage,
    filters: Filters,
}

impl PreviewImage {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.editor.MapGenerateDialog$1", draw: Self::draw, ..BorderImage::VT };

    fn new(texture: &Rc<Texture>, filters: Filters) -> Rc<PreviewImage> {
        let _ = texture;
        let b = new_element(PreviewImage { border: BorderImage::new_part(), filters });
        let mut region = arc_core::graphics::g2d::texture_region::TextureRegion::default();
        region.set_texture(texture);
        Image::init(&*b, Some(Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&region))), Scaling::stretch, Align::center);
        b.border.image.set_scaling(Scaling::fit);
        b.border.thickness.set(4.0);
        b
    }

    fn draw(this: &dyn Element) {
        BorderImage::draw(this);
        let s = this.find_class::<PreviewImage>().expect("PreviewImage");
        let filters = s.filters.borrow().clone();
        for filter in filters {
            filter.draw(this);
        }
    }
}

arc_core::impl_element!(PreviewImage, border, PreviewImage::VT);

/// The preview being made: the filters, the one that works (0: reads the editor, after the last one: writes the picture) and its next column.
struct Job {
    copy: Vec<Rc<dyn GenerateFilterT>>,
    stage: usize,
    px: i32,
}

struct State {
    applied: bool,

    pixmap: RefCell<Option<Pixmap>>,
    texture: RefCell<Option<Rc<Texture>>>,
    input: RefCell<GenerateInput>,
    filters: Filters,
    scaling: i32,
    filter_table: RefCell<Option<Rc<Table>>>,
    preview: RefCell<Option<Rc<PreviewImage>>>,

    generating: Cell<bool>,
    update_queued: Cell<bool>,
    result: RefCell<Option<Job>>,
    dragging: RefCell<Option<Rc<dyn GenerateFilterT>>>,
    drag_rect: RefCell<Rect>,
    last_drag: Cell<i64>,

    buffer1: RefCell<Vec<i64>>,
    buffer2: RefCell<Vec<i64>>,
    applier: RefCell<Option<Rc<dyn Fn(&Vec<Rc<dyn GenerateFilterT>>)>>>,
    ctile: Rc<Tile>,
}

/// `MapGenerateDialog`
pub struct MapGenerateDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl MapGenerateDialog {
    /// `new MapGenerateDialog(boolean applied)`: @param applied whether or not to use the applied in-game mode.
    pub fn new(applied: bool) -> Rc<MapGenerateDialog> {
        let dialog = BaseDialog::new("@editor.generate");
        let s = Rc::new(State {
            applied,
            pixmap: RefCell::new(None),
            texture: RefCell::new(None),
            input: RefCell::new(GenerateInput::new()),
            filters: Rc::new(RefCell::new(Vec::new())),
            scaling: if Vars::mobile() { 3 } else { 1 },
            filter_table: RefCell::new(None),
            preview: RefCell::new(None),
            generating: Cell::new(false),
            update_queued: Cell::new(false),
            result: RefCell::new(None),
            dragging: RefCell::new(None),
            drag_rect: RefCell::new(Rect::default()),
            last_drag: Cell::new(0),
            buffer1: RefCell::new(Vec::new()),
            buffer2: RefCell::new(Vec::new()),
            applier: RefCell::new(None),
            // nothing: changeBuild does nothing, setBlock only stores the block
            ctile: CachedTile::new_with_set_block(Some(Rc::new(|t: &Rc<Tile>, b| t.block.set(b)))),
        });
        let this = Rc::new(MapGenerateDialog { dialog: dialog.clone(), s: s.clone() });
        GENERATING.with_borrow_mut(|g| g.push((Rc::downgrade(&dialog), Rc::downgrade(&s))));

        {
            let (d, s2) = (dialog.clone(), s.clone());
            dialog.shown(Rc::new(move || Self::setup(&d, &s2)));
        }
        dialog.add_close_listener();

        let style = Styles::flatt();

        dialog.buttons.defaults().size_wh(180.0, 64.0).pad(2.0);
        {
            let d = dialog.clone();
            dialog.buttons.button_image("@back", Icon::left(), Rc::new(move || d.hide()));
        }

        if applied {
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

        {
            let s2 = s.clone();
            dialog.buttons.button_image(
                "@editor.randomize",
                Icon::refresh(),
                Rc::new(move || {
                    for filter in s2.filters.borrow().iter() {
                        filter.randomize();
                    }
                    Self::update(&s2);
                }),
            );
        }

        {
            let s2 = s.clone();
            let style = style.clone();
            dialog.buttons.button_image(
                "@edit",
                Icon::edit(),
                Rc::new(move || {
                    let dlg = BaseDialog::new("@editor.export");
                    let (s3, d3, style) = (s2.clone(), dlg.clone(), style.clone());
                    dlg.cont.pane_cons(move |p| {
                        p.margin(10.0);
                        let (s4, d4, style) = (s3.clone(), d3.clone(), style.clone());
                        p.table_background_cons(Some(Tex::button()), move |in_| {
                            in_.defaults().size_wh(280.0, 60.0).left();

                            {
                                let (s5, d5) = (s4.clone(), d4.clone());
                                in_.button_image_style(
                                    "@copy.clipboard",
                                    Icon::copy(),
                                    style.clone(),
                                    Rc::new(move || {
                                        d5.hide();
                                        Core::app().set_clipboard_text(&crate::io::json_io::JsonIO::write_filters(&s5.filters.borrow()));
                                    }),
                                )
                                .margin_left(12.0)
                                .row();
                            }
                            {
                                let (s5, d5) = (s4.clone(), d4.clone());
                                in_.button_image_style(
                                    "@load.clipboard",
                                    Icon::download(),
                                    style.clone(),
                                    Rc::new(move || {
                                        d5.hide();
                                        let text = Core::app().get_clipboard_text().unwrap_or_default();
                                        match arc_core::rt::throwable::try_catch(|| crate::io::json_io::JsonIO::read_filters(&text)) {
                                            Ok(filters) => {
                                                *s5.filters.borrow_mut() = filters;
                                                Self::rebuild_filters(&s5);
                                                Self::update(&s5);
                                            }
                                            Err(e) => Vars::ui().show_exception("", e),
                                        }
                                    }),
                                )
                                .margin_left(12.0)
                                .disabled_by(|_| Core::app().get_clipboard_text().is_none())
                                .row();
                            }
                            {
                                let (s5, d5) = (s4.clone(), d4.clone());
                                in_.button_image_style(
                                    "@clear",
                                    Icon::none(),
                                    style.clone(),
                                    Rc::new(move || {
                                        d5.hide();
                                        s5.filters.borrow_mut().clear();
                                        Self::rebuild_filters(&s5);
                                        Self::update(&s5);
                                    }),
                                )
                                .margin_left(12.0)
                                .row();
                            }
                            if !s4.applied {
                                let (s5, d5) = (s4.clone(), d4.clone());
                                in_.button_image_style(
                                    "@settings.reset",
                                    Icon::refresh(),
                                    style.clone(),
                                    Rc::new(move || {
                                        d5.hide();
                                        *s5.filters.borrow_mut() = Vars::maps().read_filters(Some(""));
                                        Self::rebuild_filters(&s5);
                                        Self::update(&s5);
                                    }),
                                )
                                .margin_left(12.0)
                                .row();
                            }
                        });
                    });

                    dlg.add_close_button();
                    dlg.show();
                }),
            );
        }

        {
            let s2 = s.clone();
            dialog.buttons.button_image("@add", Icon::add(), Rc::new(move || Self::show_add(&s2)));
        }

        if !applied {
            let s2 = s.clone();
            dialog.hidden(Rc::new(move || Self::apply(&s2)));
        }

        {
            let s2 = s.clone();
            BaseDialog::on_resize(&dialog.dialog.self_ref(), Rc::new(move || Self::rebuild_filters(&s2)));
        }

        this
    }

    /// `show(Seq<GenerateFilter> filters, Cons<Seq<GenerateFilter>> applier)`
    pub fn show_with(&self, filters: Vec<Rc<dyn GenerateFilterT>>, applier: Rc<dyn Fn(&Vec<Rc<dyn GenerateFilterT>>)>) {
        *self.s.filters.borrow_mut() = filters;
        *self.s.applier.borrow_mut() = Some(applier);
        self.dialog.show();
    }

    /// `show(Cons<Seq<GenerateFilter>> applier)`
    pub fn show(&self, applier: Rc<dyn Fn(&Vec<Rc<dyn GenerateFilterT>>)>) {
        let filters = self.s.filters.borrow().clone();
        self.show_with(filters, applier);
    }

    /// Applies the specified filters to the editor.
    /// `applyToEditor(Seq<GenerateFilter> filters)`
    pub fn apply_to_editor(&self, filters: &[Rc<dyn GenerateFilterT>]) {
        let s = &self.s;
        let editor = Vars::editor();
        // writeback buffer
        let n = (editor.width() * editor.height()) as usize;
        let mut write_tiles = vec![0i64; n];
        let mut write_data = vec![0i64; n];
        let world_width = Vars::world().width();

        for filter in filters {
            {
                let mut input = s.input.borrow_mut();
                input.begin(editor.width(), editor.height(), Rc::new(|x, y| Vars::editor().tile(x, y)));

                // write to buffer
                for x in 0..editor.width() {
                    for y in 0..editor.height() {
                        input.set_tile(&editor.tile(x, y));
                        filter.apply_input(&mut input);
                        write_tiles[(x + y * world_width) as usize] = PackTile::get(input.block.id.get(), input.floor.id.get(), input.overlay.id.get());
                        write_data[(x + y * world_width) as usize] = input.packed_data;
                    }
                }
            }

            let (wt, wd) = (&write_tiles, &write_data);
            editor.load(|| {
                // read from buffer back into tiles
                for i in 0..(editor.width() * editor.height()) {
                    let tile = Vars::world().tiles().geti(i).expect("tile");
                    let write = wt[i as usize];

                    let content = Vars::content();
                    let block = content.block(PackTile::block(write) as i32);
                    let floor = content.block(PackTile::floor(write) as i32);
                    let overlay = content.block(PackTile::overlay(write) as i32);

                    // don't mess up synthetic stuff.
                    if !tile.synthetic() && !block.synthetic() {
                        tile.set_block(block);
                    }

                    tile.set_packed_data(wd[i as usize]);

                    tile.set_floor(floor);
                    tile.set_overlay(overlay);
                }
            });
        }

        // reset undo stack as generation... messes things up
        editor.renderer.recache();
        editor.clear_op();
    }

    /// `hit(float x, float y)`
    fn hit(s: &Rc<State>, x: f32, y: f32) -> Option<Rc<dyn GenerateFilterT>> {
        let preview = s.preview.borrow().clone()?;
        let mut dr = s.drag_rect.borrow_mut();
        MirrorFilter::get_draw_rect(Some(&*preview), &mut dr);
        if dr.width <= 0.0 || dr.height <= 0.0 {
            return None;
        }

        let mut out: Option<Rc<dyn GenerateFilterT>> = None;
        let mut dst = f32::MAX;
        let pad = Scl::scl(16.0);
        let mut amount = 0;

        // pick the closest mirror line to the cursor
        for filter in s.filters.borrow().iter() {
            if let Some(mirror) = filter.as_any().downcast_ref::<MirrorFilter>() {
                let px = dr.x + Mathf::clamp(mirror.axis_x.get(), 0.0, 1.0) * dr.width;
                let py = dr.y + Mathf::clamp(mirror.axis_y.get(), 0.0, 1.0) * dr.height;

                let mut axis = Vec2::new(0.0, 0.0);
                axis.trns_exact(mirror.angle.get() as f32 - 90.0, 1.0);
                let ndst = ((x - px) * axis.y - (y - py) * axis.x).abs();
                if ndst < dst {
                    dst = ndst;
                    out = Some(filter.clone());
                }
                amount += 1;
            }
        }

        if out.is_some() && dst <= pad {
            return out;
        }
        if amount == 1 && out.is_some() && x >= dr.x - pad && y >= dr.y - pad && x <= dr.x + dr.width + pad && y <= dr.y + dr.height + pad {
            return out;
        }
        None
    }

    /// `drag(float x, float y)`
    fn drag(s: &Rc<State>, x: f32, y: f32) {
        let Some(preview) = s.preview.borrow().clone() else { return };
        let Some(dragging) = s.dragging.borrow().clone() else { return };

        let mut dr = s.drag_rect.borrow_mut();
        MirrorFilter::get_draw_rect(Some(&*preview), &mut dr);
        if dr.width <= 0.0 || dr.height <= 0.0 {
            return;
        }

        // convert preview coordinates back into normalized axis coordinates
        if let Some(m) = dragging.as_any().downcast_ref::<MirrorFilter>() {
            m.axis_x.set(Mathf::clamp((x - dr.x) / dr.width, 0.0, 1.0));
            m.axis_y.set(Mathf::clamp((y - dr.y) / dr.height, 0.0, 1.0));
        }
    }

    /// `dragUpdate(boolean force)`
    fn drag_update(s: &Rc<State>, force: bool) {
        let now = Time::millis();
        if !force && now - s.last_drag.get() < 33 {
            return;
        }
        s.last_drag.set(now);
        Self::update(s);
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        if s.pixmap.borrow().is_some() {
            if let Some(mut p) = s.pixmap.borrow_mut().take() {
                p.dispose();
            }
            if let Some(t) = s.texture.borrow_mut().take() {
                t.dispose();
            }
        }

        let editor = Vars::editor();
        let pixmap = Pixmap::new(editor.width() / s.scaling, editor.height() / s.scaling);
        let texture = Rc::new(Texture::new_pixmap(&pixmap));
        *s.pixmap.borrow_mut() = Some(pixmap);
        *s.texture.borrow_mut() = Some(texture.clone());

        dialog.cont.clear();
        let (s2, tex2, dw) = (s.clone(), texture, Rc::downgrade(dialog));
        dialog
            .cont
            .table_cons(move |t| {
                t.margin(8.0);
                let preview = PreviewImage::new(&tex2, s2.filters.clone());
                *s2.preview.borrow_mut() = Some(preview.clone());
                preview.add_listener(Rc::new(PreviewListener { s: s2.clone() }));

                let overlay = arc_core::scene::ui::layout::stack::Stack::new(vec![
                    Image::new_drawable(Some(Styles::black8())) as _,
                    Image::new_scaling(Some(Icon::refresh()), Scaling::none) as _,
                ]);
                {
                    let s3 = s2.clone();
                    overlay.visible_by(Rc::new(move || s3.generating.get() && !Vars::update_editor_on_change() && s3.dragging.borrow().is_none()));
                }
                t.stack(vec![preview as _, overlay as _]).uniform_x().grow().pad_right(10.0);

                let s3 = s2.clone();
                t.pane_cons(move |p| {
                    p.margin_right(6.0);
                    *s3.filter_table.borrow_mut() = Some(p.clone());
                })
                .update(move |pane| {
                    if Core::scene().get_keyboard_focus().is_some_and(|f| f.is::<arc_core::scene::ui::dialog::Dialog>() && dw.upgrade().is_none_or(|d| !same(&*f, &*d.self_ref()))) {
                        return;
                    }

                    let mut mouse = Core::input().mouse();
                    let v = pane.stage_to_local_coordinates(&mut mouse);
                    if v.x >= 0.0 && v.y >= 0.0 && v.x <= pane.get_width() && v.y <= pane.get_height() {
                        Core::scene().set_scroll_focus(Some(pane.self_ref()));
                    } else {
                        Core::scene().set_scroll_focus(None);
                    }
                })
                .grow()
                .uniform_x()
                .scroll_x(false);
            })
            .grow();

        *s.buffer1.borrow_mut() = Self::create(s);
        *s.buffer2.borrow_mut() = Self::create(s);

        Self::update(s);
        Self::rebuild_filters(s);
    }

    /// `create()`
    fn create(s: &Rc<State>) -> Vec<i64> {
        let e = Vars::editor();
        vec![0; ((e.width() / s.scaling) * (e.height() / s.scaling)) as usize]
    }

    /// `rebuildFilters()`
    fn rebuild_filters(s: &Rc<State>) {
        let Some(filter_table) = s.filter_table.borrow().clone() else { return };
        let cols = ((Core::graphics().get_width() as f32 / 2.0 / Scl::scl(290.0)) as i32).max(1);
        filter_table.clear_children();
        filter_table.top().left();
        let mut i = 0;

        let filters = s.filters.borrow().clone();
        for filter in &filters {
            // main container
            let (s2, filter2) = (s.clone(), filter.clone());
            let (filters2, ) = (filters.clone(), );
            filter_table
                .table_background_cons(Some(Tex::pane()), move |c| {
                    c.margin(0.0);

                    // icons to perform actions
                    let (s3, filter3, filters3) = (s2.clone(), filter2.clone(), filters2.clone());
                    c.table_background_cons(Some(Tex::whiteui()), move |t| {
                        t.set_color(&Pal::gray);

                        t.top().left();
                        t.add_str(&filter3.name()).left().pad_left(6.0).width(100.0).wrap();

                        t.add_empty().grow_x();

                        let style = Styles::geni();
                        t.defaults().size(42.0).pad_left(-5.0);

                        {
                            let (s4, f) = (s3.clone(), filter3.clone());
                            t.button_icon_style(
                                Icon::refresh(),
                                style.clone(),
                                Rc::new(move || {
                                    f.randomize();
                                    Self::update(&s4);
                                }),
                            )
                            .pad_left(-16.0)
                            .tooltip("@editor.randomize");
                        }

                        let same = |a: &Rc<dyn GenerateFilterT>, b: &Rc<dyn GenerateFilterT>| Rc::ptr_eq(a, b);

                        if !filters3.first().is_some_and(|f| same(f, &filter3)) {
                            let (s4, f) = (s3.clone(), filter3.clone());
                            t.button_icon_style(
                                Icon::upOpen(),
                                style.clone(),
                                Rc::new(move || {
                                    {
                                        let mut fl = s4.filters.borrow_mut();
                                        let idx = fl.iter().position(|x| Rc::ptr_eq(x, &f)).unwrap_or(0);
                                        fl.swap(idx, idx.saturating_sub(1));
                                    }
                                    Self::rebuild_filters(&s4);
                                    Self::update(&s4);
                                }),
                            )
                            .tooltip("@editor.moveup");
                        }

                        if !filters3.last().is_some_and(|f| same(f, &filter3)) {
                            let (s4, f) = (s3.clone(), filter3.clone());
                            t.button_icon_style(
                                Icon::downOpen(),
                                style.clone(),
                                Rc::new(move || {
                                    {
                                        let mut fl = s4.filters.borrow_mut();
                                        let idx = fl.iter().position(|x| Rc::ptr_eq(x, &f)).unwrap_or(0);
                                        let to = (idx + 1).min(fl.len() - 1);
                                        fl.swap(idx, to);
                                    }
                                    Self::rebuild_filters(&s4);
                                    Self::update(&s4);
                                }),
                            )
                            .tooltip("@editor.movedown");
                        }

                        {
                            let (s4, f) = (s3.clone(), filter3.clone());
                            t.button_icon_style(
                                Icon::copy(),
                                style.clone(),
                                Rc::new(move || {
                                    let copy = f.copy();
                                    copy.randomize();
                                    {
                                        let mut fl = s4.filters.borrow_mut();
                                        let idx = fl.iter().position(|x| Rc::ptr_eq(x, &f)).map_or(0, |i| i + 1);
                                        fl.insert(idx, copy);
                                    }
                                    Self::rebuild_filters(&s4);
                                    Self::update(&s4);
                                }),
                            )
                            .tooltip("@editor.copy");
                        }

                        {
                            let (s4, f) = (s3.clone(), filter3.clone());
                            t.button_icon_style(
                                Icon::cancel(),
                                style.clone(),
                                Rc::new(move || {
                                    s4.filters.borrow_mut().retain(|x| !Rc::ptr_eq(x, &f));
                                    Self::rebuild_filters(&s4);
                                    Self::update(&s4);
                                }),
                            )
                            .tooltip("@waves.remove");
                        }
                    })
                    .grow_x();

                    c.row();
                    // all the options
                    let (s3, filter3) = (s2.clone(), filter2.clone());
                    c.table_cons(move |f| {
                        f.left().top();
                        for mut option in filter3.clone().options() {
                            let s4 = s3.clone();
                            option.changed = Rc::new(move || Self::update(&s4));

                            f.table_cons(|t| {
                                t.left();
                                option.build(t);
                            })
                            .grow_x()
                            .left();
                            f.row();
                        }
                    })
                    .grow()
                    .left()
                    .pad(6.0)
                    .top();
                })
                .width(280.0)
                .pad(3.0)
                .top()
                .left()
                .fill_y();

            i += 1;
            if i % cols == 0 {
                filter_table.row();
            }
        }

        if filters.is_empty() {
            filter_table.add_str("@filters.empty").wrap().width(200.0);
        }
    }

    /// `showAdd()`
    fn show_add(s: &Rc<State>) {
        let selection = BaseDialog::new("@add");
        let (s2, sel2) = (s.clone(), selection.clone());
        selection
            .cont
            .pane_cons(move |p| {
                p.set_background(Some(Tex::button()));
                p.margin_right(14.0);
                p.defaults().size_wh(195.0, 56.0);
                let mut i = 0;
                for make in Maps::all_filter_types() {
                    let filter = make();
                    let icon = filter.icon();

                    if filter.is_post() && s2.applied {
                        continue;
                    }

                    let label = format!("{}{}", if icon == 0 { String::new() } else { format!("{} ", char::from_u32(icon as u32).unwrap_or(' ')) }, filter.name());
                    let (s3, sel3, f) = (s2.clone(), sel2.clone(), filter.clone());
                    let b = p
                        .button_style(
                            &label,
                            Styles::flatt(),
                            Some(Rc::new(move || {
                                f.randomize();
                                s3.filters.borrow_mut().push(f.clone());
                                Self::rebuild_filters(&s3);
                                Self::update(&s3);
                                sel3.hide();
                            })),
                        )
                        .with(|t| {
                            t.left();
                        })
                        .get();
                    b.get_label_cell().unwrap().grow_x().left().pad_left(5.0).label_align(Align::left);
                    i += 1;
                    if i % 3 == 0 {
                        p.row();
                    }
                }

                let (s3, sel3) = (s2.clone(), sel2.clone());
                let b = p
                    .button_style(
                        &format!("{} {}", char::from_u32(crate::gen_::Iconc::refresh as u32).unwrap_or(' '), Core::bundle().get("filter.defaultores")),
                        Styles::flatt(),
                        Some(Rc::new(move || {
                            Vars::maps().add_default_ores(&mut s3.filters.borrow_mut());
                            Self::rebuild_filters(&s3);
                            Self::update(&s3);
                            sel3.hide();
                        })),
                    )
                    .with(|t| {
                        t.left();
                    })
                    .get();
                b.get_label_cell().unwrap().grow_x().left().pad_left(5.0).label_align(Align::left);
            })
            .scroll_x(false);

        selection.add_close_button();
        selection.show();
    }

    /// `pack(Tile tile)`
    fn pack(tile: &Rc<Tile>) -> i64 {
        PackTile::get(tile.block_id(), tile.floor_id(), tile.overlay_id())
    }

    /// `unpack(long tile)`
    fn unpack(s: &Rc<State>, tile: i64) -> Rc<Tile> {
        let c = Vars::content();
        let ct = &s.ctile;
        ct.set_floor(c.block(PackTile::floor(tile) as i32));
        ct.set_block(c.block(PackTile::block(tile) as i32));
        ct.set_overlay(c.block(PackTile::overlay(tile) as i32));
        ct.clone()
    }

    /// `apply()`
    fn apply(s: &Rc<State>) {
        // (nobody needs the end of the preview)
        *s.result.borrow_mut() = None;

        s.buffer1.borrow_mut().clear();
        s.buffer2.borrow_mut().clear();
        s.generating.set(false);
        *s.preview.borrow_mut() = None;
        *s.dragging.borrow_mut() = None;
        if let Some(mut p) = s.pixmap.borrow_mut().take() {
            p.dispose();
        }
        if let Some(t) = s.texture.borrow_mut().take() {
            t.dispose();
        }

        let applier = s.applier.borrow().clone();
        if let Some(a) = applier {
            let filters = s.filters.borrow().clone();
            a(&filters);
        }
    }

    /// `update()`
    fn update(s: &Rc<State>) {
        if s.generating.get() {
            s.update_queued.set(true);
            return;
        }

        // copy filters so preview generation doesn't race with UI edits
        let copy: Vec<Rc<dyn GenerateFilterT>> = s.filters.borrow().iter().map(|f| f.copy()).collect();

        s.generating.set(true);
        s.update_queued.set(false);
        *s.result.borrow_mut() = Some(Job { copy, stage: 0, px: 0 });
        Self::work(s);
    }

    /// The preview is made by the main thread, some columns at each frame.
    fn work(s: &Rc<State>) {
        let Some(mut job) = s.result.borrow_mut().take() else { return };
        let since = std::time::Instant::now();

        Vars::world().set_generating(true);
        let r = arc_core::rt::throwable::try_catch(|| {
            while since.elapsed().as_millis() < 8 {
                if Self::column(s, &mut job) {
                    return true;
                }
            }
            false
        });
        Vars::world().set_generating(false);

        match r {
            Ok(false) => {
                *s.result.borrow_mut() = Some(job);
                let s2 = s.clone();
                arc_core::rt::main_post::post(move || Self::work(&s2));
                return;
            }
            Ok(true) => {
                if let (Some(p), Some(t)) = (s.pixmap.borrow().as_ref(), s.texture.borrow().as_ref()) {
                    t.draw(p);
                }
            }
            Err(e) => arc_core::util::log::Log::err_throwable(&e),
        }
        s.generating.set(false);
        if s.update_queued.get() {
            // run one more pass if changes came in while generating
            Self::update(s);
        }
    }

    /// One column of the current stage of the preview: reads the editor, applies each filter, then writes the picture. True at the end.
    fn column(s: &Rc<State>, job: &mut Job) -> bool {
        let editor = Vars::editor();
        let Some((pw, ph)) = s.pixmap.borrow().as_ref().map(|p| (p.width, p.height)) else { return true };
        let (w, scaling, px) = (pw, s.scaling, job.px);
        let content = Vars::content();
        let last = job.copy.len() + 1;

        if job.stage == 0 {
            if !job.copy.is_empty() {
                // write to buffer1 for reading
                let mut b1 = s.buffer1.borrow_mut();
                for py in 0..ph {
                    b1[(px + py * w) as usize] = Self::pack(&editor.tile(px * scaling, py * scaling));
                }
            }
        } else if job.stage < last {
            let filter = &job.copy[job.stage - 1];
            if px == 0 {
                let (s2, b1v) = (s.clone(), s.buffer1.borrow().clone());
                s.input.borrow_mut().begin(
                    editor.width(),
                    editor.height(),
                    Rc::new(move |x, y| Self::unpack(&s2, b1v[(Mathf::clamp_int(x / scaling, 0, pw - 1) + w * Mathf::clamp_int(y / scaling, 0, ph - 1)) as usize])),
                );
            }

            // read from buffer1 and write to buffer2
            for py in 0..ph {
                let (x, y) = (px * scaling, py * scaling);
                let tile = s.buffer1.borrow()[(px + py * w) as usize];
                let mut input = s.input.borrow_mut();
                input.set(x, y, content.block(PackTile::block(tile) as i32), content.block(PackTile::floor(tile) as i32), content.block(PackTile::overlay(tile) as i32), 0);
                filter.apply_input(&mut input);
                s.buffer2.borrow_mut()[(px + py * w) as usize] = PackTile::get(input.block.id.get(), input.floor.id.get(), input.overlay.id.get());
            }

            if px == pw - 1 {
                s.buffer1.borrow_mut().copy_from_slice(&s.buffer2.borrow());
            }
        } else {
            for py in 0..ph {
                // get result from buffer1 if there's filters left, otherwise get from editor directly
                let color = if job.copy.is_empty() {
                    let tile = editor.tile(px * scaling, py * scaling);
                    MapIO::color_for(tile.block(), tile.floor(), tile.overlay(), Team::derelict())
                } else {
                    let tile = s.buffer1.borrow()[(px + py * w) as usize];
                    MapIO::color_for(content.block(PackTile::block(tile) as i32), content.block(PackTile::floor(tile) as i32), content.block(PackTile::overlay(tile) as i32), Team::derelict())
                };
                if let Some(p) = s.pixmap.borrow_mut().as_mut() {
                    p.set(px, ph - 1 - py, color);
                }
            }
        }

        job.px += 1;
        if job.px >= pw {
            job.px = 0;
            job.stage += 1;
        }
        job.stage > last
    }

    /// Whether the dialog `e` still makes its preview.
    pub fn is_generating(dialog: &dyn Element) -> bool {
        GENERATING.with_borrow(|g| g.iter().any(|(d, s)| d.upgrade().is_some_and(|d| std::ptr::addr_eq(Rc::as_ptr(&d.self_ref()), dialog)) && s.upgrade().is_some_and(|s| s.generating.get())))
    }
}

thread_local! {
    /// the dialogs of the game, for the tours (`ui_tour`)
    static GENERATING: RefCell<Vec<(std::rc::Weak<BaseDialog>, std::rc::Weak<State>)>> = const { RefCell::new(Vec::new()) };
}

/// `preview.addListener(new InputListener(){ ... })`
struct PreviewListener {
    s: Rc<State>,
}

impl InputListener for PreviewListener {
    fn touch_down(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32, button: KeyCode) -> bool {
        if button != KeyCode::mouseLeft {
            return false;
        }

        let hit = MapGenerateDialog::hit(&self.s, x, y);
        *self.s.dragging.borrow_mut() = hit.clone();
        if hit.is_none() {
            return false;
        }

        MapGenerateDialog::drag(&self.s, x, y);
        MapGenerateDialog::drag_update(&self.s, true);
        true
    }

    fn touch_dragged(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32) {
        if self.s.dragging.borrow().is_none() {
            return;
        }
        MapGenerateDialog::drag(&self.s, x, y);
        MapGenerateDialog::drag_update(&self.s, false);
    }

    fn touch_up(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32, _button: KeyCode) {
        if self.s.dragging.borrow().is_none() {
            return;
        }
        MapGenerateDialog::drag(&self.s, x, y);
        MapGenerateDialog::drag_update(&self.s, true);
        *self.s.dragging.borrow_mut() = None;
    }
}

#[allow(dead_code)]
fn _unused(_: &dyn BlockT, _: &Floor, _: MapEditor) {}
