// port of: Mindustry-160.8/core/src/mindustry/world/blocks/logic/CanvasBlock.java

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::mathf::Mathf;

use crate::ctype::content::{leak, ContentVt};
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::{Buildingc, Icon};
use crate::io::type_io::JObj;
use crate::logic::l_access::LAccess;
use crate::logic::l_executor::LExecutor;
use crate::logic::l_readable::LReadable;
use crate::logic::l_var::LVarRef;
use crate::logic::l_writable::LWritable;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt, ConfigKind};
use crate::world::tile::Tile;

/// `CanvasBlock`
#[mindustry_attrs::loads]
pub struct CanvasBlock {
    pub block: Block,
    pub padding: Cell<f32>,
    pub canvas_size: Cell<i32>,
    pub bits_per_pixel: Cell<i32>,
    #[load("@-side1")]
    pub side1: RefCell<TextureRegion>,
    #[load("@-side2")]
    pub side2: RefCell<TextureRegion>,
    #[load("@-corner1")]
    pub corner1: RefCell<TextureRegion>,
    #[load("@-corner2")]
    pub corner2: RefCell<TextureRegion>,
    pub temp_blend: Cell<i32>,
    pub palette: RefCell<Vec<i32>>,
    pub color_to_index: RefCell<HashMap<i32, i32>>,
    /// please use only for previews
    pub preview_pixmap: RefCell<Option<Pixmap>>,
    pub preview_texture: RefCell<Option<Rc<Texture>>>,
}

impl std::ops::Deref for CanvasBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(CanvasBlock, block, CanvasBlock::VT, unlockable);
crate::impl_block!(CanvasBlock, CanvasBlock::BVT);

