// port of: Mindustry-160.8/core/src/mindustry/world/blocks/logic/TileableLogicDisplay.java

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::blending::Blending;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl::frame_buffer::FrameBuffer;
use arc_core::math::geom::geometry::Geometry;

use crate::ctype::content::{leak, ContentVt};
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::graphics::layer::Layer;
use crate::logic::l_access::LAccess;
use crate::logic::l_drawable::LDrawable;
use crate::logic::l_executor::LExecutor;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::logic::logic_display::{LogicDisplay, LogicDisplayBuild};
use crate::world::blocks::tile_bitmask::TileBitmask;

/// `TileableLogicDisplay`
#[mindustry_attrs::loads]
pub struct TileableLogicDisplay {
    pub logic_display: LogicDisplay,
    pub max_display_dimensions: Cell<i32>,
    #[load("@-back")]
    pub back_region: RefCell<TextureRegion>,
    pub frame_size: Cell<i32>,
    #[load("@-#", length = 47)]
    pub tile_region: RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for TileableLogicDisplay {
    type Target = LogicDisplay;

    fn deref(&self) -> &LogicDisplay {
        &self.logic_display
    }
}

crate::impl_content!(TileableLogicDisplay, logic_display, TileableLogicDisplay::VT, unlockable);
crate::impl_block!(TileableLogicDisplay, TileableLogicDisplay::BVT);

impl TileableLogicDisplay {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.logic.TileableLogicDisplay", ..LogicDisplay::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(TileableLogicDisplayBuild::create), ..LogicDisplay::BVT };

    /// The fields and the constructor body of `TileableLogicDisplay(String name)`.
    pub fn new_part(name: &str) -> TileableLogicDisplay {
        let this = TileableLogicDisplay {
            logic_display: LogicDisplay::new_part(name),
            max_display_dimensions: Cell::new(16),
            back_region: RefCell::new(Default::default()),
            frame_size: Cell::new(6),
            tile_region: RefCell::new(Default::default()),
        };
        this.display_size.set(32);
        this.allow_rectangle_placement.set(true);
        this
    }

    /// `TileableLogicDisplay(String name)`
    pub fn new(name: &str) -> &'static TileableLogicDisplay {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `TileableLogicDisplay.MergeBuffer`
pub struct MergeBuffer {
    pub buffer: FrameBuffer,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// `TileableLogicDisplay.TileableLogicDisplayBuild`
pub struct TileableLogicDisplayBuild {
    pub logic_display_build: LogicDisplayBuild,
    /// the outer block (`TileableLogicDisplay.this`)
    pub outer: &'static TileableLogicDisplay,
    /// size of display area
    pub tiles_width: Cell<i32>,
    pub tiles_height: Cell<i32>,
    pub origin_x: Cell<i32>,
    pub origin_y: Cell<i32>,
    pub prev_buffers: RefCell<Vec<MergeBuffer>>,

    pub bits: Cell<i32>,
    pub needs_update: Cell<bool>,
    pub rectangular: Cell<bool>,
    pub frame_id: Cell<i64>,
}

impl std::ops::Deref for TileableLogicDisplayBuild {
    type Target = LogicDisplayBuild;

    fn deref(&self) -> &LogicDisplayBuild {
        &self.logic_display_build
    }
}

crate::gen_::building::impl_building!(TileableLogicDisplayBuild, logic_display_build, TileableLogicDisplayBuild::VT);

impl TileableLogicDisplayBuild {
    pub const VT: BuildingVt = BuildingVt {
        as_drawable: |this| Some(Self::of(this)),
        sense: Self::sense,
        display: Self::display,
        on_proximity_update: Self::on_proximity_update,
        draw: Self::draw_vt,
        update_tile: Self::update_tile,
        on_proximity_added: Self::on_proximity_added,
        on_proximity_removed: Self::on_proximity_removed,
        simple_class_name: |_| "TileableLogicDisplayBuild".to_string(),
        ..LogicDisplayBuild::VT
    };

    /// The fields of a new `TileableLogicDisplayBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> TileableLogicDisplayBuild {
        let c: &'static dyn crate::ctype::content::ContentT = outer;
        TileableLogicDisplayBuild {
            logic_display_build: LogicDisplayBuild::new_part(outer),
            outer: c.find_class::<TileableLogicDisplay>().expect("ClassCastException: not a TileableLogicDisplay"),
            tiles_width: Cell::new(1),
            tiles_height: Cell::new(1),
            origin_x: Cell::new(0),
            origin_y: Cell::new(0),
            prev_buffers: RefCell::new(Vec::new()),
            bits: Cell::new(0),
            needs_update: Cell::new(false),
            rectangular: Cell::new(false),
            frame_id: Cell::new(-1),
        }
    }

