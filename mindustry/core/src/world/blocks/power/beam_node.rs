// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/BeamNode.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::rect::Rect;
use crate::game::team::Team;
use crate::vars::Vars;
use crate::world::blocks::power::power_graph::PowerGraph;
use crate::world::blocks::power::power_node::PowerNode;
use crate::world::meta::block_status::BlockStatus;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_block::PowerBlock;

/// `BeamNode`
#[mindustry_attrs::loads]
pub struct BeamNode {
    pub power_block: PowerBlock,
    pub range: Cell<i32>,
    #[load("@-beam", fallback = "power-beam")]
    pub laser: RefCell<TextureRegion>,
    #[load("@-beam-end", fallback = "power-beam-end")]
    pub laser_end: RefCell<TextureRegion>,
    pub laser_color1: Cell<Color>,
    pub laser_color2: Cell<Color>,
    pub pulse_scl: Cell<f32>,
    pub pulse_mag: Cell<f32>,
    pub laser_width: Cell<f32>,
}

impl std::ops::Deref for BeamNode {
    type Target = PowerBlock;

    fn deref(&self) -> &PowerBlock {
        &self.power_block
    }
}

crate::impl_content!(BeamNode, power_block, BeamNode::VT, unlockable);
crate::impl_block!(BeamNode, BeamNode::BVT);

