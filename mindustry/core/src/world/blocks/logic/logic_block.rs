// port of: Mindustry-160.8/core/src/mindustry/world/blocks/logic/LogicBlock.java

//! Port notes: the building owns its `LExecutor` (the executor only holds a `Weak` to the building); variable lookups by name
//! (`read`/`write` of another processor, possibly of itself while its own instruction runs) go through a snapshot of the
//! variable list (`vars_snapshot`) so that they never need the executor's `RefCell` (borrowed while it runs).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use arc_core::rt::jio::{DataInput, DataInputStream, DataOutput, DataOutputStream};
use arc_core::rt::zip::{DeflaterOutputStream, InflaterInputStream};
use arc_core::struct_::int_set::IntSet;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::core::world::World;
use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::gen_::{Buildingc, Bulletc};
use crate::io::type_io::{JObj, TypeIO};
use crate::logic::l_assembler::LAssembler;
use crate::logic::l_executor::LExecutor;
use crate::logic::l_readable::LReadable;
use crate::logic::l_var::{jobj_to_lvalue, lobj_to_jobj, LObj, LVarRef};
use crate::logic::l_writable::LWritable;
use crate::logic::ranged::Ranged;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt, ConfigKind};
use crate::world::blocks::construct_block::ConstructBuild;
use crate::gen_::building::{Building, BuildingVt};
use crate::world::tile::Tile;

/// `LogicBlock`
pub struct LogicBlock {
    pub block: Block,
    pub max_instruction_scale: Cell<i32>,
    pub instructions_per_tick: Cell<i32>,
    /// privileged only
    pub max_instructions_per_tick: Cell<i32>,
    pub range: Cell<f32>,
}

impl std::ops::Deref for LogicBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(LogicBlock, block, LogicBlock::VT, unlockable);
crate::impl_block!(LogicBlock, LogicBlock::BVT);

/// `LogicLink`
pub struct LogicLink {
    pub valid: bool,
    pub x: i32,
    pub y: i32,
    pub name: String,
    pub last_build: Option<Rc<dyn Buildingc>>,
    pub logic_var: Option<LVarRef>,
}

impl LogicLink {
    /// `LogicLink(int x, int y, String name, boolean valid)`
    pub fn new(x: i32, y: i32, name: String, valid: bool) -> LogicLink {
        LogicLink { valid, x, y, name, last_build: None, logic_var: None }
    }

    /// `trySet(LExecutor exec, Object value)`
    pub fn try_set(&mut self, exec: &mut LExecutor, value: Option<LObj>) {
        if let Some(v) = &self.logic_var {
            v.borrow_mut().setlink(value);
        } else {
            self.logic_var = exec.optional_var(&self.name);
            if let Some(v) = &self.logic_var {
                v.borrow_mut().setlink(value);
            }
        }
    }

    /// `copy()`
    pub fn copy(&self) -> LogicLink {
        LogicLink::new(self.x, self.y, self.name.clone(), self.valid)
    }
}

impl LogicBlock {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.logic.LogicBlock", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_place: Self::draw_place_vt,

