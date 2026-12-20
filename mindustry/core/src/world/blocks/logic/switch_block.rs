// port of: Mindustry-160.8/core/src/mindustry/world/blocks/logic/SwitchBlock.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::{Buildingc, Bulletc};
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt, ConfigKind};
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

/// `SwitchBlock`
#[mindustry_attrs::loads]
pub struct SwitchBlock {
    pub block: Block,
    pub click_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    #[load("@-on")]
    pub on_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for SwitchBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(SwitchBlock, block, SwitchBlock::VT, unlockable);
crate::impl_block!(SwitchBlock, SwitchBlock::BVT);

impl SwitchBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.logic.SwitchBlock", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(SwitchBuild::create), can_break: |this, _| Self::accessible_of(this), ..Block::BVT };

    /// `accessible()`
    pub fn accessible_of(block: &dyn BlockT) -> bool {
        let state = Vars::state();
        !block.privileged.get() || state.rules.editor || state.rules.allow_edit_world_processors
    }

    /// The fields and the constructor body of `SwitchBlock(String name)`.
    pub fn new_part(name: &str) -> SwitchBlock {
        let this = SwitchBlock {
            block: Block::new_part(name),
            click_sound: RefCell::new(crate::gen_::Sounds::click()),
            on_region: RefCell::new(Default::default()),
        };
        this.configurable.set(true);
        this.update.set(true);
        this.draw_disabled.set(false);
        this.auto_reset_enabled.set(false);
        *this.configure_sound.borrow_mut() = crate::gen_::Sounds::none();
        this.group.set(crate::world::meta::block_group::BlockGroup::logic);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.config(ConfigKind::Bool, |entity, value| {
            if let JObj::Bool(b) = value {
                entity.set_enabled(*b);
            }
        });
        this
    }

    /// `SwitchBlock(String name)`
    pub fn new(name: &str) -> &'static SwitchBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `SwitchBlock.SwitchBuild`
pub struct SwitchBuild {
    pub building: Building,
    /// the outer block (`SwitchBlock.this`)
    pub outer: &'static dyn BlockT,
}

impl std::ops::Deref for SwitchBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(SwitchBuild, building, SwitchBuild::VT);

impl SwitchBuild {
    pub const VT: BuildingVt = BuildingVt {
        damage: Self::damage,
        can_pickup: |this| !this.block().privileged.get(),
        collide: |this, _| !this.block().privileged.get(),
        config: |this| Some(JObj::Bool(this.enabled())),
        config_tapped: Self::config_tapped,
        draw: Self::draw,
        version: |_| 1,
        read_revision: Self::read_revision,
        write: Self::write,
        simple_class_name: |_| "SwitchBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `SwitchBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> SwitchBuild {
        SwitchBuild { building: Building::new_part(), outer }
    }

    /// `new SwitchBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `configTapped()`
    pub fn config_tapped(this: &dyn Buildingc) -> bool {
        this.configure(Some(JObj::Bool(!this.enabled())));
        let sw = (this.block() as &dyn crate::ctype::content::ContentT).find_class::<SwitchBlock>().expect("ClassCastException: not a SwitchBlock");
        let sound = sw.click_sound.borrow().clone();
        if let Some(p) = this.as_posc() {
            sound.at_pos(p);
        }
        false
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (Building::VT.draw)(this);

        if this.enabled() {
            let sw = (this.block() as &dyn crate::ctype::content::ContentT).find_class::<SwitchBlock>().expect("ClassCastException: not a SwitchBlock");
            arc_core::graphics::g2d::draw::Draw::rect_region(&sw.on_region.borrow(), this.x(), this.y());
        }
    }

    /// `damage(float damage)`
    pub fn damage(this: &dyn Buildingc, damage: f32) {
        if this.block().privileged.get() {
            return;
        }
        (Building::VT.damage)(this, damage);
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        if revision == 1 {
            this.set_enabled(read.bool());
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.bool(this.enabled());
    }
}

#[allow(dead_code)]
type _BulletUse = dyn Bulletc;
