// port of: Mindustry-160.8/core/src/mindustry/world/blocks/logic/LogicDisplay.java

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::graphics::color::Color;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::ctype::content::{leak, ContentVt};
use arc_core::struct_::long_queue::LongQueue;

use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::{Buildingc, DisplayCmd};
use crate::logic::l_access::LAccess;
use crate::logic::l_drawable::LDrawable;
use crate::logic::l_executor::LExecutor;
use crate::world::block::{Block, BlockT, BlockVt};

/// `DisplayCmdStruct`: read by the struct generator (`gen_::DisplayCmd`).
#[cfg(any())]
#[struct_]
struct DisplayCmdStruct {
    #[struct_field(4)]
    r#type: i32,
    // at least 9 bits are required for full 360 degrees
    #[struct_field(10)]
    x: i32,
    #[struct_field(10)]
    y: i32,
    #[struct_field(10)]
    p1: i32,
    #[struct_field(10)]
    p2: i32,
    #[struct_field(10)]
    p3: i32,
    #[struct_field(10)]
    p4: i32,
}

/// `LogicDisplay`
pub struct LogicDisplay {
    pub block: Block,
    pub max_sides: Cell<i32>,
    pub display_size: Cell<i32>,
    pub scale_factor: Cell<f32>,
    pub background_color: Cell<Color>,
}

impl std::ops::Deref for LogicDisplay {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(LogicDisplay, block, LogicDisplay::VT, unlockable);
crate::impl_block!(LogicDisplay, LogicDisplay::BVT);

impl LogicDisplay {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.world.blocks.logic.LogicDisplay",
        set_stats: Self::set_stats_vt,
        init: |this| {
            (Block::VT.init)(this);

            let d = this.find_class::<LogicDisplay>().expect("ClassCastException: not a LogicDisplay");
            d.clip_size.set(d.clip_size.get().max(d.scale_factor.get() * arc_core::graphics::g2d::draw::Draw::scl() * d.display_size.get() as f32));
        },
        ..Block::VT
    };
    pub const BVT: BlockVt = BlockVt { build_type: Some(LogicDisplayBuild::create), ..Block::BVT };
    pub const commandClear: i8 = 0;
    pub const commandColor: i8 = 1;
    /// virtual command, unpacked in instruction
    pub const commandColorPack: i8 = 2;
    pub const commandStroke: i8 = 3;
    pub const commandLine: i8 = 4;
    pub const commandRect: i8 = 5;
    pub const commandLineRect: i8 = 6;
    pub const commandPoly: i8 = 7;
    pub const commandLinePoly: i8 = 8;
    pub const commandTriangle: i8 = 9;
    pub const commandImage: i8 = 10;
    /// note that this command actually only draws 1 character, unpacked in instruction
    pub const commandPrint: i8 = 11;
    pub const commandTranslate: i8 = 12;
    pub const commandScale: i8 = 13;
    pub const commandRotate: i8 = 14;
    pub const commandResetTransform: i8 = 15;
    /// When the content type of a draw command is this number, it counts as a display.
    pub const displayDrawType: i32 = 30;
    pub const scaleStep: f32 = 0.05;


    /// The fields and the constructor body of `LogicDisplay(String name)`.
    pub fn new_part(name: &str) -> LogicDisplay {
        let this = LogicDisplay {
            block: Block::new_part(name),
            max_sides: Cell::new(25),
            display_size: Cell::new(64),
            scale_factor: Cell::new(1.0),
            background_color: Cell::new(crate::graphics::pal::Pal::darkerMetal),
        };
        this.update.set(true);
        this.solid.set(true);
        this.can_overdrive.set(false);
        this.group.set(crate::world::meta::block_group::BlockGroup::logic);
        this.draw_disabled.set(false);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this
    }

    /// `LogicDisplay(String name)`
    pub fn new(name: &str) -> &'static LogicDisplay {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `unpackSign(int value)`
    pub fn unpack_sign(value: i32) -> i32 {
        (value & 0b0111111111) * if (value & 0b1000000000) != 0 { -1 } else { 1 }
    }
}

thread_local! {
    /// `displays`
    static DISPLAYS: RefCell<Vec<Weak<dyn Buildingc>>> = const { RefCell::new(Vec::new()) };
}

