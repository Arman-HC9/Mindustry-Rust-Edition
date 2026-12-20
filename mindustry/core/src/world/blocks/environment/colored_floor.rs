// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/ColoredFloor.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::graphics::g2d::draw::Draw;
use arc_core::scene::element::ElementExt;
use arc_core::math::geom::geometry::Geometry;
use arc_core::scene::ui::layout::table::Table;
use crate::gen_::Tex;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::blocks::tile_bitmask::TileBitmask;
use crate::world::tile::Tile;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::io::type_io::JObj;
use crate::world::blocks::environment::floor::{Floor, FloorVt};

/// `ColoredFloor`
pub struct ColoredFloor {
    pub floor: Floor,
    pub default_color: Cell<Color>,
    pub default_color_rgba: Cell<i32>,
}

impl std::ops::Deref for ColoredFloor {
    type Target = Floor;

    fn deref(&self) -> &Floor {
        &self.floor
    }
}

crate::impl_content!(ColoredFloor, floor, ColoredFloor::VT, unlockable);
crate::impl_block!(ColoredFloor, ColoredFloor::BVT);

impl ColoredFloor {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.world.blocks.environment.ColoredFloor",
        init: |this| {
            Floor::init_floor(this);
            let c = this.find_class::<ColoredFloor>().expect("ColoredFloor");
            let rgba = c.default_color.get().rgba();
            c.default_color_rgba.set(rgba);
            *c.last_config.borrow_mut() = Some(JObj::Int(rgba));
        },
        ..Floor::VT
    };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::dpr,
        minimap_color: |_, tile| tile.extra_data.get() | 0xff,
        draw_base: |this, tile| Self::draw_base_colored(Floor::of(this), tile),
        build_editor_config: |this, table| Self::show_color_edit(table, this.block().this()),
        get_config: |_, tile| Some(JObj::Int(tile.extra_data.get())),
        floor_changed: |this, tile| {
            // reset to white
            if tile.extra_data.get() == 0 {
                tile.extra_data.set(Self::of_block(this).default_color_rgba.get());
            }
        },
        place_ended: |_, tile, _, _, config| {
            // config is assumed to be an integer RGBA color
            if let Some(JObj::Int(i)) = config {
                tile.extra_data.set(*i);
            }
        },
        editor_picked: |this, tile| *this.block().last_config.borrow_mut() = Some(JObj::Int(tile.extra_data.get())),
        ..Floor::BVT
    };
    pub const FVT: FloorVt = FloorVt { check_autotile_same: Self::check_autotile_same_colored, draw_overlay: Self::draw_overlay_colored, ..Floor::FVT };

    /// The fields and the constructor body of `ColoredFloor(String name)`.
    pub fn new_part(name: &str) -> ColoredFloor {
        let this = ColoredFloor {
            floor: Floor::new_part(name),
            default_color: Cell::new(Color::white),
            default_color_rgba: Cell::new(0),
        };
        this.save_data.set(true);
        this.editor_configurable.set(true);
        this.save_config.set(true);
        this.floor.fvt.set(&Self::FVT);
        this
    }

    /// `ColoredFloor(String name)`
    pub fn new(name: &str) -> &'static ColoredFloor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl ColoredFloor {
    /// If the alpha value of the color is set to this value, different colors are ignored and no border is drawn.
    pub const flagIgnoreDifferentColor: i32 = 1;
    /// If the alpha value of the color is set to this value, colors are interpolated across corners. This is essentially linear filtering for the whole "image".
    pub const flagSmoothBlend: i32 = 2;

    /// The `ColoredFloor` of a block of this class.
    fn of_block(this: &dyn crate::world::block::BlockT) -> &ColoredFloor {
        (this as &dyn crate::ctype::content::ContentT).find_class::<ColoredFloor>().expect("ColoredFloor")
    }

    /// `showColorEdit(Table t, Block block)`
    pub fn show_color_edit(t: &Rc<Table>, block: &'static dyn crate::world::block::BlockT) {
        let (b1, b2) = (block, block);
        t.button_cons_style(
            move |b| {
                b.margin(4.0);
                b.left();
                b.table_background_cons(Some(Tex::pane()), move |in_| {
                    in_.image(Some(Tex::whiteui()))
                        .update(move |i| {
                            if let Some(JObj::Int(col)) = &*block.last_config.borrow() {
                                i.set_color(&Color::from_rgba8888(*col | 0xff));
                            }
                        })
                        .grow();
                })
                .margin(4.0)
                .size(50.0)
                .pad_right(10.0);
                b.add_str("@color");
            },
            Rc::new(Styles::cleart().button.clone()),
            Rc::new(move || {
                let color = match &*b1.last_config.borrow() {
                    Some(JObj::Int(col)) => Color::from_rgba8888(*col | 0xff),
                    _ => Color::white,
                };
                Vars::ui().picker.borrow().as_ref().unwrap().show_alpha(color, false, Rc::new(move |col: Color| *b2.last_config.borrow_mut() = Some(JObj::Int(col.rgba8888()))));
            }),
        )
        .left()
        .width(250.0)
        .pad(3.0)
        .row();
    }

    /// `drawBase(Tile tile)`
    fn draw_base_colored(this: &Floor, tile: &Rc<Tile>) {
        // make sure to mask out the alpha channel - it's generally undesirable, and leads to invisible blocks when the data is not initialized
        Draw::color_int(tile.extra_data.get() | 0xff);
        if (tile.extra_data.get() & 0xff) == Self::flagSmoothBlend && this.autotile.get() {
            // Only autotiling is supported right now for the sake of simplicity
            let mut bits = 0;

            for i in 0..8 {
                let other = tile.nearby_point(Geometry::d8(i));
                // force flagIgnoreDifferentColor by bypassing checkAutotileSame
                if other.is_some_and(|o| crate::ctype::content::same(o.floor().blend_group(), this.blend_group())) {
                    bits |= 1 << i;
                }
            }
            let region = this.autotile_regions.borrow()[TileBitmask::values[bits as usize] as usize].clone();
            let s = Vars::tilesize as f32 / 2.0;
            let (x, y) = (tile.worldx(), tile.worldy());
            let (tx, ty) = (tile.xi(), tile.yi());
            let target = this.this();

            // 4x (pos2 color uv2)
            let verts: [f32; 20] = [
                x - s, y - s, Self::sample(target, tx, ty, tx - 1, ty - 1, tx, ty - 1, tx - 1, ty), region.u, region.v2,
                x + s, y - s, Self::sample(target, tx, ty, tx, ty - 1, tx + 1, ty - 1, tx + 1, ty), region.u2, region.v2,
                x + s, y + s, Self::sample(target, tx, ty, tx + 1, ty + 1, tx, ty + 1, tx + 1, ty), region.u2, region.v,
                x - s, y + s, Self::sample(target, tx, ty, tx - 1, ty + 1, tx, ty + 1, tx - 1, ty), region.u, region.v,
            ];

            Draw::vert(region.texture.as_ref().unwrap(), &verts, 0, verts.len() as i32);
        } else {
            (Floor::BVT.draw_base)(this.this(), tile);
        }
        Draw::color();
    }

    /// `sample(Block target, int tx1, int ty1, ...)`
    fn sample(target: &dyn crate::world::block::BlockT, tx1: i32, ty1: i32, tx2: i32, ty2: i32, tx3: i32, ty3: i32, tx4: i32, ty4: i32) -> f32 {
        let mut total = 0;
        let (mut r, mut g, mut b) = (0.0f32, 0.0f32, 0.0f32);

        // manually unrolled loops, hooray
        for (x, y) in [(tx1, ty1), (tx2, ty2), (tx3, ty3), (tx4, ty4)] {
            if let Some(t) = Vars::world().tile(x, y) {
                if crate::ctype::content::same(t.floor(), target) {
                    total += 1;
                    r += Color::ri(t.extra_data.get()) as f32;
                    g += Color::gi(t.extra_data.get()) as f32;
                    b += Color::bi(t.extra_data.get()) as f32;
                }
            }
        }

        let total = total as f32;
        Color::to_float_bits_i((r / total) as i32, (g / total) as i32, (b / total) as i32, 255)
    }

    /// `drawOverlay(Tile tile)`
    fn draw_overlay_colored(this: &Floor, tile: &Rc<Tile>) {
        // make sure color doesn't carry over
        Draw::color();
        Floor::draw_overlay_floor(this, tile);
    }

    /// `checkAutotileSame(Tile tile, Tile other)`
    fn check_autotile_same_colored(this: &Floor, tile: &Rc<Tile>, other: Option<&Rc<Tile>>) -> bool {
        other.is_some_and(|other| {
            let f = if std::ptr::eq(this, tile.floor()) { other.floor() } else { other.overlay() };
            crate::ctype::content::same(f.blend_group(), this.blend_group())
                && ((tile.extra_data.get() & 0xff) == Self::flagIgnoreDifferentColor || tile.extra_data.get() == other.extra_data.get())
        })
    }

    fn dpr(this: &dyn crate::world::block::BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        if let Some(crate::io::type_io::JObj::Int(i)) = &*plan.config.borrow() {
            arc_core::graphics::g2d::draw::Draw::tint(&arc_core::graphics::color::Color::from_rgba8888(*i | 0xff));
        }
        this.block().draw_default_plan_region(plan, list);
    }

}
