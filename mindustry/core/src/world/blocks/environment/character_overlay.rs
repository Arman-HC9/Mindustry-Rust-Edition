// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/CharacterOverlay.java


use arc_core::graphics::g2d::texture_region::TextureRegion;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use std::rc::Rc;

use arc_core::graphics::g2d::draw::Draw;
use crate::gen_::CharOverlayData;
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::blocks::environment::overlay_floor::OverlayFloor;

/// `CharacterOverlay.CharOverlayDataStruct`: read by the struct generator (`gen_::CharOverlayData`).
#[cfg(any())]
#[struct_]
struct CharOverlayDataStruct {
    #[struct_field(6)]
    character: i8,
    #[struct_field(2)]
    rotation: i8,
}

/// `CharacterOverlay`
#[mindustry_attrs::loads]
pub struct CharacterOverlay {
    pub overlay_floor: OverlayFloor,
    pub color: Cell<Color>,
    #[load("character-overlay#", length = 64)]
    pub letter_regions: RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for CharacterOverlay {
    type Target = OverlayFloor;

    fn deref(&self) -> &OverlayFloor {
        &self.overlay_floor
    }
}

crate::impl_content!(CharacterOverlay, overlay_floor, CharacterOverlay::VT, unlockable);
crate::impl_block!(CharacterOverlay, CharacterOverlay::BVT);

impl CharacterOverlay {
    /// This is a special reduced character set that fits in 6 bits! It is not ASCII!
    pub const chars: &'static str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890\"!?.,;:()[]{}<>|/@\\^-%+=#_&~";

    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.CharacterOverlay", ..OverlayFloor::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: |this, tile| {
            let c = Self::of_block(this);
            Draw::color_c(&c.color.get());
            let letter = CharOverlayData::character(tile.overlay_data.get()) as usize;
            Draw::rect_rot(&c.letter_regions.borrow()[letter], tile.worldx(), tile.worldy(), CharOverlayData::rotation(tile.overlay_data.get()) as f32 * 90.0);
            Draw::color();
        },
        get_config: |_, tile| Some(JObj::Int(tile.overlay_data.get() as i32)),
        draw_plan_region: |this, plan, _list| {
            let c = Self::of_block(this);
            let data = match &*plan.config.borrow() {
                Some(JObj::Int(i)) => *i as i8,
                _ => 0,
            };
            let letter = CharOverlayData::character(data) as usize;

            let reg = c.letter_regions.borrow()[letter].clone();
            Draw::tint(&c.color.get());
            Draw::rect_rot(&reg, plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
            Draw::tint(&Color::white);
        },
        on_picked: |_, tile| Vars::control().input().rotation.set(CharOverlayData::rotation(tile.overlay_data.get()) as i32),
        build_editor_config: |this, table| {
            let block = this.block().this();
            let index = match &*block.last_config.borrow() {
                Some(JObj::Int(i)) => CharOverlayData::character(*i as i8) as usize,
                _ => 0,
            };
            let value = Self::chars.chars().nth(index).unwrap_or('A').to_string();
            table
                .field(
                    Some(&value),
                    Some(Rc::new(move |val: String| {
                        if val.chars().count() == 1 {
                            *block.last_config.borrow_mut() = Some(JObj::Int(Self::char_to_data(val.chars().next().unwrap()) as i32));
                        }
                    })),
                )
                .valid(Rc::new(|t: &str| t.chars().count() == 1 && Self::chars.contains(t.chars().next().unwrap().to_uppercase().next().unwrap())))
                .max_text_length(1);
        },
        place_ended: |_, tile, _, rotation, config| {
            let data = match config {
                Some(JObj::Int(i)) => *i as i8,
                _ => 0,
            };
            tile.overlay_data.set(CharOverlayData::get(data, rotation as i8));
        },
        editor_picked: |this, tile| *this.block().last_config.borrow_mut() = Some(JObj::Int(CharOverlayData::character(tile.overlay_data.get()) as i32)),
        ..OverlayFloor::BVT
    };

    fn of_block(this: &dyn crate::world::block::BlockT) -> &CharacterOverlay {
        (this as &dyn crate::ctype::content::ContentT).find_class::<CharacterOverlay>().expect("CharacterOverlay")
    }

    /// `charToData(char c)`
    pub fn char_to_data(c: char) -> i8 {
        match Self::chars.chars().position(|x| x == c.to_uppercase().next().unwrap_or(c)) {
            Some(i) => i as i8,
            None => 0,
        }
    }

    /// The fields and the constructor body of `CharacterOverlay(String name)`.
    pub fn new_part(name: &str) -> CharacterOverlay {
        let this = CharacterOverlay {
            overlay_floor: OverlayFloor::new_part(name),
            color: Cell::new(Color::white),
            letter_regions: RefCell::new(Default::default()),
        };
        this.save_data.set(true);
        this.variants.set(0);
        this.rotate.set(true);
        this.draw_arrow.set(false);
        this.save_config.set(true);
        this.editor_configurable.set(true);
        this
    }

    /// `CharacterOverlay(String name)`
    pub fn new(name: &str) -> &'static CharacterOverlay {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}