impl BeamNode {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.power.BeamNode", init: Self::init_content, ..PowerBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        build_type: Some(BeamNodeBuild::create),
        draw_place: Self::draw_place,
        change_placement_path_diagonal: Self::change_placement_path_diagonal,
        ..PowerBlock::BVT
    };
    pub const maxRange: i32 = 30;


    /// The fields and the constructor body of `BeamNode(String name)`.
    pub fn new_part(name: &str) -> BeamNode {
        let this = BeamNode {
            power_block: PowerBlock::new_part(name),
            range: Cell::new(5),
            laser: RefCell::new(Default::default()),
            laser_end: RefCell::new(Default::default()),
            laser_color1: Cell::new(Color::white),
            laser_color2: Cell::new(Color::value_of("ffd9c2")),
            pulse_scl: Cell::new(7.0),
            pulse_mag: Cell::new(0.05),
            laser_width: Cell::new(0.4),
        };
        this.consumes_power.set(false);
        this.outputs_power.set(false);
        this.draw_disabled.set(false);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        this.allow_diagonal.set(false);
        this.under_bullets.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this
    }

    /// `BeamNode(String name)`
    pub fn new(name: &str) -> &'static BeamNode {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl BeamNode {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::block::Block::init_block(c);
        let this = c.find_class::<BeamNode>().expect("ClassCastException: not a BeamNode");
        this.update_clip_radius((this.range.get() + 1) as f32 * Vars::tilesize as f32);
    }

    /// Note that x1 and y1 are expected to be coordinates of the node to draw the beam from.
    /// `drawLaser(float x1, float y1, float x2, float y2, int size1, int size2)`
    pub fn draw_laser(&self, x1: f32, y1: f32, x2: f32, y2: f32, size1: i32, size2: i32) {
        let w = self.laser_width.get();
        let ts = Vars::tilesize as f32;
        let dst = (x1 - x2).abs().max((y2 - y1).abs()) / ts;
        let size_off = dst * ts - (size1 + size2) as f32 * ts / 2.0;

        // don't draw lasers for adjacent blocks
        if dst > (1 + self.size.get() / 2) as f32 {
            let point = Geometry::d4(Tile::relative_to_float(x1, y1, x2, y2));
            let poff = ts / 2.0;
            let size = self.size.get() as f32;
            Drawf::laser_edge_scale(
                &self.laser.borrow(),
                &self.laser_end.borrow(),
                x1 + poff * size * point.x as f32,
                y1 + poff * size * point.y as f32,
                x1 + (poff * size + size_off) * point.x as f32,
                y1 + (poff * size + size_off) * point.y as f32,
                w,
            );
        }
    }

    /// `drawPlace(int x, int y, int rotation, boolean valid)`
    pub fn draw_place(this: &dyn BlockT, x: i32, y: i32, _rotation: i32, _valid: bool) {
        let o = (this as &dyn ContentT).find_class::<BeamNode>().expect("ClassCastException: not a BeamNode");
        let ts = Vars::tilesize as f32;
        let size = o.size.get();
        for i in 0..4 {
            let mut max_len = o.range.get() + size / 2;
            let mut dest: Option<Rc<dyn Buildingc>> = None;
            let dir = Geometry::d4(i);
            let (dx, dy) = (dir.x, dir.y);
            let offset = size / 2;
            for j in (1 + offset)..=(o.range.get() + offset) {
                let other = Vars::world().build(x + j * dir.x, y + j * dir.y);

                // hit insulated wall
                if other.as_ref().is_some_and(|b| b.is_insulated()) {
                    break;
                }

                if let Some(other) = other {
                    if other.block().has_power.get() && std::ptr::eq(other.team(), Vars::player().team()) && (other.block() as &dyn ContentT).find_class::<PowerNode>().is_none() {
                        max_len = j;
                        dest = Some(other);
                        break;
                    }
                }
            }

            Drawf::dash_line(
                crate::graphics::pal::Pal::placing,
                x as f32 * ts + dx as f32 * (ts * size as f32 / 2.0 + 2.0),
                y as f32 * ts + dy as f32 * (ts * size as f32 / 2.0 + 2.0),
                x as f32 * ts + dx as f32 * max_len as f32 * ts,
                y as f32 * ts + dy as f32 * max_len as f32 * ts,
            );

            if let Some(dest) = dest {
                Drawf::square_rotation(dest.x(), dest.y(), dest.block().size.get() as f32 * ts / 2.0 + 2.5, 0.0);
            }
        }
    }

    /// `changePlacementPath(Seq<Point2> points, int rotation, boolean diagonal)`
    pub fn change_placement_path_diagonal(this: &dyn BlockT, points: &mut arc_core::struct_::seq::Seq<arc_core::math::geom::point2::Point2>, rotation: i32, diagonal: bool) {
        let o = (this as &dyn ContentT).find_class::<BeamNode>().expect("ClassCastException: not a BeamNode");
        if !diagonal {
            let (range, size) = (o.range.get(), o.size.get());
            crate::input::placement::Placement::calculate_nodes(points, o.this(), rotation, |point, other| {
                (point.x - other.x).abs().max((point.y - other.y).abs()) <= range + size - 1
            });
        }
    }

    /// Iterates through linked nodes of a block at a tile. All returned buildings are beam nodes.
    /// `getNodeLinks(Tile tile, Block block, Team team, Cons<Building> others)`
    pub fn get_node_links(tile: &Rc<Tile>, block: &dyn BlockT, team: &'static Team, mut others: impl FnMut(&Rc<dyn Buildingc>)) {
        let data = team.data();
        let tree_ref = data.building_tree.borrow();
        let Some(tree) = tree_ref.as_ref() else { return };
        let ts = Vars::tilesize as f32;
        let cx = tile.worldx() + block.offset.get();
        let cy = tile.worldy() + block.offset.get();
        let s = block.size.get() as f32 * ts / 2.0;
        let r = Self::maxRange as f32 * ts;

        for i in 0..4 {
            let mut rect = Rect::default();
            match i {
                0 => { rect.set(cx - s, cy - s, r, s * 2.0); }
                1 => { rect.set(cx - s, cy - s, s * 2.0, r); }
                2 => { rect.set(cx + s, cy - s, -r, s * 2.0).normalize(); }
                _ => { rect.set(cx - s, cy + s, s * 2.0, -r).normalize(); }
            }
            let mut temp_builds = arc_core::struct_::seq::Seq::new();
            tree.intersect_rect(&rect, &mut temp_builds);

            // `tempBuilds.min(pred, dst2)`: the last of the minimal ones wins
            let mut closest: Option<Rc<dyn Buildingc>> = None;
            let mut min = f32::MAX;
            for b in temp_builds.iter() {
                let ok = b.find_class::<BeamNodeBuild>().is_some_and(|node| node.could_connect(&**b, (i + 2) % 4, block, tile.x.get() as i32, tile.y.get() as i32));
                if !ok {
                    continue;
                }
                let val = arc_core::math::mathf::Mathf::dst2(b.x(), b.y(), cx, cy);
                if val <= min {
                    closest = Some(b.clone());
                    min = val;
                }
            }
            if let Some(c) = closest {
                others(&c);
            }
        }
    }
}