    /// `new TileableLogicDisplayBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(TileableLogicDisplayBuild)build`
    pub fn of(this: &dyn Buildingc) -> &TileableLogicDisplayBuild {
        this.find_class::<TileableLogicDisplayBuild>().expect("ClassCastException: not a TileableLogicDisplayBuild")
    }

    /// `rootDisplay`
    fn root_rc(&self) -> Rc<dyn Buildingc> {
        self.logic_display_build.root()
    }

    /// `isRoot()`
    pub fn is_root(&self) -> bool {
        let me = self.building.self_ref.borrow().upgrade().expect("building");
        Rc::ptr_eq(&self.root_rc(), &me)
    }

    /// `linkDisplays(TileableLogicDisplayBuild start)`
    pub fn link_displays(start: &Rc<dyn Buildingc>) {
        let mut root: Option<Rc<dyn Buildingc>> = None;

        let st = start.tile();
        let (mut top_x, mut top_y, mut bot_x, mut bot_y) = (st.x.get() as i32, st.y.get() as i32, st.x.get() as i32, st.y.get() as i32);

        let mut queue: Vec<Rc<dyn Buildingc>> = vec![start.clone()];
        let mut displays: Vec<Rc<dyn Buildingc>> = vec![start.clone()];
        let mut processed: HashSet<i32> = HashSet::new();

        while let Some(next) = queue.pop() {
            processed.insert(next.id());

            // assign root based on bottom leftmost position
            let nt = next.tile();
            if root.as_ref().is_none_or(|r| (nt.x.get() as i32) < r.tile().x.get() as i32 || (nt.y.get() as i32) < r.tile().y.get() as i32) {
                root = Some(next.clone());
            }

            top_x = top_x.max(nt.x.get() as i32);
            top_y = top_y.max(nt.y.get() as i32);
            bot_x = bot_x.min(nt.x.get() as i32);
            bot_y = bot_y.min(nt.y.get() as i32);

            let proximity: Vec<Rc<dyn Buildingc>> = next.proximity().iter().cloned().collect();
            for prox in proximity {
                if prox.find_class::<TileableLogicDisplayBuild>().is_some() && processed.insert(prox.id()) {
                    queue.push(prox.clone());
                    displays.push(prox);
                }
            }
        }

        let root = root.expect("NullPointerException: root");
        let root_t = Self::of(&*root);

        // add all new buffers
        for member in &displays {
            let m = Self::of(&**member);
            let buffer = m.buffer.borrow_mut().take();
            if let Some(buffer) = buffer {
                root_t.prev_buffers.borrow_mut().push(MergeBuffer { buffer, x: m.origin_x.get(), y: m.origin_y.get(), width: m.tiles_width.get(), height: m.tiles_height.get() });
            }
        }

        let (tiles_width, tiles_height) = (top_x - bot_x + 1, top_y - bot_y + 1);
        let rectangular = tiles_width * tiles_height == displays.len() as i32;

        // the new root display has been assigned
        for member in &displays {
            let m = Self::of(&**member);
            m.needs_update.set(false);
            m.rectangular.set(rectangular);
            *m.root_display.borrow_mut() = Some(Rc::downgrade(&root));
            m.tiles_width.set(tiles_width);
            m.tiles_height.set(tiles_height);
            m.origin_x.set(bot_x);
            m.origin_y.set(bot_y);
            *m.buffer.borrow_mut() = None;
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        let fs = me.outer.frame_size.get() as f32;
        match sensor {
            // accounts for display frame (2 * 6 pixels)
            LAccess::displayWidth => (me.tiles_width.get() as f32 * 32.0 - fs * 2.0) as f64,
            LAccess::displayHeight => (me.tiles_height.get() as f32 * 32.0 - fs * 2.0) as f64,
            _ => (LogicDisplayBuild::VT.sense)(this, sensor),
        }
    }

    /// `display(Table table)`
    pub fn display(this: &dyn Buildingc, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::rt::message_format::FmtArg;
        (LogicDisplayBuild::VT.display)(this, table);

        let me = Self::of(this);
        let max = me.outer.max_display_dimensions.get();
        if me.tiles_width.get() > max || me.tiles_height.get() > max {
            table
                .row()
                .add_str(&Core::bundle().format("bar.displaytoolarge", &[FmtArg::Long(max as i64), FmtArg::Long(max as i64)]))
                .color(&Color::scarlet)
                .grow_x()
                .wrap();
        }
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);

        let me = Self::of(this);
        me.bits.set(0);

        let tile = this.tile();
        for i in 0..8 {
            if let Some(other) = tile.nearby_point(Geometry::d8(i)) {
                if crate::ctype::content::same(other.block(), this.block()) && std::ptr::eq(other.team(), this.team()) {
                    me.bits.set(me.bits.get() | (1 << i));
                }
            }
        }
    }

