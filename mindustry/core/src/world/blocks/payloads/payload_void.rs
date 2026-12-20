// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/PayloadVoid.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::blocks::payloads::payload_block::{PayloadBlockBuild, PayloadBlockBuildVt};
use std::cell::{Cell, RefCell};

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::payload_block::PayloadBlock;

/// `PayloadVoid`
pub struct PayloadVoid {
    pub payload_block: PayloadBlock,
    pub incinerate_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub incinerate_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
}

impl std::ops::Deref for PayloadVoid {
    type Target = PayloadBlock;

    fn deref(&self) -> &PayloadBlock {
        &self.payload_block
    }
}

crate::impl_content!(PayloadVoid, payload_block, PayloadVoid::VT, unlockable);
crate::impl_block!(PayloadVoid, PayloadVoid::BVT);

impl PayloadVoid {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.payloads.PayloadVoid", ..PayloadBlock::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(PayloadVoidBuild::create),  icons: Self::icons_vt, ..PayloadBlock::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<PayloadVoid>().expect("ClassCastException: not a PayloadVoid");
        vec![this.block().region.borrow().clone(), b.payload_block.top_region.borrow().clone()]
    }

    /// The fields and the constructor body of `PayloadVoid(String name)`.
    pub fn new_part(name: &str) -> PayloadVoid {
        let this = PayloadVoid {
            payload_block: PayloadBlock::new_part(name),
            incinerate_effect: Cell::new(crate::content::fx::Fx::blast_explosion().this()),
            incinerate_sound: RefCell::new(crate::gen_::Sounds::unitExplode1()),
        };
        this.outputs_payload.set(false);
        this.accepts_payload.set(true);
        this.update.set(true);
        this.rotate.set(false);
        this.size.set(3);
        this.payload_speed.set(1.2);
        this.clip_size.set(120.0);
        this
    }

    /// `PayloadVoid(String name)`
    pub fn new(name: &str) -> &'static PayloadVoid {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `PayloadVoid.PayloadVoidBuild`
pub struct PayloadVoidBuild {
    pub payload_block_build: PayloadBlockBuild,
    /// the outer block (`PayloadVoid.this`)
    pub outer: &'static PayloadVoid,
}

impl std::ops::Deref for PayloadVoidBuild {
    type Target = PayloadBlockBuild;

    fn deref(&self) -> &PayloadBlockBuild {
        &self.payload_block_build
    }
}

crate::gen_::building::impl_building!(PayloadVoidBuild, payload_block_build, PayloadVoidBuild::VT);

impl PayloadVoidBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        simple_class_name: |_| "PayloadVoidBuild".to_string(),
        ..PayloadBlockBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let o = Self::of(this).outer;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());

        // draw input
        for i in 0..4 {
            if PayloadBlockBuild::blends(this, i) {
                Draw::rect_rot(&o.payload_block.in_region.borrow(), this.x(), this.y(), (i * 90 - 180) as f32);
            }
        }

        Draw::rect_region(&o.payload_block.top_region.borrow(), this.x(), this.y());

        Draw::z(Layer::blockOver);
        PayloadBlockBuild::draw_payload(this);
    }

    /// The fields of a new `PayloadVoidBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PayloadVoidBuild {
        let c: &'static dyn ContentT = outer;
        PayloadVoidBuild {
            payload_block_build: { let p = PayloadBlockBuild::new_part(outer); p.pvt.set(&PayloadVoidBuild::PVT); p },
            outer: c.find_class::<PayloadVoid>().expect("ClassCastException: not a PayloadVoid"),
        }
    }

    /// `new PayloadVoidBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PayloadVoidBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PayloadVoidBuild {
        this.find_class::<PayloadVoidBuild>().expect("ClassCastException: not a PayloadVoidBuild")
    }

    pub const PVT: PayloadBlockBuildVt = PayloadBlockBuildVt { accept_unit_payload: |_, _| true, ..PayloadBlockBuild::PVT };

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (PayloadBlockBuild::VT.update_tile)(this);
        let o = Self::of(this).outer;
        if PayloadBlockBuild::move_in_payload_rotate(this, false) && this.efficiency() > 0.0 {
            *PayloadBlockBuild::of(this).payload.borrow_mut() = None;
            o.incinerate_effect.get().at_pos(this);
            o.incinerate_sound.borrow().at_pos(this);
        }
    }
}
