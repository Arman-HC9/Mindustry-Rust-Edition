// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/ColoredWall.java


use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use std::rc::Rc;

use arc_core::graphics::g2d::draw::Draw;
use crate::io::type_io::JObj;
use crate::world::blocks::environment::colored_floor::ColoredFloor;
use crate::world::blocks::environment::static_wall::{StaticWall, StaticWallVt};
use crate::world::tile::Tile;

/// `ColoredWall`
pub struct ColoredWall {
    pub static_wall: StaticWall,
    pub default_color: Cell<Color>,
    pub default_color_rgba: Cell<i32>,
}

impl std::ops::Deref for ColoredWall {
    type Target = StaticWall;

    fn deref(&self) -> &StaticWall {
        &self.static_wall
    }
}

crate::impl_content!(ColoredWall, static_wall, ColoredWall::VT, unlockable);
crate::impl_block!(ColoredWall, ColoredWall::BVT);

impl ColoredWall {
    /// If the alpha value of the color is set to this value, different colors are ignored and no border is drawn.
    pub const flagIgnoreDifferentColor: i32 = 1;
    /// If the alpha value of the color is set to this value, the wall will have darkness applied, as other walls do.
    pub const flagApplyDarkness: i32 = 2;

    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.world.blocks.environment.ColoredWall",
        init: |this| {
            (StaticWall::VT.init)(this);
            let c = this.find_class::<ColoredWall>().expect("ColoredWall");
            let rgba = c.default_color.get().rgba();
            c.default_color_rgba.set(rgba);
            *c.last_config.borrow_mut() = Some(JObj::Int(rgba));
        },
        ..StaticWall::VT
    };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::dpr,
        minimap_color: |_, tile| tile.extra_data.get() | 0xff,
        get_config: |_, tile| Some(JObj::Int(tile.extra_data.get())),
        build_editor_config: |this, table| ColoredFloor::show_color_edit(table, this.block().this()),
        draw_base: |this, tile| {
            // make sure to mask out the alpha channel - it's generally undesirable, and leads to invisible blocks when the data is not initialized
            Draw::color_int(tile.extra_data.get() | 0xff);
            (StaticWall::BVT.draw_base)(this, tile);
            Draw::color();
        },
        block_changed: |this, tile| {
            // reset to white on first placement
            if tile.extra_data.get() == 0 {
                tile.extra_data.set((this as &dyn crate::ctype::content::ContentT).find_class::<ColoredWall>().expect("ColoredWall").default_color_rgba.get());
            }
        },
        place_ended: |_, tile, _, _, config| {
            // config is assumed to be an integer RGBA color
            if let Some(JObj::Int(i)) = config {
                tile.extra_data.set(*i);
            }
        },
        editor_picked: |this, tile| *this.block().last_config.borrow_mut() = Some(JObj::Int(tile.extra_data.get())),
        is_darkened: |_, tile| tile.extra_data.get() == Self::flagApplyDarkness,
        ..StaticWall::BVT
    };
    pub const SWVT: StaticWallVt = StaticWallVt { check_autotile_same: Self::check_autotile_same_colored };

    /// `checkAutotileSame(Tile tile, Tile other)`
    fn check_autotile_same_colored(this: &StaticWall, tile: &Rc<Tile>, other: Option<&Rc<Tile>>) -> bool {
        other.is_some_and(|other| {
            crate::ctype::content::same(other.block(), this.this())
                && (tile.extra_data.get() == Self::flagIgnoreDifferentColor || tile.extra_data.get() == other.extra_data.get())
        })
    }

    /// The fields and the constructor body of `ColoredWall(String name)`.
    pub fn new_part(name: &str) -> ColoredWall {
        let this = ColoredWall {
            static_wall: StaticWall::new_part(name),
            default_color: Cell::new(Color::white),
            default_color_rgba: Cell::new(0),
        };
        this.save_data.set(true);
        this.editor_configurable.set(true);
        this.save_config.set(true);
        this.static_wall.swvt.set(&Self::SWVT);
        this
    }

    /// `ColoredWall(String name)`
    pub fn new(name: &str) -> &'static ColoredWall {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl ColoredWall {

    fn dpr(this: &dyn crate::world::block::BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        if let Some(crate::io::type_io::JObj::Int(i)) = &*plan.config.borrow() {
            arc_core::graphics::g2d::draw::Draw::tint(&arc_core::graphics::color::Color::from_rgba8888(*i | 0xff));
        }
        this.block().draw_default_plan_region(plan, list);
    }

}