    /// `draw()`
    pub fn draw_vt(this: &dyn Buildingc) {
        let me = Self::of(this);
        let Some(this_rc) = this.rc_buildingc() else { return };
        let o = me.outer;
        let (x, y) = (this.x(), this.y());
        let bits_region = |bits: i32| o.tile_region.borrow()[TileBitmask::values[bits as usize] as usize].clone();

        // don't even bother processing anything when displays are off.
        if !Vars::renderer().draw_displays.get() {
            Draw::rect_region(&o.back_region.borrow(), x, y);
            Draw::rect_region(&bits_region(me.bits.get()), x, y);
            return;
        }

        let root = me.root_rc();
        let root_t = Self::of(&*root);

        if root_t.buffer.borrow().is_none() && me.tiles_width.get() <= o.max_display_dimensions.get() && me.tiles_height.get() <= o.max_display_dimensions.get() {
            let (rw, tw, th, ox, oy) = (Rc::downgrade(&root), me.tiles_width.get(), me.tiles_height.get(), me.origin_x.get(), me.origin_y.get());
            Draw::draw(Draw::get_z(), Rc::new(move || {
                let Some(root) = rw.upgrade() else { return };
                let root_t = Self::of(&*root);
                let fs = root_t.outer.frame_size.get();
                if root_t.buffer.borrow().is_none() {
                    let mut buffer = FrameBuffer::new_size(32 * tw - 2 * fs, 32 * th - 2 * fs);

                    let (m1, m2) = (Draw::proj(), Draw::trans());
                    Draw::proj_ortho(0.0, 0.0, buffer.get_width() as f32, buffer.get_height() as f32);

                    // clear the buffer - some OSs leave garbage in it
                    buffer.begin_clear(&root_t.outer.background_color.get());
                    for other in root_t.prev_buffers.borrow().iter() {
                        let tex = other.buffer.get_texture().clone();
                        let (bw, bh) = (other.buffer.get_width() as f32, other.buffer.get_height() as f32);
                        Draw::rect_wh(&Draw::wrap(&tex), (other.x - ox) as f32 * 32.0 + bw / 2.0, (other.y - oy) as f32 * 32.0 + bh / 2.0, bw, -bh);
                        Draw::flush();
                    }

                    buffer.end();
                    Draw::proj_set(&m1);
                    Draw::trans_set(&m2);
                    Draw::reset();
                    *root_t.buffer.borrow_mut() = Some(buffer);
                }

                for mut other in root_t.prev_buffers.borrow_mut().drain(..) {
                    other.buffer.dispose();
                }
            }));
        }

        LogicDisplayBuild::process_commands(&root);

        // the identity hash of the buffer in Java: a stable per-display offset against z-fighting
        let offset = 0.001 + if root_t.buffer.borrow().is_none() { 0.0 } else { (root.id() % 1_000_000) as f32 / 1_000_000.0 * 0.01 };

        Draw::z(Layer::block + offset);

        if me.rectangular.get() && root_t.buffer.borrow().is_some() {
            // the first tile to be processed in this frame draws the entire buffer at once
            if root_t.frame_id.get() != Core::graphics().get_frame_id() {
                root_t.frame_id.set(Core::graphics().get_frame_id());
                Draw::blend(Blending::disabled);
                let w = Rc::downgrade(&this_rc);
                Draw::draw(Draw::get_z(), Rc::new(move || {
                    if let Some(b) = w.upgrade() {
                        Self::of(&*b).draw_full(&*b);
                    }
                }));
                Draw::blend_reset();
            }
        } else {
            Draw::blend(Blending::disabled);
            let w = Rc::downgrade(&this_rc);
            Draw::draw(Draw::get_z(), Rc::new(move || {
                if let Some(b) = w.upgrade() {
                    Self::of(&*b).draw_tile(&*b);
                }
            }));
            Draw::blend_reset();
        }

        if me.bits.get() != 255 {
            Draw::z(Layer::block + 0.02);
            Draw::rect_region(&bits_region(me.bits.get()), x, y);
        }
    }

