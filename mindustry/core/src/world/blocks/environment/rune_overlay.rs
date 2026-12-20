// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/RuneOverlay.java


use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::util::strings::Strings;
use crate::io::type_io::JObj;
use crate::vars::Vars;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::overlay_floor::OverlayFloor;

/// `RuneOverlay`
#[mindustry_attrs::loads]
pub struct RuneOverlay {
    pub overlay_floor: OverlayFloor,
    pub color: Cell<Color>,
    #[load("@#", fallback = "rune-overlay#", length = 109)]
    pub letter_regions: RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for RuneOverlay {
    type Target = OverlayFloor;

    fn deref(&self) -> &OverlayFloor {
        &self.overlay_floor
    }
}

crate::impl_content!(RuneOverlay, overlay_floor, RuneOverlay::VT, unlockable);
crate::impl_block!(RuneOverlay, RuneOverlay::BVT);

impl RuneOverlay {
    pub const characters: i32 = 109;
    pub const unicodeOffset: i32 = 0x142B;

    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.RuneOverlay", ..OverlayFloor::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: |this, tile| {
            let c = Self::of_block(this);
            Draw::color_c(&c.color.get());
            if (tile.overlay_data.get() as i32 & 0xff) < Self::characters {
                Draw::rect_region(&c.letter_regions.borrow()[(tile.overlay_data.get() as i32 & 0xff) as usize], tile.worldx(), tile.worldy());
            }
            Draw::color();
        },
        get_config: |_, tile| Some(JObj::Int(tile.overlay_data.get() as i32)),
        draw_plan_region: |this, plan, _list| {
            let c = Self::of_block(this);
            let data = match &*plan.config.borrow() {
                Some(JObj::Int(i)) => *i as i8,
                _ => 0,
            };
            let letter_char = data as i32 & 0xff;

            if letter_char < Self::characters {
                let reg = c.letter_regions.borrow()[letter_char as usize].clone();
                Draw::tint(&c.color.get());
                Draw::rect_region(&reg, plan.drawx(), plan.drawy());
                Draw::tint(&Color::white);
            }
        },
        on_picked: |_, tile| Vars::control().input().rotation.set(crate::gen_::CharOverlayData::rotation(tile.overlay_data.get()) as i32),
        build_editor_config: |this, table| {
            let block = this.block().this();
            let value = match &*block.last_config.borrow() {
                Some(JObj::Int(i)) => *i,
                _ => 0,
            };
            table
                .field(Some(&value.to_string()), Some(Rc::new(move |val: String| *block.last_config.borrow_mut() = Some(JObj::Int(Strings::parse_int(&val))))))
                .valid(Rc::new(|t: &str| Strings::can_parse_positive_int(t) && Strings::parse_int_or(t, 999) < Self::characters));
        },
        place_ended: |_, tile, _, _, config| {
            if let Some(JObj::Int(i)) = config {
                tile.overlay_data.set(*i as i8);
            }
        },
        editor_picked: |this, tile| *this.block().last_config.borrow_mut() = Some(JObj::Int(tile.overlay_data.get() as i32)),
        ..OverlayFloor::BVT
    };

    fn of_block(this: &dyn crate::world::block::BlockT) -> &RuneOverlay {
        (this as &dyn crate::ctype::content::ContentT).find_class::<RuneOverlay>().expect("RuneOverlay")
    }

    /// Encodes rune data bytes into a string that can be displayed in the font.
    /// `bytesToString(byte[] data)`
    pub fn bytes_to_string(data: &[i8]) -> String {
        data.iter().map(|b| char::from_u32(((*b as i32 & 0xff) + Self::unicodeOffset) as u32).unwrap_or('\u{fffd}')).collect()
    }

    /// Converts a displayable string into rune data bytes. Will generate garbage data if the string doesn't contain the right character set.
    /// `stringToBytes(String s)`
    pub fn string_to_bytes(s: &str) -> Vec<i8> {
        s.encode_utf16().map(|c| (c as i32 - Self::unicodeOffset) as i8).collect()
    }

    /// The fields and the constructor body of `RuneOverlay(String name)`.
    pub fn new_part(name: &str) -> RuneOverlay {
        let this = RuneOverlay {
            overlay_floor: OverlayFloor::new_part(name),
            color: Cell::new(Color::white),
            letter_regions: RefCell::new(Default::default()),
        };
        this.save_data.set(true);
        this.variants.set(0);
        this.save_config.set(true);
        this.editor_configurable.set(true);
        this
    }

    /// `RuneOverlay(String name)`
    pub fn new(name: &str) -> &'static RuneOverlay {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}
