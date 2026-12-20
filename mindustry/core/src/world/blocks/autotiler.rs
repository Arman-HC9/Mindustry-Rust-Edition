// port of: Mindustry-160.8/core/src/mindustry/world/blocks/Autotiler.java

use std::rc::Rc;

use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;

use crate::entities::units::build_plan::BuildPlan;
use crate::world::block::BlockT;
use crate::world::edges::Edges;
use crate::world::tile::Tile;

/// `Autotiler.SliceMode`: the mode to slice a texture at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SliceMode {
    none,
    bottom,
    top,
}

/// `Autotiler.topHalf(TextureRegion input)`
pub fn top_half(input: &arc_core::graphics::g2d::texture_region::TextureRegion) -> arc_core::graphics::g2d::texture_region::TextureRegion {
    let mut region = input.clone();
    region.set_width(region.width / 2);
    region
}

/// `Autotiler.botHalf(TextureRegion input)`
pub fn bot_half(input: &arc_core::graphics::g2d::texture_region::TextureRegion) -> arc_core::graphics::g2d::texture_region::TextureRegion {
    let mut region = input.clone();
    let width = region.width;
    region.set_width(width / 2);
    region.set_x(region.get_x() + width);
    region
}

/// `Autotiler.sliced(TextureRegion input, SliceMode mode)`
pub fn sliced(input: &arc_core::graphics::g2d::texture_region::TextureRegion, mode: SliceMode) -> arc_core::graphics::g2d::texture_region::TextureRegion {
    match mode {
        SliceMode::none => input.clone(),
        SliceMode::bottom => bot_half(input),
        SliceMode::top => top_half(input),
    }
}