    /// `drawFull()`
    fn draw_full(&self, this: &dyn Buildingc) {
        let root = self.root_rc();
        let root_t = Self::of(&*root);
        let buffer = root_t.buffer.borrow();
        let Some(buffer) = buffer.as_ref() else { return };
        let ts = Vars::tilesize as f32;
        let tile = this.tile();
        let cx = this.x() + ts * (self.tiles_width.get() - 1 - 2 * (tile.x.get() as i32 - self.origin_x.get())) as f32 / 2.0;
        let cy = this.y() + ts * (self.tiles_height.get() - 1 - 2 * (tile.y.get() as i32 - self.origin_y.get())) as f32 / 2.0;
        let sf = self.outer.scale_factor.get() * Draw::scl();
        let tex = buffer.get_texture().clone();
        Draw::rect_wh(&Draw::wrap(&tex), cx, cy, buffer.get_width() as f32 * sf, -(buffer.get_height() as f32) * sf);
    }

    /// `drawTile()`
    fn draw_tile(&self, this: &dyn Buildingc) {
        let root = self.root_rc();
        let root_t = Self::of(&*root);
        let buffer = root_t.buffer.borrow();
        match buffer.as_ref() {
            Some(buffer) => {
                let tile = this.tile();
                let (rtx, rty) = (tile.x.get() as i32 - self.origin_x.get(), tile.y.get() as i32 - self.origin_y.get());
                let fs = self.outer.frame_size.get();

                // Offset the region to account for the display frame (6 pixels)
                let mut region = TextureRegion::new();
                region.set_texture_xywh(&buffer.get_texture().clone(), rtx * 32 - fs, rty * 32 - fs, 32, 32);
                let ts = Vars::tilesize as f32;
                Draw::rect_wh(&region, this.x(), this.y(), ts, -ts);
            }
            None => Draw::rect_region(&self.outer.back_region.borrow(), this.x(), this.y()),
        }
    }

    /// `ensureBuffer()`
    pub fn ensure_buffer_tileable(&self) {
        let root = self.root_rc();
        let root_t = Self::of(&*root);
        if root_t.buffer.borrow().is_none() {
            let fs = self.outer.frame_size.get();
            let mut buffer = FrameBuffer::new_size(32 * self.tiles_width.get() - 2 * fs, 32 * self.tiles_height.get() - 2 * fs);
            // clear the buffer - some OSs leave garbage in it
            buffer.begin_clear(&self.outer.background_color.get());
            buffer.end();
            *root_t.buffer.borrow_mut() = Some(buffer);
        }
    }

    /// `updateOthers()`
    pub fn update_others(this: &dyn Buildingc) {
        let tile = this.tile();
        for i in 0..4 {
            if let Some(other) = tile.nearby_point(Geometry::d8edge(i)) {
                if crate::ctype::content::same(other.block(), this.block()) && std::ptr::eq(other.team(), this.team()) {
                    if let Some(b) = other.build() {
                        b.on_proximity_update();
                    }
                }
            }
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        if me.needs_update.get() {
            me.needs_update.set(false);
            if let Some(b) = this.rc_buildingc() {
                Self::link_displays(&b);
            }
        }
    }

    /// `onProximityAdded()`
    pub fn on_proximity_added(this: &dyn Buildingc) {
        (Building::VT.on_proximity_added)(this);

        Self::of(this).needs_update.set(true);

        Self::update_others(this);
    }

    /// `onProximityRemoved()`
    pub fn on_proximity_removed(this: &dyn Buildingc) {
        (Building::VT.on_proximity_removed)(this);

        // `processed` is cleared right before the loop, so every tileable neighbour is flagged
        let proximity: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        for other in proximity {
            if let Some(tl) = other.find_class::<TileableLogicDisplayBuild>() {
                tl.needs_update.set(true);
            }
        }

        Self::update_others(this);
    }
}

impl LDrawable for TileableLogicDisplayBuild {
    /// `drawable(LExecutor exec)`
    fn drawable(&self, exec: &LExecutor) -> bool {
        LDrawable::drawable(&self.logic_display_build, exec)
    }

    /// `draw(LongSeq graphicsBuffer)`
    fn draw(&self, graphics_buffer: &mut Vec<i64>) {
        if self.is_root() {
            LDrawable::draw(&self.logic_display_build, graphics_buffer);
        } else {
            let root = self.root_rc();
            if let Some(d) = root.as_drawable() {
                d.draw(graphics_buffer);
            }
        }
    }
}