impl CanvasBlock {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.world.blocks.logic.CanvasBlock",
        init: |this| {
            Block::init_block(this);
            let c = this.find_class::<CanvasBlock>().expect("CanvasBlock");

            {
                let palette = c.palette.borrow();
                let mut map = c.color_to_index.borrow_mut();
                for (i, p) in palette.iter().enumerate() {
                    map.insert(*p, i as i32);
                }
                c.bits_per_pixel.set(Mathf::log2_int(Mathf::next_power_of_two(palette.len() as i32)));
            }

            c.clip_size.set(c.clip_size.get().max(c.size.get() as f32 * 8.0 - c.padding.get()));

            *c.preview_pixmap.borrow_mut() = Some(Pixmap::new(c.canvas_size.get(), c.canvas_size.get()));
        },
        ..Block::VT
    };
    pub const BVT: BlockVt = BlockVt {
        build_type: Some(CanvasBuild::create),
        draw_plan_region: Self::draw_plan_region_vt,
        ..Block::BVT
    };

    /// The fields and the constructor body of `CanvasBlock(String name)`.
    pub fn new_part(name: &str) -> CanvasBlock {
        let this = CanvasBlock {
            block: Block::new_part(name),
            padding: Cell::new(0.0),
            canvas_size: Cell::new(8),
            bits_per_pixel: Cell::new(0),
            side1: RefCell::new(Default::default()),
            side2: RefCell::new(Default::default()),
            corner1: RefCell::new(Default::default()),
            corner2: RefCell::new(Default::default()),
            temp_blend: Cell::new(0),
            color_to_index: RefCell::new(HashMap::new()),
            preview_pixmap: RefCell::new(None),
            preview_texture: RefCell::new(None),
            palette: RefCell::new(vec![0x362944ff, 0xc45d9fff_u32 as i32, 0xe39aacff_u32 as i32, 0xf0dab1ff_u32 as i32, 0x6461c2ff, 0x2ba9b4ff, 0x93d4b5ff_u32 as i32, 0xf0f6e8ff_u32 as i32]),
        };
        this.configurable.set(true);
        this.destructible.set(true);
        this.can_overdrive.set(false);
        this.solid.set(true);
        this.config(ConfigKind::Bytes, |build, value| {
            let (JObj::Bytes(bytes), Some(b)) = (value, build.find_class::<CanvasBuild>()) else { return };
            let mut data = b.data.borrow_mut();
            if data.len() == bytes.len() {
                data.copy_from_slice(bytes);
                b.invalidated.set(true);
            }
        });
        this
    }

    /// `CanvasBlock(String name)`
    pub fn new(name: &str) -> &'static CanvasBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `setPaletteFromString(String value)`
    pub fn set_palette_from_string(&self, value: &str) {
        let split = arc_core::rt::jregex::split(value, "\n");
        *self.palette.borrow_mut() = split
            .iter()
            .map(|s| (i32::from_str_radix(s, 16).unwrap_or_else(|_| panic!("NumberFormatException: For input string: \"{s}\"")) << 8) | 0xff)
            .collect();
    }


    /// `drawPlanRegion(BuildPlan plan, Eachable<BuildPlan> list)`
    fn draw_plan_region_vt(this: &dyn BlockT, plan: &Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let c = (this as &dyn crate::ctype::content::ContentT).find_class::<CanvasBlock>().expect("CanvasBlock");
        // only draw the preview in schematics, as it lags otherwise
        let data = match &*plan.config.borrow() {
            Some(JObj::Bytes(d)) if !plan.world_context.get() => Some(d.clone()),
            _ => None,
        };
        let Some(data) = data else {
            (Block::BVT.draw_plan_region)(this, plan, list);
            return;
        };

        {
            let mut pp = c.preview_pixmap.borrow_mut();
            let pix = pp.as_mut().expect("NullPointerException: previewPixmap");
            c.make_pixmap(&data, pix);

            let mut pt = c.preview_texture.borrow_mut();
            match pt.as_ref() {
                None => *pt = Some(Rc::new(Texture::new_pixmap(pix))),
                Some(t) => t.draw(pix),
            }
        }

        c.temp_blend.set(0);

        let size = c.size.get();
        Block::find_plan_size(list, plan.x.get(), plan.y.get(), size + 1, &mut |other| {
            if crate::ctype::content::same(other.block(), c.this()) {
                for i in 0..4 {
                    if other.x.get() == plan.x.get() + Geometry::d4x(i) * size && other.y.get() == plan.y.get() + Geometry::d4y(i) * size {
                        c.temp_blend.set(c.temp_blend.get() | (1 << i));
                    }
                }
            }
            false
        });

        let blending = c.temp_blend.get();

        let (x, y) = (plan.drawx(), plan.drawy());
        let ts = Vars::tilesize as f32;
        let region = TextureRegion::new_texture(c.preview_texture.borrow().as_ref().unwrap());
        let pad = if blending == 0 { c.padding.get() } else { 0.0 };

        Draw::rect_wh(&region, x, y, size as f32 * ts - pad, size as f32 * ts - pad);
        Draw::flush(); // texture is reused, so flush it now

        c.draw_sides(blending, x, y);
    }

    /// The sides and corners of the canvas (duplicated between `drawPlanRegion` and `CanvasBuild.draw` in Java).
    fn draw_sides(&self, blending: i32, x: f32, y: f32) {
        for i in 0..4 {
            if (blending & (1 << i)) == 0 {
                let side = if i >= 2 { self.side2.borrow().clone() } else { self.side1.borrow().clone() };
                let corner = if i >= 2 { self.corner2.borrow().clone() } else { self.corner1.borrow().clone() };
                Draw::rect_rot(&side, x, y, (i * 90) as f32);

                if (blending & (1 << ((i + 1) % 4))) != 0 {
                    Draw::rect_rot(&corner, x, y, (i * 90) as f32);
                }

                if (blending & (1 << Mathf::mod_int(i - 1, 4))) != 0 {
                    Draw::set_yscl(-1.0);
                    Draw::rect_rot(&corner, x, y, (i * 90) as f32);
                    Draw::set_yscl(1.0);
                }
            }
        }
    }

    /// `makePixmap(byte[] data, Pixmap target)`
    pub fn make_pixmap<'a>(&self, data: &[u8], target: &'a mut Pixmap) -> &'a mut Pixmap {
        let bpp = self.bits_per_pixel.get();
        let size = self.canvas_size.get();
        let pixels = size * size;
        let palette = self.palette.borrow();
        for i in 0..pixels {
            let bit_offset = i * bpp;
            let pal = Self::get_byte_of(data, bit_offset, bpp);
            target.set(i % size, i / size, palette[(pal as usize).min(palette.len() - 1)]);
        }
        target
    }

    /// `getByte(byte[] data, int bitOffset)`
    fn get_byte_of(data: &[u8], bit_offset: i32, bpp: i32) -> i32 {
        let mut result = 0;
        for i in 0..bpp {
            let word = ((i + bit_offset) >> 3) as usize;
            result |= (if (data[word] as i32 & (1 << ((i + bit_offset) & 7))) == 0 { 0 } else { 1 }) << i;
        }
        result
    }

    /// `getByte(byte[] data, int bitOffset)`
    pub fn get_byte(&self, data: &[u8], bit_offset: i32) -> i32 {
        Self::get_byte_of(data, bit_offset, self.bits_per_pixel.get())
    }
}