        build_type: Some(LogicBuild::create),
        can_break: |this, _| Self::accessible_of(this),
        check_force_dark: |this, _| !Self::accessible_of(this),
        point_config: Self::point_config,
        ..Block::BVT
    };
    pub const maxByteLen: i32 = 1024 * 100;
    pub const maxCompressedLen: i32 = 16_000;
    pub const maxLinks: i32 = 6000;
    pub const maxNameLength: i32 = 32;

    /// `accessible()`
    pub fn accessible_of(block: &dyn BlockT) -> bool {
        let state = Vars::state();
        !block.privileged.get() || state.rules.editor || state.playtesting_map.is_some() || state.rules.allow_edit_world_processors
    }

    /// `accessible()`
    pub fn accessible(&self) -> bool {
        Self::accessible_of(self.this())
    }

    /// `getLinkName(Block block)`
    pub fn get_link_name(block: &dyn BlockT) -> String {
        let mut name = block.name.clone();
        if name.contains('-') {
            let split: Vec<&str> = name.split('-').collect();
            // filter out 'large' at the end of block names
            let last = split[split.len() - 1];
            name = if split.len() >= 2 && (last == "large" || arc_core::util::strings::Strings::can_parse_float(last)) {
                split[split.len() - 2].to_string()
            } else {
                last.to_string()
            };
        }
        name
    }

    /// `compress(String code, Seq<LogicLink> links)`
    pub fn compress_str(code: &str, links: &[LogicLink]) -> Vec<u8> {
        Self::compress(code.as_bytes(), links)
    }

    /// `compress(byte[] bytes, Seq<LogicLink> links)`
    pub fn compress(bytes: &[u8], links: &[LogicLink]) -> Vec<u8> {
        let run = || -> std::io::Result<Vec<u8>> {
            let mut stream = DataOutputStream::new(DeflaterOutputStream::new(Vec::new()));
            // current version of config format
            stream.write(1)?;
            // write string data
            stream.write_int(bytes.len() as i32)?;
            stream.write_bytes(bytes)?;
            stream.write_int(links.len() as i32)?;
            for link in links {
                stream.write_utf(&link.name)?;
                stream.write_short(link.x)?;
                stream.write_short(link.y)?;
            }
            stream.into_inner().close()
        };
        run().unwrap_or_else(|e| panic!("RuntimeException: {e}"))
    }

    /// `pointConfig(Object config, Cons<Point2> transformer)`
    pub fn point_config(_this: &dyn BlockT, config: Option<JObj>, transformer: &mut dyn FnMut(&mut arc_core::math::geom::point2::Point2)) -> Option<JObj> {
        if let Some(JObj::Bytes(data)) = &config {
            if data.len() as i32 <= Self::maxCompressedLen {
                let mut run = || -> std::io::Result<Vec<u8>> {
                    let mut stream = DataInputStream::new(InflaterInputStream::new(std::io::Cursor::new(data.clone())));
                    // discard version for now
                    stream.read_unsigned_byte()?;
                    let bytelen = stream.read_int()?;
                    if bytelen > Self::maxByteLen {
                        return Err(std::io::Error::other(format!("Logic data too long or malformed! Length: {bytelen}")));
                    }
                    let mut bytes = vec![0u8; bytelen.max(0) as usize];
                    stream.read_fully(&mut bytes)?;

                    let total = stream.read_int()?.min(Self::maxLinks);
                    let mut links = Vec::new();

                    for _ in 0..total {
                        let name = stream.read_utf()?;
                        let x = stream.read_short()?;
                        let y = stream.read_short()?;
                        let mut p = arc_core::math::geom::point2::Point2::new(x as i32, y as i32);
                        transformer(&mut p);
                        links.push(LogicLink::new(p.x, p.y, name, true));
                    }

                    Ok(Self::compress(&bytes, &links))
                };
                // error should not be logged
                if let Ok(out) = run() {
                    return Some(JObj::Bytes(out));
                }
            }
        }
        config
    }

    /// The fields and the constructor body of `LogicBlock(String name)`.
    pub fn new_part(name: &str) -> LogicBlock {
        let this = LogicBlock {
            block: Block::new_part(name),
            max_instruction_scale: Cell::new(5),
            instructions_per_tick: Cell::new(1),
            max_instructions_per_tick: Cell::new(40),
            range: Cell::new((8 * 10) as f32),
        };
        this.update.set(true);
        this.solid.set(true);
        this.configurable.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::logic);
        this.schematic_priority.set(5);
        this.ignore_resize_config.set(true);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this.env_enabled.set(crate::world::meta::env::Env::any);

        this.config(ConfigKind::Bytes, |build, value| {
            if !LogicBlock::accessible_of(build.block()) {
                return;
            }
            if let (JObj::Bytes(data), Some(l)) = (value, build.find_class::<LogicBuild>()) {
                l.read_compressed(data, true);
            }
        });

        this.config(ConfigKind::Str, |build, value| {
            if !LogicBlock::accessible_of(build.block()) || !build.block().privileged.get() {
                return;
            }
            if let (JObj::Str(data), Some(l)) = (value, build.find_class::<LogicBuild>()) {
                if (data.encode_utf16().count() as i32) < LogicBlock::maxNameLength {
                    *l.tag.borrow_mut() = Some(data.clone());
                }
            }
        });

        // `config(Character.class, ...)` (iconTag) is not registered: `TypeIO` cannot write a `Character`, so the config can never be sent;
        // `MapProcessorsDialog` sets `iconTag` directly.

        this.config(ConfigKind::Int, |build, value| {
            if !LogicBlock::accessible_of(build.block()) {
                return;
            }
            let (JObj::Int(pos), Some(entity)) = (value, build.find_class::<LogicBuild>()) else { return };
            // if there is no valid link in the first place, nobody cares
            let Some(lbuild) = Vars::world().build_pos(*pos) else { return };
            if !entity.valid_link(Some(&lbuild)) {
                return;
            }
            let (x, y) = (lbuild.tile_x(), lbuild.tile_y());
            let old_size = entity.links.borrow().len();

            {
                let mut exec = entity.executor.borrow_mut();
                let mut links = entity.links.borrow_mut();
                let mut kept = Vec::new();
                for mut l in links.drain(..) {
                    let same = Vars::world().build(l.x, l.y).is_some_and(|b| Rc::ptr_eq(&b, &lbuild));
                    if same {
                        l.try_set(&mut exec, None);
                    } else {
                        kept.push(l);
                    }
                }
                *links = kept;
            }

            if old_size > entity.links.borrow().len() {
                // check whether any were removed
                // re-enable the target when unlinking
                if lbuild.block().auto_reset_enabled.get() && lbuild.last_disabler().is_some_and(|d| std::ptr::addr_eq(Rc::as_ptr(&d), Rc::as_ptr(build))) {
                    lbuild.set_enabled(true);
                }
            } else {
                let mut link = LogicLink::new(x, y, entity.find_link_name(lbuild.block()), true);
                link.try_set(&mut entity.executor.borrow_mut(), Some(LObj::Building(lbuild.clone())));
                entity.links.borrow_mut().push(link);
            }

            entity.update_links();
        });

        this
    }

    /// `LogicBlock(String name)`
    pub fn new(name: &str) -> &'static LogicBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `LogicBlock.LogicBuild`
pub struct LogicBuild {
    pub building: Building,
    /// the outer block (`LogicBlock.this`)
    pub outer: &'static LogicBlock,
    /// logic "source code" as list of asm statements
    pub code: RefCell<String>,
    pub executor: RefCell<LExecutor>,
    pub accumulator: Cell<f32>,
    pub links: RefCell<Vec<LogicLink>>,
    pub link_map: RefCell<Option<HashMap<String, i32>>>,
    pub checked_duplicates: Cell<bool>,
    pub ipt: Cell<i32>,
    /// Display name, for convenience. This is currently only available for world processors.
    pub tag: RefCell<Option<String>>,
    pub icon_tag: Cell<u16>,
    pub links_var: RefCell<Option<LVarRef>>,
    /// Block of code to run after load.
    pub load_block: RefCell<Option<Box<dyn FnOnce()>>>,
    /// the executor's variables, readable while the executor is running
    vars_snapshot: RefCell<Vec<LVarRef>>,
    /// The same for `executor.links`.
    links_snapshot: RefCell<Vec<Rc<dyn Buildingc>>>,
    var_index: RefCell<Option<HashMap<String, usize>>>,
}