/// `BeamNode.BeamNodeBuild`
pub struct BeamNodeBuild {
    pub building: Building,
    /// the outer block (`BeamNode.this`)
    pub outer: &'static BeamNode,
    pub links: RefCell<[Option<Rc<dyn Buildingc>>; 4]>,
    pub dests: RefCell<[Option<Rc<Tile>>; 4]>,
    pub last_change: Cell<i32>,
}

impl std::ops::Deref for BeamNodeBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(BeamNodeBuild, building, BeamNodeBuild::VT);

impl BeamNodeBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        status: Self::status,
        picked_up: Self::picked_up,
        simple_class_name: |_| "BeamNodeBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (Building::VT.draw)(this);

        let me = Self::of(this);
        let o = me.outer;
        if Mathf::zero(crate::core::renderer::Renderer::laser_opacity()) || std::ptr::eq(this.team(), crate::game::team::Team::derelict()) {
            return;
        }

        let tilesize = Vars::tilesize as f32;
        let size = this.block().size.get();
        Draw::z(Layer::power);
        let satisfaction = this.power().as_ref().expect("power").graph.get_satisfaction();
        Draw::color_lerp(&o.laser_color1.get(), &o.laser_color2.get(), (1.0 - satisfaction) * 0.86 + Mathf::absin_time(3.0, 0.1));
        Draw::alpha(crate::core::renderer::Renderer::laser_opacity());
        let w = o.laser_width.get() + Mathf::absin_time(o.pulse_scl.get(), o.pulse_mag.get());

        let (links, dests) = (me.links.borrow(), me.dests.borrow());
        for i in 0..4 {
            let (Some(link), Some(dest)) = (links[i].as_ref(), dests[i].as_ref()) else { continue };
            if !link.was_visible() {
                continue;
            }
            let lc: &'static dyn crate::ctype::content::ContentT = link.block().this();
            let ok = match lc.find_class::<BeamNode>() {
                None => true,
                Some(node) => (link.tile_x() != this.tile_x() && link.tile_y() != this.tile_y()) || (link.id() > this.id() && o.range.get() >= node.range.get()) || o.range.get() > node.range.get(),
            };
            if ok {
                let dst = (dest.xi() - this.tile_x()).abs().max((dest.yi() - this.tile_y()).abs());
                // don't draw lasers for adjacent blocks
                if dst > 1 + size / 2 {
                    let point = Geometry::d4(i as i32);
                    let poff = tilesize / 2.0;
                    Drawf::laser_edge_scale(
                        &o.laser.borrow(),
                        &o.laser_end.borrow(),
                        this.x() + poff * size as f32 * point.x as f32,
                        this.y() + poff * size as f32 * point.y as f32,
                        dest.worldx() - poff * point.x as f32,
                        dest.worldy() - poff * point.y as f32,
                        w,
                    );
                }
            }
        }

        Draw::reset();
    }

    /// The fields of a new `BeamNodeBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> BeamNodeBuild {
        let c: &'static dyn ContentT = outer;
        BeamNodeBuild {
            building: Building::new_part(),
            outer: c.find_class::<BeamNode>().expect("ClassCastException: not a BeamNode"),
            links: RefCell::new([None, None, None, None]),
            dests: RefCell::new([None, None, None, None]),
            last_change: Cell::new(-2),
        }
    }

    /// `new BeamNodeBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(BeamNodeBuild)build`
    pub fn of(this: &dyn Buildingc) -> &BeamNodeBuild {
        this.find_class::<BeamNodeBuild>().expect("ClassCastException: not a BeamNodeBuild")
    }

    /// `couldConnect(int direction, Block target, int targetX, int targetY)`:
    /// @return whether a beam could theoretically connect with the specified block at a position
    pub fn could_connect(&self, this: &dyn Buildingc, direction: i32, target: &dyn BlockT, target_x: i32, target_y: i32) -> bool {
        let tsize = target.size.get();
        let offset = -(tsize - 1) / 2;
        let (min_x, min_y) = (target_x + offset, target_y + offset);
        let (max_x, max_y) = (target_x + offset + tsize - 1, target_y + offset + tsize - 1);
        let dir = Geometry::d4(direction);
        let range_offset = self.outer.size.get() / 2;
        let t = this.tile();
        for j in (1 + range_offset)..=(self.outer.range.get() + range_offset) {
            let Some(other) = Vars::world().tile(t.x.get() as i32 + j * dir.x, t.y.get() as i32 + j * dir.y) else { return false };
            if other.build().is_some_and(|b| b.is_insulated()) || (other.block().has_power.get() && other.block().connected_power.get() && std::ptr::eq(other.team(), this.team())) {
                return false;
            }

            let (ox, oy) = (other.x.get() as i32, other.y.get() as i32);
            if ox >= min_x && oy >= min_y && ox <= max_x && oy <= max_y {
                return true;
            }
        }
        false
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let changes = Vars::world().tile_changes.get();
        if me.last_change.get() != changes {
            me.last_change.set(changes);
            me.update_directions(this);
        }
    }

    /// `status()`
    pub fn status(this: &dyn Buildingc) -> BlockStatus {
        let p = this.power();
        let g = &p.as_ref().unwrap().graph;
        let balance = g.get_power_balance();
        if balance > 0.0 {
            return BlockStatus::active;
        }
        if balance < 0.0 && g.get_last_power_stored() > 0.0 {
            return BlockStatus::noOutput;
        }
        BlockStatus::noInput
    }

    /// `pickedUp()`
    pub fn picked_up(this: &dyn Buildingc) {
        let me = Self::of(this);
        *me.links.borrow_mut() = [None, None, None, None];
        *me.dests.borrow_mut() = [None, None, None, None];
    }

    /// `updateDirections()`
    pub fn update_directions(&self, this: &dyn Buildingc) {
        let t = this.tile();
        let me_rc = this.rc_buildingc().expect("building");
        for i in 0..4usize {
            let prev = self.links.borrow()[i].clone();
            let dir = Geometry::d4(i as i32);
            self.links.borrow_mut()[i] = None;
            self.dests.borrow_mut()[i] = None;
            let offset = self.outer.size.get() / 2;

            for j in (1 + offset)..=(self.outer.range.get() + offset) {
                let (wx, wy) = (t.x.get() as i32 + j * dir.x, t.y.get() as i32 + j * dir.y);
                let other = Vars::world().build(wx, wy);
                if other.as_ref().is_some_and(|o| o.is_insulated()) {
                    break;
                }

                if let Some(o) = &other {
                    if o.block().has_power.get() && o.block().connected_power.get() && std::ptr::eq(o.team(), this.team()) && (o.block() as &dyn ContentT).find_class::<PowerNode>().is_none() {
                        self.links.borrow_mut()[i] = Some(o.clone());
                        self.dests.borrow_mut()[i] = Vars::world().tile(wx, wy);
                        break;
                    }
                }
            }

            let next = self.links.borrow()[i].clone();
            let same = match (&next, &prev) {
                (None, None) => true,
                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                _ => false,
            };
            if !same {
                // unlink the previous one
                if let Some(prev) = &prev {
                    if prev.is_added() {
                        prev.power().as_mut().unwrap().links.remove_value(this.pos());
                        this.power().as_mut().unwrap().links.remove_value(prev.pos());

                        let newgraph = PowerGraph::new();
                        newgraph.reflow(&me_rc);

                        if !Rc::ptr_eq(&prev.power().as_ref().unwrap().graph, &newgraph) {
                            let og = PowerGraph::new();
                            og.reflow(prev);
                        }
                    }
                }

                // link the new one
                if let Some(next) = &next {
                    this.power().as_mut().unwrap().links.add_unique(next.pos());
                    next.power().as_mut().unwrap().links.add_unique(this.pos());
                    let ng = next.power().as_ref().unwrap().graph.clone();
                    let mine = this.power().as_ref().unwrap().graph.clone();
                    mine.add_graph(&ng);
                }
            }
        }
    }
}

#[allow(unused_variables)]
impl BeamNode {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<BeamNode>().expect("ClassCastException: not a BeamNode");
        (PowerBlock::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::powerRange(), a.range.get(), StatUnit::blocks());
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (PowerBlock::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<BeamNode>().expect("ClassCastException: not a BeamNode");
        a.add_bar("power", crate::world::blocks::power::power_node::PowerNode::make_power_balance());
        a.add_bar("batteries", crate::world::blocks::power::power_node::PowerNode::make_battery_balance());
    }

}