/// `Events.on(ResetEvent.class, e -> displays.clear())`
pub fn clear_displays() {
    DISPLAYS.with(|d| d.borrow_mut().clear());
}

/// `displays.get(index)`
pub fn display_at(index: i32) -> Option<Rc<dyn Buildingc>> {
    DISPLAYS.with(|d| d.borrow().get(index as usize).and_then(|w| w.upgrade()))
}

/// `LogicDisplay.LogicDisplayBuild`
pub struct LogicDisplayBuild {
    pub building: Building,
    /// the outer block (`LogicDisplay.this`)
    pub outer: &'static LogicDisplay,
    /// The root display (bottom left corner of display for tileable displays)
    pub root_display: RefCell<Option<Weak<dyn Buildingc>>>,
    pub color: Cell<f32>,
    pub stroke: Cell<f32>,
    pub commands: RefCell<LongQueue>,
    pub operations: Cell<i64>,
    pub index: Cell<i32>,
    pub processing: Cell<bool>,
    pub buffer: RefCell<Option<arc_core::graphics::gl::frame_buffer::FrameBuffer>>,
    pub transform: RefCell<Option<arc_core::math::mat::Mat>>,
}

impl std::ops::Deref for LogicDisplayBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LogicDisplayBuild, building, LogicDisplayBuild::VT);

impl LogicDisplayBuild {
    pub const VT: BuildingVt = BuildingVt {
        as_drawable: |this| Some(Self::of(this)),
        draw: Self::draw_vt,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        sense: Self::sense,
        add: Self::add,
        remove: Self::remove,
        simple_class_name: |_| "LogicDisplayBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `LogicDisplayBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LogicDisplayBuild {
        let c: &'static dyn crate::ctype::content::ContentT = outer;
        LogicDisplayBuild {
            building: Building::new_part(),
            outer: c.find_class::<LogicDisplay>().expect("ClassCastException: not a LogicDisplay"),
            root_display: RefCell::new(None),
            color: Cell::new(arc_core::graphics::color::whiteFloatBits()),
            stroke: Cell::new(1.0),
            commands: RefCell::new(LongQueue::with_capacity(256)),
            operations: Cell::new(0),
            index: Cell::new(-1),
            processing: Cell::new(false),
            buffer: RefCell::new(None),
            transform: RefCell::new(None),
        }
    }