impl std::ops::Deref for LogicBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LogicBuild, building, LogicBuild::VT);

thread_local! {
    static USED_BUILDINGS: RefCell<IntSet> = RefCell::new(IntSet::new());
}

impl LogicBuild {
    pub const VT: BuildingVt = BuildingVt {
        get_cursor: |this| if !Self::of(this).outer.accessible() { arc_core::graphics_class::SystemCursor::arrow } else { (Building::VT.get_cursor)(this) },
        as_ranged: |this| Some(Self::of(this)),
        as_readable: |this| Some(Self::of(this)),
        as_writable: |this| Some(Self::of(this)),
        collide: Self::collide,
        damage: Self::damage,
        remove_from_proximity: Self::remove_from_proximity,
        can_pickup: |_| false,
        update_tile: Self::update_tile,
        config: Self::config,
        should_show_configure: |this, _| Self::of(this).outer.accessible(),
        displayable: |this| Self::of(this).outer.accessible(),
        build_configuration: Self::build_configuration,
        on_configure_build_tapped: Self::on_configure_build_tapped,
        draw_configure: Self::draw_configure,
        draw_select: Self::draw_select_vt,
        version: |_| 5,
        write: Self::write,
        read_revision: Self::read_revision,
        after_read_all: Self::after_read_all,
        simple_class_name: |_| "LogicBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `LogicBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LogicBuild {
        let c: &'static dyn ContentT = outer;
        let outer = c.find_class::<LogicBlock>().expect("ClassCastException: not a LogicBlock");
        let mut executor = LExecutor::new();
        executor.privileged = outer.privileged.get();
        LogicBuild {
            building: Building::new_part(),
            outer,
            code: RefCell::new(String::new()),
            executor: RefCell::new(executor),
            accumulator: Cell::new(0.0),
            links: RefCell::new(Vec::new()),
            link_map: RefCell::new(None),
            checked_duplicates: Cell::new(false),
            ipt: Cell::new(outer.instructions_per_tick.get()),
            tag: RefCell::new(None),
            icon_tag: Cell::new(0),
            links_var: RefCell::new(None),
            load_block: RefCell::new(None),
            vars_snapshot: RefCell::new(Vec::new()),
            links_snapshot: RefCell::new(Vec::new()),
            var_index: RefCell::new(None),
        }
    }