/// `CanvasBlock.CanvasBuild`
pub struct CanvasBuild {
    pub building: Building,
    /// the outer block (`CanvasBlock.this`)
    pub outer: &'static CanvasBlock,
    pub texture: RefCell<Option<Rc<Texture>>>,
    pub data: RefCell<Vec<u8>>,
    pub blending: Cell<i32>,
    pub invalidated: Cell<bool>,
}

impl std::ops::Deref for CanvasBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(CanvasBuild, building, CanvasBuild::VT);

impl CanvasBuild {
    pub const VT: BuildingVt = BuildingVt {
        as_readable: |this| Some(Self::of(this)),
        as_writable: |this| Some(Self::of(this)),
        on_proximity_update: Self::on_proximity_update,
        after_picked_up: |this| {
            (Building::VT.after_picked_up)(this);
            Self::of(this).blending.set(0);
        },
        dropped: |this| {
            (Building::VT.dropped)(this);
            (Self::VT.on_proximity_update)(this);
        },
        draw: Self::draw,
        sense: |this, sensor| match sensor {
            LAccess::displayWidth | LAccess::displayHeight => Self::of(this).outer.canvas_size.get() as f64,
            _ => (Building::VT.sense)(this, sensor),
        },
        remove: |this| {
            (Building::VT.remove)(this);
            *Self::of(this).texture.borrow_mut() = None;
        },
        build_configuration: |this, table| {
            let Some(b) = this.rc_buildingc() else { return };
            table.button_icon_style_size(Some(Icon::pencil()), crate::ui::styles::Styles::cleari(), 40.0, Rc::new(move || crate::ui::dialogs::canvas_edit_dialog::CanvasEditDialog::new(&b).show())).size(40.0);
        },
        on_configure_build_tapped: |this, other| {
            if std::ptr::addr_eq(this as *const dyn Buildingc, Rc::as_ptr(other)) {
                this.deselect();
                return false;
            }

            true
        },
        config: |this| Some(JObj::Bytes(Self::of(this).data.borrow().clone())),
        write: |this, write| {
            (Building::VT.write)(this, write);
            let data = Self::of(this).data.borrow();

            // for future canvas resizing events
            write.i(data.len() as i32);
            write.b_all(&data);
        },
        read_revision: |this, read, revision| {
            (Building::VT.read_revision)(this, read, revision);

            let len = read.i();
            let me = Self::of(this);
            let mut data = me.data.borrow_mut();
            if data.len() as i32 == len {
                let bytes = read.b_len(len);
                data.copy_from_slice(&bytes);
            } else {
                read.skip(len);
            }
        },
        simple_class_name: |_| "CanvasBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `CanvasBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> CanvasBuild {
        let c: &'static dyn crate::ctype::content::ContentT = outer;
        let o = c.find_class::<CanvasBlock>().expect("ClassCastException: not a CanvasBlock");
        CanvasBuild {
            building: Building::new_part(),
            outer: o,
            texture: RefCell::new(None),
            data: RefCell::new(vec![0; Mathf::ceil(o.canvas_size.get() as f32 * o.canvas_size.get() as f32 * o.bits_per_pixel.get() as f32 / 8.0) as usize]),
            blending: Cell::new(0),
            invalidated: Cell::new(false),
        }
    }

    /// `new CanvasBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(CanvasBuild)build`
    pub fn of(this: &dyn Buildingc) -> &CanvasBuild {
        this.find_class::<CanvasBuild>().expect("ClassCastException: not a CanvasBuild")
    }

    /// `setPixel(int pos, int index)`
    pub fn set_pixel(&self, pos: i32, index: i32) {
        let size = self.outer.canvas_size.get();
        if pos < size * size && pos >= 0 && index >= 0 && (index as usize) < self.outer.palette.borrow().len() {
            Self::set_byte(&mut self.data.borrow_mut(), pos * self.outer.bits_per_pixel.get(), index, self.outer.bits_per_pixel.get());
            self.invalidated.set(true);
        }
    }