    /// `new LogicDisplayBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LogicDisplayBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LogicDisplayBuild {
        this.find_class::<LogicDisplayBuild>().expect("ClassCastException: not a LogicDisplayBuild")
    }

    fn me(&self) -> Rc<dyn Buildingc> {
        self.building.self_ref.borrow().upgrade().expect("NullPointerException: building")
    }

    /// `rootDisplay` (itself unless set)
    pub fn root(&self) -> Rc<dyn Buildingc> {
        self.root_display.borrow().as_ref().and_then(|w| w.upgrade()).unwrap_or_else(|| self.me())
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        match sensor {
            LAccess::displayWidth | LAccess::displayHeight => me.outer.display_size.get() as f64,
            LAccess::bufferSize => Self::of(&*me.root()).commands.borrow().size() as f64,
            LAccess::operations => Self::of(&*me.root()).operations.get() as f64,
            _ => (Building::VT.sense)(this, sensor),
        }
    }

    /// `draw()`
    pub fn draw_vt(this: &dyn Buildingc) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::blending::Blending;
        (Building::VT.draw)(this);

        // don't even bother processing anything when displays are off.
        if !crate::vars::Vars::renderer().draw_displays.get() {
            return;
        }

        let me = Self::of(this);
        let weak = Rc::downgrade(&me.me());
        let w2 = weak.clone();
        Draw::draw(Draw::get_z(), Rc::new(move || {
            if let Some(b) = w2.upgrade() {
                Self::of(&*b).ensure_buffer();
            }
        }));
        Self::process_commands(&me.me());

        Draw::blend(Blending::disabled);
        Draw::draw(Draw::get_z(), Rc::new(move || {
            let Some(b) = weak.upgrade() else { return };
            let me = Self::of(&*b);
            if let Some(buf) = me.buffer.borrow().as_ref() {
                let tex = buf.get_texture().clone();
                let (x, y) = (b.x(), b.y());
                let sf = me.outer.scale_factor.get() * Draw::scl();
                Draw::rect_wh(&Draw::wrap(&tex), x, y, buf.get_width() as f32 * sf, -(buf.get_height() as f32) * sf);
            }
        }));
        Draw::blend_reset();
    }

    /// `ensureBuffer()`
    pub fn ensure_buffer(&self) {
        if self.buffer.borrow().is_none() {
            let size = self.outer.display_size.get();
            let mut buffer = arc_core::graphics::gl::frame_buffer::FrameBuffer::new_size(size, size);
            // clear the buffer - some OSs leave garbage in it
            buffer.begin_clear(&self.outer.background_color.get());
            buffer.end();
            *self.buffer.borrow_mut() = Some(buffer);
        }
    }

    /// `getBufferRegion(TextureRegion region)`
    pub fn get_buffer_region(&self, region: &mut arc_core::graphics::g2d::texture_region::TextureRegion) {
        if let Some(b) = self.buffer.borrow().as_ref() {
            let tex = b.get_texture().clone();
            region.set_texture(&tex);
            let (w, h) = (tex.width(), tex.height());
            region.set_xywh(0, h, w, -h);
        }
    }

    /// `processCommands()`
    pub fn process_commands(this: &Rc<dyn Buildingc>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::fill::Fill;
        use arc_core::graphics::g2d::lines::Lines;
        use arc_core::graphics::g2d::texture_region::TextureRegion;
        use arc_core::math::mat::Mat;
        use crate::gen_::DisplayCmd;

        let me = Self::of(&**this);
        // don't bother processing commands if displays are off
        if me.commands.borrow().is_empty() || me.buffer.borrow().is_none() {
            return;
        }
        me.processing.set(true);

        // force update of off-screen displays used as a source in commandImage
        let n = me.commands.borrow().size();
        for i in 0..n {
            let c = me.commands.borrow().get(i);
            if DisplayCmd::r#type(c) != LogicDisplay::commandImage as i32 {
                continue;
            }
            let packed = (DisplayCmd::p4(c) << 10) | DisplayCmd::p1(c);
            let ctype = packed & 0x1F;
            if ctype != LogicDisplay::displayDrawType {
                continue;
            }

            let id = packed >> 5;
            if id != me.index.get() && id >= 0 {
                if let Some(src) = display_at(id) {
                    if Self::of(&*src).buffer.borrow().is_some() {
                        let source = Self::root_of(&src);
                        if source.is_added() && !Self::of(&*source).processing.get() {
                            Self::process_commands(&source);
                        }
                    }
                }
            }
        }

        let weak = Rc::downgrade(this);
        Draw::draw(Draw::get_z(), Rc::new(move || {
            let Some(b) = weak.upgrade() else { return };
            let me = Self::of(&*b);
            if me.buffer.borrow().is_none() || me.commands.borrow().is_empty() {
                return;
            }

            let (m1, m2) = (Draw::proj(), Draw::trans());
            let (bw, bh) = {
                let buf = me.buffer.borrow();
                let buf = buf.as_ref().unwrap();
                (buf.get_width(), buf.get_height())
            };
            Draw::proj_ortho(0.0, 0.0, bw as f32, bh as f32);
            if let Some(t) = me.transform.borrow().as_ref() {
                Draw::trans_set(t);
            }
            me.buffer.borrow_mut().as_mut().unwrap().begin();
            Draw::color_packed(me.color.get());
            Lines::stroke(me.stroke.get());

            while !me.commands.borrow().is_empty() {
                let c = me.commands.borrow_mut().remove_first();
                let ty = DisplayCmd::r#type(c);
                let (x, y) = (LogicDisplay::unpack_sign(DisplayCmd::x(c)), LogicDisplay::unpack_sign(DisplayCmd::y(c)));
                let (p1, p2, p3, p4) = (
                    LogicDisplay::unpack_sign(DisplayCmd::p1(c)),
                    LogicDisplay::unpack_sign(DisplayCmd::p2(c)),
                    LogicDisplay::unpack_sign(DisplayCmd::p3(c)),
                    LogicDisplay::unpack_sign(DisplayCmd::p4(c)),
                );
                let (xf, yf) = (x as f32, y as f32);
                let (p1f, p2f, p3f, p4f) = (p1 as f32, p2 as f32, p3 as f32, p4 as f32);

                match ty as i8 {
                    LogicDisplay::commandClear => {
                        // discard any pending batched sprites, so they don't get drawn over the cleared screen later
                        Draw::discard();
                        arc_core::graphics::gl_class::Gl::clear_color(xf / 255.0, yf / 255.0, p1f / 255.0, 1.0);
                        arc_core::graphics::gl_class::Gl::clear(arc_core::graphics::gl_class::Gl::colorBufferBit);
                    }
                    LogicDisplay::commandLine => Lines::line(xf, yf, p1f, p2f),
                    LogicDisplay::commandRect => Fill::crect(xf, yf, p1f, p2f),
                    LogicDisplay::commandLineRect => Lines::rect(xf, yf, p1f, p2f),
                    LogicDisplay::commandPoly => Fill::poly_rot(xf, yf, p1.min(me.outer.max_sides.get()), p2f, p3f),
                    LogicDisplay::commandLinePoly => Lines::poly_rot(xf, yf, p1.min(me.outer.max_sides.get()), p2f, p3f),
                    LogicDisplay::commandTriangle => Fill::tri(xf, yf, p1f, p2f, p3f, p4f),
                    LogicDisplay::commandColor => {
                        let bits = arc_core::graphics::color::Color::to_float_bits_i(x, y, p1, p2);
                        me.color.set(bits);
                        Draw::color_packed(bits);
                    }
                    LogicDisplay::commandStroke => {
                        me.stroke.set(xf);
                        Lines::stroke(xf);
                    }
                    LogicDisplay::commandImage => {
                        let packed = (DisplayCmd::p4(c) << 10) | DisplayCmd::p1(c);
                        let ctype = packed & 0x1F;
                        let id = packed >> 5;
                        if ctype == LogicDisplay::displayDrawType {
                            if id != me.index.get() && id >= 0 {
                                if let Some(src) = display_at(id) {
                                    if Self::of(&*src).buffer.borrow().is_some() {
                                        let mut region = TextureRegion::default();
                                        Self::of(&*Self::root_of(&src)).get_buffer_region(&mut region);
                                        Draw::rect_origin(&region, xf, yf, p2f, p2f / region.ratio(), p2f / 2.0, p2f / region.ratio() / 2.0, p3f);
                                    }
                                }
                            }
                        } else if (ctype as usize) < crate::ctype::content_type::ContentType::all.len() {
                            if let Some(u) = crate::vars::Vars::content().get_by_id(crate::ctype::content_type::ContentType::all[ctype as usize], id).and_then(|c| c.as_unlockable()) {
                                if let Some(icon) = u.full_icon.borrow().as_ref() {
                                    Draw::rect_origin(icon, xf, yf, p2f, p2f / icon.ratio(), p2f / 2.0, p2f / icon.ratio() / 2.0, p3f);
                                }
                            }
                        }
                    }
                    LogicDisplay::commandPrint => {
                        let font = crate::ui::fonts::Fonts::logic();
                        let (glyph, cap, asc, tex) = {
                            let mut data = font.get_data();
                            (data.get_glyph(p1 as u16), data.cap_height, data.ascent, font.get_region().texture.clone())
                        };
                        if let (Some(glyph), Some(tex)) = (glyph, tex) {
                            let g = glyph.borrow();
                            let mut tr = TextureRegion::default();
                            tr.set_texture(&tex);
                            tr.set_uv(g.u, g.v2, g.u2, g.v);
                            let (w, h) = (tr.width as f32, tr.height as f32);
                            Draw::rect_wh(&tr, xf + w / 2.0 + g.xoffset as f32, yf + h / 2.0 + g.yoffset as f32 + cap + asc, w, h);
                        }
                    }
                    LogicDisplay::commandTranslate => {
                        let mut t = me.transform.borrow_mut();
                        let m = t.get_or_insert_with(Mat::new);
                        m.translate(xf, yf);
                        Draw::trans_set(m);
                    }
                    LogicDisplay::commandScale => {
                        let mut t = me.transform.borrow_mut();
                        let m = t.get_or_insert_with(Mat::new);
                        m.scale(xf * LogicDisplay::scaleStep, yf * LogicDisplay::scaleStep);
                        Draw::trans_set(m);
                    }
                    LogicDisplay::commandRotate => {
                        let mut t = me.transform.borrow_mut();
                        let m = t.get_or_insert_with(Mat::new);
                        m.rotate(p1f);
                        Draw::trans_set(m);
                    }
                    LogicDisplay::commandResetTransform => {
                        let mut t = me.transform.borrow_mut();
                        let m = t.get_or_insert_with(Mat::new);
                        m.idt();
                        Draw::trans_set(m);
                    }
                    _ => {}
                }
            }

            me.buffer.borrow_mut().as_mut().unwrap().end();
            Draw::proj_set(&m1);
            Draw::trans_set(&m2);
            Draw::reset();
        }));

        me.processing.set(false);
    }

    /// `rootDisplay` (this display for a plain `LogicDisplay`)
    pub fn root_of(this: &Rc<dyn Buildingc>) -> Rc<dyn Buildingc> {
        Self::of(&**this).root()
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        match me.transform.borrow().as_ref() {
            Some(t) => {
                write.bool(true);
                for v in t.val.iter() {
                    write.f(*v);
                }
            }
            None => write.bool(false),
        }
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);

        if revision >= 1 {
            let has_transform = read.bool();
            if has_transform {
                let mut t = arc_core::math::mat::Mat::new();
                for i in 0..t.val.len() {
                    t.val[i] = read.f();
                }
                *me.transform.borrow_mut() = Some(t);
            }
        }
    }

    /// `add()`
    pub fn add(this: &dyn Buildingc) {
        (Building::VT.add)(this);
        let me = Self::of(this);

        DISPLAYS.with(|d| {
            let mut d = d.borrow_mut();
            me.index.set(d.len() as i32);
            d.push(Rc::downgrade(&me.me()));
        });
    }

    /// `remove()`
    pub fn remove(this: &dyn Buildingc) {
        (Building::VT.remove)(this);
        let me = Self::of(this);

        let index = me.index.get();
        if index != -1 {
            DISPLAYS.with(|d| {
                let mut d = d.borrow_mut();
                if let Some(last) = d.last().and_then(|w| w.upgrade()) {
                    Self::of(&*last).index.set(index);
                }
                let last = d.pop();
                if let Some(last) = last {
                    if (index as usize) < d.len() {
                        d[index as usize] = last;
                    }
                }
            });
            me.index.set(-1);
        }
        if let Some(mut b) = me.buffer.borrow_mut().take() {
            b.dispose();
        }
    }
}