    /// `new LogicBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        let b: Rc<dyn Buildingc> = Building::new_rc(Self::new_part(outer));
        // `executor.build = this`
        Self::of(&*b).executor.borrow_mut().build = Some(Rc::downgrade(&b));
        b
    }

    /// `(LogicBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LogicBuild {
        this.find_class::<LogicBuild>().expect("ClassCastException: not a LogicBuild")
    }

    fn privileged(&self) -> bool {
        self.outer.privileged.get()
    }

    /// `this` as a building handle
    fn me(&self) -> Rc<dyn Buildingc> {
        self.building.self_ref.borrow().upgrade().expect("NullPointerException: building")
    }

    /// `readCompressed(byte[] data, boolean relative)`
    pub fn read_compressed(&self, data: &[u8], relative: bool) {
        let run = || -> std::io::Result<()> {
            let mut stream = DataInputStream::new(InflaterInputStream::new(std::io::Cursor::new(data.to_vec())));

            let version = stream.read_unsigned_byte()?;
            let bytelen = stream.read_int()?;
            if bytelen > LogicBlock::maxByteLen {
                return Err(std::io::Error::other(format!("Malformed logic data! Length: {bytelen}")));
            }
            let mut bytes = vec![0u8; bytelen.max(0) as usize];
            stream.read_fully(&mut bytes)?;

            self.links.borrow_mut().clear();

            let total = stream.read_int()?.min(LogicBlock::maxLinks);

            if version == 0 {
                // old version just had links, ignore those
                for _ in 0..total {
                    stream.read_int()?;
                }
            } else {
                USED_BUILDINGS.with(|u| u.borrow_mut().clear());
                for _ in 0..total {
                    let mut name = stream.read_utf()?;
                    let mut x = stream.read_short()? as i32;
                    let mut y = stream.read_short()? as i32;

                    if relative {
                        x += self.me().tile_x();
                        y += self.me().tile_y();
                    }
                    // `short x += int` wraps to 16 bits in Java
                    let (x, y) = (x as i16 as i32, y as i16 as i32);

                    if let Some(build) = Vars::world().build(x, y) {
                        if !USED_BUILDINGS.with(|u| u.borrow_mut().add(build.id())) {
                            continue;
                        }

                        let best_name = LogicBlock::get_link_name(build.block());
                        if !name.starts_with(&best_name) {
                            name = self.find_link_name(build.block());
                        }
                    }

                    self.links.borrow_mut().push(LogicLink::new(x, y, name, false));
                }
            }

            self.update_code(&arc_core::rt::charset::Charset::Utf8.decode(&bytes));
            Ok(())
        };
        // invalid logic doesn't matter here
        let _ = run();
    }

    /// `findLinkName(Block block)`
    pub fn find_link_name(&self, block: &dyn BlockT) -> String {
        let bname = LogicBlock::get_link_name(block);
        let links = self.links.borrow();
        let mut taken = arc_core::struct_::bits::Bits::with_bits(links.len() as i32);
        let mut max = 1;
        for others in links.iter() {
            if others.name.starts_with(&bname) {
                let num = &others.name[bname.len()..];
                // ignore failed parsing, it isn't relevant
                if let Ok(val) = arc_core::rt::java::parse_int(num, 10) {
                    taken.set(val);
                    max = max.max(val);
                }
            }
        }

        let mut outnum = 0;
        for i in 1..max + 2 {
            if !taken.get(i) {
                outnum = i;
                break;
            }
        }
        format!("{bname}{outnum}")
    }

    /// `updateCode(String str)`
    pub fn update_code(&self, str_: &str) {
        self.update_code_full(Some(str_), false, None);
    }

    /// `updateCode(String str, boolean keep, Cons<LAssembler> assemble)`
    pub fn update_code_full(&self, str_: Option<&str>, keep: bool, assemble: Option<&dyn Fn(&LAssembler)>) {
        *self.link_map.borrow_mut() = None;

        let Some(str_) = str_ else { return };
        *self.code.borrow_mut() = str_.to_string();

        let run = || -> Result<(), ()> {
            // create assembler to store extra variables
            let asm = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| LAssembler::assemble(str_, self.privileged()))).map_err(|_| ())?;

            // store connections
            for link in self.links.borrow_mut().iter_mut() {
                let b = Vars::world().build(link.x, link.y);
                link.valid = self.valid_link(b.as_ref());
                if link.valid {
                    link.logic_var = Some(asm.put_const_obj(&link.name, b.map(LObj::Building)));
                }
            }

            let mut executor = self.executor.borrow_mut();

            // store link objects
            let mut links_vec: Vec<Rc<dyn Buildingc>> = Vec::new();
            executor.link_ids.clear();
            for link in self.links.borrow().iter() {
                if link.valid {
                    if let Some(build) = Vars::world().build(link.x, link.y) {
                        executor.link_ids.add(build.id());
                        links_vec.push(build);
                    }
                }
            }
            let n_links = self.links.borrow().iter().filter(|l| l.valid).count();
            *self.links_snapshot.borrow_mut() = links_vec.clone();
            executor.links = links_vec;

            *self.links_var.borrow_mut() = Some(asm.put_const_num("@links", n_links as f64));
            asm.put_const_num("@ipt", self.outer.instructions_per_tick.get() as f64);

            let mut old_unit: Option<LObj> = None;

            if keep {
                old_unit = executor.unit.as_ref().and_then(|u| u.borrow().objval.clone());

                // store any older variables
                for var in executor.vars.iter() {
                    if !var.borrow().constant {
                        if let Some(dest) = asm.get_var(&var.borrow().name) {
                            if !dest.borrow().constant {
                                let v = var.borrow().clone();
                                dest.borrow_mut().set(&v);
                            }
                        }
                    }
                }
            }

            // inject any extra variables
            if let Some(assemble) = assemble {
                assemble(&asm);

                if old_unit.is_none() {
                    if let Some(u) = asm.get_var("@unit") {
                        if let Some(LObj::Entity(e)) = &u.borrow().objval {
                            if e.as_unitc().is_some() {
                                old_unit = Some(LObj::Entity(e.clone()));
                            }
                        }
                    }
                }
            }

            asm.get_var("@this").unwrap().borrow_mut().setconst(Some(LObj::Building(self.me())));
            asm.put_const_num("@thisx", World::conv(self.me().x()) as f64);
            asm.put_const_num("@thisy", World::conv(self.me().y()) as f64);

            executor.load(&asm);
            {
                let unit = executor.unit.clone().unwrap();
                let mut u = unit.borrow_mut();
                u.objval = old_unit;
                u.isobj = true;
            }
            Ok(())
        };

        if run().is_err() {
            // handle malformed code and replace it with nothing
            *self.code.borrow_mut() = String::new();
            let asm = LAssembler::assemble("", self.privileged());
            self.executor.borrow_mut().load(&asm);
        }
        self.refresh_snapshot();
    }

    fn refresh_snapshot(&self) {
        *self.vars_snapshot.borrow_mut() = self.executor.borrow().vars.clone();
        *self.var_index.borrow_mut() = None;
    }

    /// `executor.optionalVar(String name)` that works while the executor is running
    fn optional_var(&self, name: &str) -> Option<LVarRef> {
        let mut idx = self.var_index.borrow_mut();
        let map = idx.get_or_insert_with(|| self.vars_snapshot.borrow().iter().enumerate().map(|(i, v)| (v.borrow().name.clone(), i)).collect());
        map.get(name).map(|i| self.vars_snapshot.borrow()[*i].clone())
    }

    /// `collide(Bullet other)`: editor-only processors cannot be damaged or destroyed
    pub fn collide(this: &dyn Buildingc, _other: &Rc<dyn Bulletc>) -> bool {
        let me = Self::of(this);
        !me.privileged() || me.outer.destructible.get()
    }

    /// `damage(float damage)`
    pub fn damage(this: &dyn Buildingc, damage: f32) {
        let me = Self::of(this);
        if !me.privileged() || me.outer.destructible.get() {
            (Building::VT.damage)(this, damage);
        }
    }

    /// `removeFromProximity()`
    pub fn remove_from_proximity(this: &dyn Buildingc) {
        (Building::VT.remove_from_proximity)(this);
        let me = Self::of(this);
        let links = me.links_snapshot.borrow().clone();
        for link in links.iter() {
            if !link.enabled() && link.last_disabler().is_some_and(|d| std::ptr::addr_eq(Rc::as_ptr(&d), this as *const dyn Buildingc)) {
                link.set_enabled(true);
            }
        }
    }

    /// `checkReadCode()`
    pub fn check_read_code(&self) {
        let block = self.load_block.borrow_mut().take();
        if let Some(b) = block {
            b();
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        me.check_read_code();

        me.executor.borrow_mut().team = this.team();

        if !me.checked_duplicates.get() {
            me.checked_duplicates.set(true);
            let mut removal = IntSet::new();
            let mut links = me.links.borrow_mut();
            let mut kept = Vec::new();
            for link in links.drain(..) {
                let dup = match Vars::world().build(link.x, link.y) {
                    Some(build) => !removal.add(build.id()),
                    None => false,
                };
                if !dup {
                    kept.push(link);
                }
            }
            *links = kept;
        }

        // check for previously invalid links to add after configuration
        let mut changed = false;
        let mut updates = true;
        while updates {
            updates = false;

            let n = me.links.borrow().len();
            for i in 0..n {
                let (lx, ly) = {
                    let links = me.links.borrow();
                    (links[i].x, links[i].y)
                };
                let cur = Vars::world().build(lx, ly);
                let valid = me.valid_link(cur.as_ref());
                let (l_valid, last_build) = {
                    let links = me.links.borrow();
                    (links[i].valid, links[i].last_build.clone())
                };
                let last_block = last_build.as_ref().map(|b| b.block());

                if last_build.is_none() {
                    me.links.borrow_mut()[i].last_build = cur.clone();
                }

                let same_last = match (&last_build, &cur) {
                    (None, _) => true,
                    (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                    (Some(_), None) => false,
                };
                if valid != l_valid || !same_last {
                    changed = true;
                    {
                        let mut links = me.links.borrow_mut();
                        let mut exec = me.executor.borrow_mut();
                        let l = &mut links[i];
                        l.last_build = cur.clone();
                        l.valid = valid;
                        l.try_set(&mut exec, None); // always clear old variable, it may get a new name
                    }

                    if valid {
                        let cur = cur.unwrap();
                        let name_now = me.links.borrow()[i].name.clone();
                        let reassign = match last_block {
                            Some(lb) => !std::ptr::addr_eq(cur.block() as *const dyn BlockT, lb as *const dyn BlockT),
                            // links don't store the type of block they used to be in saves, so when a link becomes valid, the only way to make sure the name is correct is an expensive string startsWith check
                            None => !name_now.starts_with(&LogicBlock::get_link_name(cur.block())),
                        };
                        if reassign {
                            {
                                let mut links = me.links.borrow_mut();
                                links[i].logic_var = None; // name was reassigned because block type changed, the old cached logic var is no longer relevant
                                links[i].name = String::new();
                            }
                            let new_name = me.find_link_name(cur.block());
                            me.links.borrow_mut()[i].name = new_name;
                        }

                        // remove redundant links
                        {
                            let mut links = me.links.borrow_mut();
                            let mut exec = me.executor.borrow_mut();
                            let mut kept = Vec::new();
                            for (j, mut o) in links.drain(..).enumerate() {
                                let remove = j != i && Vars::world().build(o.x, o.y).is_some_and(|b| Rc::ptr_eq(&b, &cur));
                                if remove {
                                    o.try_set(&mut exec, None); // clear value when removing the link
                                } else {
                                    kept.push(o);
                                }
                            }
                            // the index of the current link may have shifted
                            *links = kept;
                        }

                        // set the newly assigned building value
                        {
                            let mut links = me.links.borrow_mut();
                            let mut exec = me.executor.borrow_mut();
                            if let Some(l) = links.iter_mut().find(|l| l.x == lx && l.y == ly) {
                                l.try_set(&mut exec, Some(LObj::Building(cur.clone())));
                            }
                        }

                        // break to prevent concurrent modification
                        updates = true;
                        break;
                    }
                }
            }
        }

        if changed {
            me.update_links();
        }

        if Vars::state().rules.disable_world_processors && me.privileged() {
            return;
        }

        if this.enabled() && me.executor.borrow().initialized() {
            let ipt = me.ipt.get();
            if me.accumulator.get() > (me.outer.max_instruction_scale.get() * ipt) as f32 {
                me.accumulator.set((me.outer.max_instruction_scale.get() * ipt) as f32);
            }

            while me.accumulator.get() >= 1.0 {
                {
                    let mut exec = me.executor.borrow_mut();
                    exec.run_once();
                    if exec.yield_ {
                        exec.yield_ = false;
                        break;
                    }
                }
                me.accumulator.set(me.accumulator.get() - 1.0);
            }

            // Do not move in front of the loop, otherwise the curTime accumulated in WaitI
            // may get out of sync with the accumulator increase. (`ipt` is read again: `setrate` can have changed it)
            me.accumulator.set(me.accumulator.get() + this.edelta() * me.ipt.get() as f32);
        }
    }

    /// `updateLinks()`
    pub fn update_links(&self) {
        let Some(links_var) = self.links_var.borrow().clone() else { return };

        let mut exec = self.executor.borrow_mut();
        let mut builds: Vec<Rc<dyn Buildingc>> = Vec::new();
        exec.link_ids.clear();
        let mut valids = 0;
        for link in self.links.borrow().iter() {
            if link.valid {
                valids += 1;
                if let Some(build) = Vars::world().build(link.x, link.y) {
                    exec.link_ids.add(build.id());
                    builds.push(build);
                }
            }
        }
        *self.links_snapshot.borrow_mut() = builds.clone();
        exec.links = builds;
        links_var.borrow_mut().numval = valids as f64;
    }

    /// `optionalLink(String name)`
    pub fn optional_link(&self, name: &str) -> Option<Rc<dyn Buildingc>> {
        let last = name.chars().last()?;
        // Quick check the name can even be a link to avoid building/using the map needlessly
        if !last.is_ascii_digit() {
            return None;
        }

        let mut map = self.link_map.borrow_mut();
        let links = self.links.borrow();
        let map = map.get_or_insert_with(|| links.iter().enumerate().map(|(i, l)| (l.name.clone(), i as i32)).collect());

        let index = map.get(name).copied().unwrap_or(-1);
        if index >= 0 && (index as usize) < links.len() && links[index as usize].valid { links[index as usize].last_build.clone() } else { None }
    }

    /// `relativeConnections()`
    pub fn relative_connections(&self) -> Vec<LogicLink> {
        self.links
            .borrow()
            .iter()
            .map(|l| {
                let mut c = l.copy();
                c.x -= self.me().tile_x();
                c.y -= self.me().tile_y();
                c
            })
            .collect()
    }

    /// `config()`
    pub fn config(this: &dyn Buildingc) -> Option<JObj> {
        let me = Self::of(this);
        Some(JObj::Bytes(LogicBlock::compress_str(&me.code.borrow(), &me.relative_connections())))
    }

    /// `drawConfigure()`
    pub fn draw_configure(this: &dyn Buildingc) {
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        (Building::VT.draw_configure)(this);
        let me = Self::of(this);
        let ts = Vars::tilesize as f32;

        if !me.privileged() {
            Drawf::circles(this.x(), this.y(), me.outer.range.get());
        }

        let links: Vec<LogicLink> = me.links.borrow().iter().map(|l| l.copy()).collect();
        for l in &links {
            let build = Vars::world().build(l.x, l.y);
            if me.valid_link(build.as_ref()) {
                let b = build.unwrap();
                Drawf::square_color(b.x(), b.y(), b.block().size.get() as f32 * ts / 2.0 + 1.0, Pal::place);
            }
        }

        // draw top text on separate layer
        for l in &links {
            let build = Vars::world().build(l.x, l.y);
            if me.valid_link(build.as_ref()) {
                let b = build.unwrap();
                b.block().draw_place_text(&l.name, b.tile_x(), b.tile_y(), true);
            }
        }
    }

    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::graphics::drawf::Drawf;
        let me = Self::of(this);
        if !me.outer.accessible() {
            return;
        }

        let me_ptr = this as *const dyn Buildingc as *const ();
        crate::gen_::Groups::unit().each(|u| {
            let ctrl = u.controller();
            if let Some(ai) = (*ctrl).controller_any().downcast_ref::<crate::ai::types::logic_ai::LogicAI>() {
                if ai.controller.borrow().as_ref().is_some_and(|c| std::ptr::eq(&**c as *const dyn Buildingc as *const (), me_ptr)) {
                    Drawf::square_rotation(u.x(), u.y(), u.hit_size(), u.rotation() + 45.0);
                }
            }
        });

        // draw tag over processor (world processor only)
        let tag = me.tag.borrow().clone();
        if let Some(tag) = tag.filter(|t| !(Vars::renderer().pixelate.get() || !me.privileged() || t.is_empty())) {
            use arc_core::graphics::g2d::{draw::Draw, glyph_layout::GlyphLayout};
            use arc_core::scene::ui::layout::scl::Scl;
            use arc_core::util::align::Align;
            let font = crate::ui::fonts::Fonts::outline();
            let mut l = GlyphLayout::new();
            let ints = font.uses_integer_positions();
            font.get_data().set_scale(1.0 / 4.0 / Scl::scl1());
            font.set_use_integer_positions(false);

            l.set_text_wrap(&font, &tag, &arc_core::graphics::color::Color::white, 90.0, Align::left, true);
            let offset = 1.0;

            Draw::color();
            font.set_color_rgba(1.0, 1.0, 1.0, 0.5);
            font.draw_wrap(&tag, this.x() - l.width / 2.0, this.y() + Vars::tilesize as f32 + 2.0 - offset, 90.0, Align::left, true);
            font.set_use_integer_positions(ints);

            font.get_data().set_scale(1.0);
        }

        if me.icon_tag.get() != 0 {
            if let Some(name) = crate::ui::fonts::Fonts::unicode_to_name(me.icon_tag.get() as i32) {
                let icon = crate::ui::fonts::Fonts::get_large_icon(&name);
                if icon.found() {
                    let ts = Vars::tilesize as f32;
                    arc_core::graphics::g2d::draw::Draw::alpha(0.5);
                    arc_core::graphics::g2d::draw::Draw::rect_wh(&icon, this.x(), this.y(), ts, ts / icon.ratio());
                    arc_core::graphics::g2d::draw::Draw::color();
                }
            }
        }
    }

    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        let Some(b) = this.rc_buildingc() else { return };
        table.button_icon_style(crate::gen_::Icon::pencil(), crate::ui::styles::Styles::cleari(), Rc::new(move || Self::of(&*b).show_edit_dialog(false))).size(40.0);
    }

    /// `showEditDialog(boolean forceEditor)`
    pub fn show_edit_dialog(&self, force_editor: bool) {
        let me = self.me();
        let Some(b) = me.rc_buildingc() else { return };
        let (vars, build) = (self.executor.borrow().vars.clone(), Rc::downgrade(&b));
        let dialog = Vars::ui().logic.borrow().clone();
        let Some(dialog) = dialog else { return };
        let code = self.code.borrow().clone();
        dialog.show(
            &code,
            vars,
            Some(build),
            self.privileged(),
            Rc::new(move |code| {
                let me = Self::of(&*b);
                let prev = Vars::state().rules.editor;
                // this is a hack to allow configuration to work correctly in the editor for privileged processors
                if force_editor {
                    Vars::state().rules.editor = true;
                }
                let bytes = LogicBlock::compress_str(&code, &me.relative_connections());
                if bytes.len() as i32 > LogicBlock::maxCompressedLen {
                    Vars::ui().show_error_message(&arc_core::core::Core::bundle().format("logic.error.toolong", &[LogicBlock::maxCompressedLen.into(), (bytes.len() as i32).into()]));
                } else {
                    b.configure(Some(JObj::Bytes(bytes)));
                    Vars::state().rules.editor = prev;
                }
            }),
        );
    }

    /// `onConfigureBuildTapped(Building other)`
    pub fn on_configure_build_tapped(this: &dyn Buildingc, other: &Rc<dyn Buildingc>) -> bool {
        let me = Self::of(this);
        let same = this.rc_buildingc().is_some_and(|b| Rc::ptr_eq(&b, other));
        if same || !me.outer.accessible() {
            this.deselect();
            return false;
        }

        if me.valid_link(Some(other)) {
            this.configure(Some(JObj::Int(other.pos())));
            return false;
        }

        (Building::VT.on_configure_build_tapped)(this, other)
    }

    /// `validLink(Building other)`
    pub fn valid_link(&self, other: Option<&Rc<dyn Buildingc>>) -> bool {
        let Some(other) = other else { return false };
        let privileged = self.privileged();
        other.is_valid()
            && (privileged || (!other.block().privileged.get() && std::ptr::eq(other.team(), self.me().team()) && other.within_pos(&*self.me(), self.outer.range.get() + (other.block().size.get() * Vars::tilesize) as f32 / 2.0)))
            && !(privileged && !Vars::state().rules.world_processor_player_link && std::ptr::eq(other.team(), Vars::state().rules.default_team))
            && other.find_class::<ConstructBuild>().is_none()
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);

        let compressed = LogicBlock::compress_str(&me.code.borrow(), &me.links.borrow());
        write.i(compressed.len() as i32);
        write.b_all(&compressed);

        let exec = me.executor.borrow();
        let unit_val = exec.unit.as_ref().and_then(|u| u.borrow().objval.clone());
        let write_unit = unit_val.is_some();

        // only write non-null values; constants cannot be contained in executor.vars
        let count = exec.vars.iter().filter(|v| {
            let v = v.borrow();
            !(v.isobj && v.objval.is_none())
        }).count() as i32
            + if write_unit { 1 } else { 0 };

        write.i(count);

        // the unit is technically a constant that isn't the variable pool, so write that separately
        if write_unit {
            write.str("@unit");
            TypeIO::write_object(write, lobj_to_jobj(unit_val.as_ref()).as_ref());
        }

        for v in exec.vars.iter() {
            let v = v.borrow();
            // null is the default variable value, so waste no time serializing that
            if v.isobj && v.objval.is_none() {
                continue;
            }

            // write the name and the object value
            write.str(&v.name);

            if v.isobj {
                TypeIO::write_object(write, lobj_to_jobj(v.objval.as_ref()).as_ref());
            } else {
                TypeIO::write_object(write, Some(&JObj::Double(v.numval)));
            }
        }

        // no memory
        write.i(0);

        if me.privileged() {
            write.s(arc_core::math::mathf::Mathf::clamp_int(me.ipt.get(), 1, me.outer.max_instructions_per_tick.get()));
        } else {
            write.s(if me.ipt.get() == me.outer.instructions_per_tick.get() { 0 } else { arc_core::math::mathf::Mathf::clamp_int(me.ipt.get(), 1, me.outer.instructions_per_tick.get()) });
        }

        TypeIO::write_string(write, me.tag.borrow().as_deref());
        write.s(me.icon_tag.get() as i16 as i32);

        let mut wait_indices: Vec<i32> = Vec::new();
        let mut wait_values: Vec<f32> = Vec::new();
        for (i, ins) in exec.instructions.iter().enumerate() {
            if let Some(wait) = ins.as_wait() {
                wait_values.push(wait.cur_time.get());
                wait_indices.push(i as i32);
            }
        }

        write.s(wait_indices.len() as i32);
        for i in 0..wait_indices.len() {
            write.s(wait_indices[i]);
            write.f(wait_values[i]);
        }

        write.f(me.accumulator.get());
    }

    /// `afterReadAll()`
    pub fn after_read_all(this: &dyn Buildingc) {
        Self::of(this).check_read_code();
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);

        if revision >= 1 {
            let compl = read.i();
            let bytes = read.b_len(compl);
            me.read_compressed(&bytes, false);
        } else {
            *me.code.borrow_mut() = read.str();
            me.links.borrow_mut().clear();
            let total = read.s();
            for _ in 0..total {
                read.i();
            }
        }

        let varcount = read.i();

        // variables need to be temporarily stored in an array until they can be used
        let mut names: Vec<String> = Vec::new();
        let mut values: Vec<Option<JObj>> = Vec::new();

        for _ in 0..varcount {
            let name = read.str();
            let value = TypeIO::read_object_boxed(read, true);

            names.push(name);
            values.push(value);
        }

        let memory = read.i();
        // skip memory, it isn't used anymore
        read.skip(memory * 8);

        if me.privileged() && revision >= 2 {
            me.ipt.set(arc_core::math::mathf::Mathf::clamp_int(read.s() as i32, 1, me.outer.max_instructions_per_tick.get()));
        }

        if !me.privileged() && revision >= 5 {
            let ipt_r = read.s();
            if ipt_r != 0 {
                me.ipt.set(arc_core::math::mathf::Mathf::clamp_int(ipt_r as i32, 1, me.outer.instructions_per_tick.get()));
            }
        }

        if revision >= 3 {
            *me.tag.borrow_mut() = TypeIO::read_string(read);
            me.icon_tag.set(read.us() as u16);
        }

        let mut wait_indices: Vec<i32> = Vec::new();
        let mut wait_values: Vec<f32> = Vec::new();

        // read wait times into list for processing once the asm is loaded
        if revision >= 4 {
            let waits = read.us();
            for _ in 0..waits {
                let index = read.us();
                let value = read.f();

                wait_indices.push(index);
                wait_values.push(value);
            }

            me.accumulator.set(read.f());
        }

        let weak = Rc::downgrade(&this.rc_buildingc().expect("rc"));
        *me.load_block.borrow_mut() = Some(Box::new(move || {
            let Some(b) = weak.upgrade() else { return };
            let me = LogicBuild::of(&*b);
            let code = me.code.borrow().clone();
            me.update_code_full(
                Some(&code),
                false,
                Some(&|asm: &LAssembler| {
                    // load up the variables that were stored
                    for i in 0..varcount as usize {
                        if let Some(var) = asm.get_var(&names[i]) {
                            let (constant, is_unit) = {
                                let v = var.borrow();
                                (v.constant, v.name == "@unit")
                            };
                            if !constant || is_unit {
                                let mut v = var.borrow_mut();
                                match jobj_to_lvalue(values[i].clone()) {
                                    Ok(num) => {
                                        v.numval = num;
                                        v.isobj = false;
                                    }
                                    Err(obj) => {
                                        v.objval = obj;
                                        v.isobj = true;
                                    }
                                }
                            }
                        }
                    }

                    // wait times can only be applied once the instructions are loaded and exist
                    let instructions = asm.instructions.borrow();
                    for i in 0..wait_indices.len() {
                        let wait_index = wait_indices[i];
                        if wait_index >= 0 && (wait_index as usize) < instructions.len() {
                            if let Some(wait) = instructions[wait_index as usize].as_wait() {
                                wait.cur_time.set(wait_values[i]);
                            }
                        }
                    }
                }),
            );
        }));
    }
}