/// An `Autotiler` block reached through its class table (`BlockVt.blends`: the virtual `blends` of the Java class).
pub struct BlockAutotiler(pub &'static dyn BlockT);

impl Autotiler for BlockAutotiler {
    fn blends(&self, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        (self.0.block_vt().blends)(self.0, tile, rotation, otherx, othery, otherrot, otherblock)
    }
}

/// `Autotiler`
pub trait Autotiler {
    /// `blends(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    fn blends(&self, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool;

    /// `getTiling(BuildPlan plan, Eachable<BuildPlan> list)`
    fn get_tiling(&self, plan: &Rc<BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<Rc<BuildPlan>>) -> Option<[i32; 5]> {
        let tile = plan.tile()?;
        let directionals: std::cell::RefCell<[Option<Rc<BuildPlan>>; 4]> = std::cell::RefCell::new([None, None, None, None]);
        let size = plan.block.get().expect("NullPointerException: plan.block").size.get();
        // AutotilerHolder.blendFinder
        crate::world::block::Block::find_plan_size(list, plan.x.get(), plan.y.get(), size + 2, &mut |other| {
            if other.breaking.get() || Rc::ptr_eq(other, plan) {
                return false;
            }

            let osize = other.block.get().expect("NullPointerException: other.block").size.get();
            for (i, point) in arc_core::math::geom::geometry::d4.iter().enumerate() {
                let (x, y) = (plan.x.get() + point.x, plan.y.get() + point.y);
                if x >= other.x.get() - (osize - 1) / 2 && x <= other.x.get() + (osize / 2) && y >= other.y.get() - (osize - 1) / 2 && y <= other.y.get() + (osize / 2) {
                    directionals.borrow_mut()[i] = Some(other.clone());
                }
            }

            // this technically doesn't "find" anything, since it needs to scan up to 4 conveyors in every direction.
            false
        });

        Some(self.build_blending(Some(&tile), plan.rotation.get(), Some(&directionals.borrow()), plan.world_context.get()))
    }

    /// Builds the blending values; `directional` holds the plans next to the tile (the `world` flag allows reading the world).
    ///
    /// - [0]: the type of connection: 0 straight, 1 curve (top), 2 straight (bottom), 3 all sides, 4 straight (top)
    /// - [1]: X scale, [2]: Y scale
    /// - [3]: a 4-bit mask with bits 0-3 indicating blend state in that direction (0 being 0 degrees, 1 being 90, etc)
    /// - [4]: same as [3] but only blends with non-square sprites
    ///
    /// `buildBlending(Tile tile, int rotation, BuildPlan[] directional, boolean world)`
    fn build_blending(&self, tile: Option<&Rc<Tile>>, rotation: i32, directional: Option<&[Option<Rc<BuildPlan>>; 4]>, world: bool) -> [i32; 5] {
        let mut blendresult = [0, 1, 1, 0, 0];
        let b = |dir: i32| self.blends_dir_plan(tile, rotation, directional, dir, world);
        let num = if b(2) && b(1) && b(3) {
            0
        } else if b(1) && b(3) {
            1
        } else if b(1) && b(2) {
            2
        } else if b(3) && b(2) {
            3
        } else if b(1) {
            4
        } else if b(3) {
            5
        } else {
            -1
        };

        Self::transform_case(num, &mut blendresult);

        // Calculate bitmask for direction.
        blendresult[3] = 0;
        for i in 0..4 {
            if b(i) {
                blendresult[3] |= 1 << i;
            }
        }

        // Calculate direction for non-square sprites.
        blendresult[4] = 0;
        for i in 0..4 {
            let real_dir = Mathf::mod_int(rotation - i, 4);
            if b(i) && tile.is_some_and(|t| t.nearby_build(real_dir).is_some_and(|nb| !nb.block().square_sprite.get())) {
                blendresult[4] |= 1 << i;
            }
        }

        blendresult
    }

    /// Transforms the autotiler setting the connection and the y-scale
    /// `transformCase(int num, int[] bits)`
    fn transform_case(num: i32, bits: &mut [i32; 5]) {
        match num {
            0 => bits[0] = 3,
            1 => bits[0] = 4,
            2 => bits[0] = 2,
            3 => {
                bits[0] = 2;
                bits[2] = -1;
            }
            4 => {
                bits[0] = 1;
                bits[2] = -1;
            }
            5 => bits[0] = 1,
            _ => {}
        }
    }

    /// Check if a position is facing the secondary position at a rotation
    /// @return If position 1 is facing position 2 at a certain angle
    /// `facing(int x, int y, int rotation, int x2, int y2)`
    fn facing(&self, x: i32, y: i32, rotation: i32, x2: i32, y2: i32) -> bool {
        let p = Geometry::d4(rotation);
        Point2::equals4(x + p.x, y + p.y, x2, y2)
    }

    /// `blends(Tile tile, int rotation, BuildPlan[] directional, int direction, boolean checkWorld)`
    fn blends_dir_plan(&self, tile: Option<&Rc<Tile>>, rotation: i32, directional: Option<&[Option<Rc<BuildPlan>>; 4]>, direction: i32, check_world: bool) -> bool {
        let real_dir = Mathf::mod_int(rotation - direction, 4);
        if let Some(directional) = directional {
            if let Some(req) = &directional[real_dir as usize] {
                if let (Some(tile), Some(block)) = (tile, req.block.get()) {
                    if self.blends(tile, rotation, req.x.get(), req.y.get(), req.rotation.get(), block) {
                        return true;
                    }
                }
            }
        }

        check_world && tile.is_some_and(|t| self.blends_dir(t, rotation, direction))
    }

    /// `blends(Tile tile, int rotation, int direction)`
    fn blends_dir(&self, tile: &Rc<Tile>, rotation: i32, direction: i32) -> bool {
        let other = tile.nearby_build(Mathf::mod_int(rotation - direction, 4));
        other.is_some_and(|other| std::ptr::eq(other.team(), tile.team()) && self.blends(tile, rotation, other.tile_x(), other.tile_y(), other.rotation(), other.block()))
    }

    /// `blendsArmored(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    fn blends_armored(&self, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
        let d = Geometry::d4(rotation);
        let od = Geometry::d4(otherrot);
        Point2::equals4(tx + d.x, ty + d.y, otherx, othery)
            || ((!otherblock.rotated_output_dest(otherx, othery, tile)
                && Edges::get_facing_edge_block(otherblock, otherx, othery, tile).is_some_and(|e| e.relative_to_tile(tile) as i32 == rotation))
                || (otherblock.rotated_output_dest(otherx, othery, tile) && Point2::equals4(otherx + od.x, othery + od.y, tx, ty)))
    }

    /// @return whether this other block is *not* looking at this one.
    /// `notLookingAt(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    fn not_looking_at(&self, tile: &Rc<Tile>, _rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let od = Geometry::d4(otherrot);
        !(otherblock.rotated_output_dest(otherx, othery, tile) && Point2::equals4(otherx + od.x, othery + od.y, tile.x.get() as i32, tile.y.get() as i32))
    }

    /// @return whether this tile is looking at the other tile, or the other tile is looking at this one.
    /// If the other tile does not rotate, it is always considered to be facing this one.
    /// `lookingAtEither(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    fn looking_at_either(&self, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
        let d = Geometry::d4(rotation);
        let od = Geometry::d4(otherrot);
        // block is facing the other
        Point2::equals4(tx + d.x, ty + d.y, otherx, othery)
            // does not output to rotated direction
            || !otherblock.rotated_output_dest(otherx, othery, tile)
            // other block is facing this one
            || Point2::equals4(otherx + od.x, othery + od.y, tx, ty)
    }

    /// Check if a position is facing the secondary position at a rotation
    /// @return whether this tile is looking at the other tile.
    /// `lookingAt(Tile tile, int rotation, int otherx, int othery, Block otherblock)`
    fn looking_at(&self, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherblock: &'static dyn BlockT) -> bool {
        let facing = Edges::get_facing_edge_block(otherblock, otherx, othery, tile);
        let d = Geometry::d4(rotation);
        facing.is_some_and(|f| Point2::equals4(tile.x.get() as i32 + d.x, tile.y.get() as i32 + d.y, f.x.get() as i32, f.y.get() as i32))
    }
}