impl LDrawable for LogicDisplayBuild {
    /// `drawable(LExecutor exec)`
    fn drawable(&self, exec: &LExecutor) -> bool {
        let me = self.me();
        me.is_valid() && (exec.privileged || (std::ptr::eq(me.team(), exec.team) && !me.block().privileged.get()))
    }

    /// `draw(LongSeq graphicsBuffer)`
    fn draw(&self, graphics_buffer: &mut Vec<i64>) {
        // the commands of a tileable display go to its root (`rootDisplay.commands` in the Java subclasses)
        let mut commands = self.commands.borrow_mut();
        let added = (graphics_buffer.len() as i32).min(LExecutor::maxDisplayBuffer - commands.size());

        for c in graphics_buffer.iter().take(added.max(0) as usize) {
            commands.add_last(*c);
        }

        self.operations.set(self.operations.get() + 1);
    }
}

#[allow(dead_code)]
type _CmdUse = DisplayCmd;

arc_core::java_enum! {
    /// `LogicDisplay.GraphicsType`
    pub enum GraphicsType {
        clear,
        color,
        // virtual
        col,
        stroke,
        line,
        rect,
        lineRect,
        poly,
        linePoly,
        triangle,
        image,
        // note that this command actually only draws 1 character, unpacked in instruction
        print,
        translate,
        scale,
        rotate,
        reset,
    }
}

impl GraphicsType {
    /// `all`
    pub const all: &'static [GraphicsType] = <GraphicsType as arc_core::rt::java::JavaEnum>::ALL;
}

#[allow(unused_variables)]
impl LogicDisplay {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<LogicDisplay>().expect("ClassCastException: not a LogicDisplay");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_string(Stat::displaySize(), "@x@", &[&a.display_size.get(), &a.display_size.get()]);
    }

}