impl Ranged for LogicBuild {
    /// `range()`
    fn range(&self) -> f32 {
        self.outer.range.get()
    }
}

impl LReadable for LogicBuild {
    /// `readable(LExecutor exec)`
    fn readable(&self, exec: &LExecutor) -> bool {
        self.me().is_valid() && (exec.privileged || (std::ptr::eq(self.me().team(), exec.team) && !self.outer.privileged.get()))
    }

    /// `read(LVar position, LVar output)`
    fn read(&self, position: &LVarRef, output: &LVarRef) {
        let pos = position.borrow().clone();
        if let (true, Some(LObj::Str(var_name))) = (pos.isobj, &pos.objval) {
            let Some(ret) = self.optional_var(var_name) else {
                output.borrow_mut().setobj(self.optional_link(var_name).map(LObj::Building));
                return;
            };

            if output.borrow().constant {
                return;
            }
            let r = ret.borrow().clone();
            output.borrow_mut().set(&r);
        } else {
            let index = pos.numi();
            // (a processor can read its own links)
            let link = if index >= 0 { self.links_snapshot.borrow().get(index as usize).cloned() } else { None };
            output.borrow_mut().setobj(link.map(LObj::Building));
        }
    }
}

impl LWritable for LogicBuild {
    /// `writable(LExecutor exec)`
    fn writable(&self, exec: &LExecutor) -> bool {
        self.readable(exec)
    }