    /// `getPixel(int pos)`
    pub fn get_pixel(&self, pos: i32) -> f64 {
        let size = self.outer.canvas_size.get();
        if pos >= 0 && pos < size * size {
            return self.outer.get_byte(&self.data.borrow(), pos * self.outer.bits_per_pixel.get()) as f64;
        }
        f64::NAN
    }

    /// `updateTexture()`
    pub fn update_texture(&self) {
        if Vars::headless() || (self.texture.borrow().is_some() && !self.invalidated.get()) {
            return;
        }

        let mut pp = self.outer.preview_pixmap.borrow_mut();
        let pix = pp.as_mut().expect("NullPointerException: previewPixmap");
        self.outer.make_pixmap(&self.data.borrow(), pix);
        let mut tex = self.texture.borrow_mut();
        match tex.as_ref() {
            Some(t) => t.draw(pix),
            None => *tex = Some(Rc::new(Texture::new_pixmap(pix))),
        }

        self.invalidated.set(false);
    }

    /// `packPixmap(Pixmap pixmap)`
    pub fn pack_pixmap(&self, pixmap: &Pixmap) -> Vec<u8> {
        let mut bytes = vec![0u8; self.data.borrow().len()];
        let size = self.outer.canvas_size.get();
        let bpp = self.outer.bits_per_pixel.get();
        let map = self.outer.color_to_index.borrow();
        for i in 0..size * size {
            let color = pixmap.get(i % size, i / size);
            let pal_index = map.get(&color).copied().unwrap_or(0);
            Self::set_byte(&mut bytes, i * bpp, pal_index, bpp);
        }
        bytes
    }

    /// `setByte(byte[] bytes, int bitOffset, int value)`
    fn set_byte(bytes: &mut [u8], bit_offset: i32, value: i32, bpp: i32) {
        for i in 0..bpp {
            let word = ((i + bit_offset) >> 3) as usize;

            if ((value >> i) & 1) == 0 {
                bytes[word] &= !(1u8 << ((i + bit_offset) & 7));
            } else {
                bytes[word] |= 1u8 << ((i + bit_offset) & 7);
            }
        }
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);

        let me = Self::of(this);
        me.blending.set(0);
        let size = me.outer.size.get();
        for i in 0..4 {
            let d = Geometry::d4(i);
            if Self::blends(this, Vars::world().tile(this.tile().x.get() as i32 + d.x * size, this.tile().y.get() as i32 + d.y * size)) {
                me.blending.set(me.blending.get() | (1 << i));
            }
        }
    }

    /// `blends(Tile other)`
    fn blends(this: &dyn Buildingc, other: Option<Rc<Tile>>) -> bool {
        other.is_some_and(|o| o.build().is_some_and(|b| crate::ctype::content::same(b.block(), this.block()) && b.tile_x() == o.x.get() as i32 && b.tile_y() == o.y.get() as i32))
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        if !Vars::renderer().draw_displays.get() {
            (Building::VT.draw)(this);

            return;
        }

        if me.blending.get() == 0 {
            (Building::VT.draw)(this);
        }

        if me.texture.borrow().is_none() || me.invalidated.get() {
            me.update_texture();
        }

        let Some(tex) = me.texture.borrow().clone() else { return };
        let region = TextureRegion::new_texture(&tex);
        let c = me.outer;
        let pad = if me.blending.get() == 0 { c.padding.get() } else { 0.0 };
        let size = c.size.get() as f32 * Vars::tilesize as f32;
        let (x, y) = (this.x(), this.y());

        Draw::rect_wh(&region, x, y, size - pad, size - pad);
        c.draw_sides(me.blending.get(), x, y);
    }
}

impl LReadable for CanvasBuild {
    /// `readable(LExecutor exec)`
    fn readable(&self, exec: &LExecutor) -> bool {
        let me = self.building.self_ref.borrow().upgrade().expect("building");
        me.is_valid() && (exec.privileged || std::ptr::eq(me.team(), exec.team))
    }

    /// `read(LVar position, LVar output)`
    fn read(&self, position: &LVarRef, output: &LVarRef) {
        output.borrow_mut().setnum(self.get_pixel(position.borrow().numi()));
    }
}

impl LWritable for CanvasBuild {
    /// `writable(LExecutor exec)`
    fn writable(&self, exec: &LExecutor) -> bool {
        self.readable(exec)
    }

    /// `write(LVar position, LVar value)`
    fn write(&self, position: &LVarRef, value: &LVarRef) {
        self.set_pixel(position.borrow().numi(), value.borrow().numi());
    }
}
