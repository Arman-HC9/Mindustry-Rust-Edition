// port of: Mindustry-160.8/core/src/mindustry/world/Edges.java

use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::rt::global::Global;
use arc_core::rt::java::float_compare;

use crate::gen_::Buildingc;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::tile::Tile;
use std::rc::Rc;

/// `Edges`
pub struct Edges;

const MAX_RADIUS: i32 = 12;

struct Data {
    edges: Vec<Vec<Point2>>,
    edge_inside: Vec<Vec<Point2>>,
    polygons: Vec<Vec<Vec2>>,
}

static DATA: Global<Data> = Global::lazy(|| {
    let mut polygons = Vec::new();
    for i in 0..MAX_RADIUS * 2 {
        polygons.push(Geometry::pixel_circle((i + 1) as f32 / 2.0));
    }
    let mut edges = Vec::new();
    let mut edge_inside = Vec::new();
    for i in 0..Vars::maxBlockSize {
        let bot = -((i as f32 / 2.0) as i32) - 1;
        let top = (i as f32 / 2.0 + 0.5) as i32 + 1;
        let mut e = Vec::with_capacity(((i + 1) * 4) as usize);
        for j in 0..i + 1 {
            // bottom
            e.push(Point2::new(bot + 1 + j, bot));
            // top
            e.push(Point2::new(bot + 1 + j, top));
            // left
            e.push(Point2::new(bot, bot + j + 1));
            // right
            e.push(Point2::new(top, bot + j + 1));
        }
        // Arrays.sort (stable, like any stable sort with this comparator)
        e.sort_by(|e1, e2| float_compare(Mathf::angle(e1.x as f32, e1.y as f32), Mathf::angle(e2.x as f32, e2.y as f32)).cmp(&0));
        let lo = -((i as f32 / 2.0) as i32);
        let hi = (i as f32 / 2.0 + 0.5) as i32;
        let inside = e.iter().map(|p| Point2::new(Mathf::clamp_int(p.x, lo, hi), Mathf::clamp_int(p.y, lo, hi))).collect();
        edges.push(e);
        edge_inside.push(inside);
    }
    Data { edges, edge_inside, polygons }
});

impl Edges {
    /// `getFacingEdge(Building tile, Building other)`
    pub fn get_facing_edge_build(tile: &dyn Buildingc, other: &dyn Buildingc) -> Rc<Tile> {
        let res = Self::get_facing_edge_block(tile.block(), tile.tile_x(), tile.tile_y(), &other.tile());
        res.unwrap_or_else(|| tile.tile())
    }

    /// `getFacingEdge(Tile tile, Tile other)`
    pub fn get_facing_edge(tile: &Rc<Tile>, other: &Tile) -> Rc<Tile> {
        let res = Self::get_facing_edge_block(tile.block(), tile.x.get() as i32, tile.y.get() as i32, other);
        res.unwrap_or_else(|| tile.clone())
    }

    /// `getFacingEdge(Block block, int tilex, int tiley, Tile other)`
    pub fn get_facing_edge_block(block: &dyn BlockT, tilex: i32, tiley: i32, other: &Tile) -> Option<Rc<Tile>> {
        if !block.is_multiblock() {
            return Vars::world().tile(tilex, tiley);
        }
        let size = block.size.get();
        Vars::world().tile(
            tilex + Mathf::clamp_int(other.x.get() as i32 - tilex, -(size - 1) / 2, size / 2),
            tiley + Mathf::clamp_int(other.y.get() as i32 - tiley, -(size - 1) / 2, size / 2),
        )
    }

    /// `getPixelPolygon(float radius)`
    pub fn get_pixel_polygon(radius: f32) -> &'static [Vec2] {
        if !(1.0..=MAX_RADIUS as f32).contains(&radius) {
            panic!("RuntimeException: Polygon size must be between 1 and {MAX_RADIUS}");
        }
        &DATA.get().polygons[(radius * 2.0) as i32 as usize - 1]
    }

    /// `getEdges(int size)`
    pub fn get_edges(size: i32) -> &'static [Point2] {
        if !(0..=Vars::maxBlockSize).contains(&size) {
            panic!("RuntimeException: Block size must be between 0 and {}", Vars::maxBlockSize);
        }
        &DATA.get().edges[(size - 1) as usize]
    }

    /// `getInsideEdges(int size)`
    pub fn get_inside_edges(size: i32) -> &'static [Point2] {
        if !(0..=Vars::maxBlockSize).contains(&size) {
            panic!("RuntimeException: Block size must be between 0 and {}", Vars::maxBlockSize);
        }
        &DATA.get().edge_inside[(size - 1) as usize]
    }
}