    /// `write(LVar position, LVar value)`
    fn write(&self, position: &LVarRef, value: &LVarRef) {
        let pos = position.borrow().clone();
        if let (true, Some(LObj::Str(var_name))) = (pos.isobj, &pos.objval) {
            let Some(at) = self.optional_var(var_name) else { return };
            if at.borrow().constant {
                return;
            }
            let v = value.borrow().clone();
            at.borrow_mut().set(&v);
        }
    }
}

// the Java `Tile` import is kept for the config closures' signatures
#[allow(dead_code)]
type _TileUse = Tile;

#[allow(unused_variables)]
impl LogicBlock {

    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<LogicBlock>().expect("ClassCastException: not a LogicBlock");
        if this_.privileged.get() {
            return;
        }
        let ts = crate::vars::Vars::tilesize as f32;
        crate::graphics::drawf::Drawf::circles(x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get(), this_.range.get());
    }

}

#[allow(unused_variables)]
impl LogicBlock {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<LogicBlock>().expect("ClassCastException: not a LogicBlock");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        if !a.privileged.get() {
            stats.add_num(Stat::linkRange(), a.range.get() / 8.0, StatUnit::blocks());
            stats.add_num(Stat::instructions(), a.instructions_per_tick.get() * 60, StatUnit::perSecond());
        }
    }

}
