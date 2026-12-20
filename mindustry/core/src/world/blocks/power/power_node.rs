// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/PowerNode.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
#[allow(unused_imports)]
use arc_core::math::angles::Angles;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::geom::circle::Circle;
use arc_core::math::geom::intersector::Intersector;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use crate::core::world::World;
use crate::game::team::Team;
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::blocks::power::power_graph::PowerGraph;
use crate::world::edges::Edges;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::power::power_block::PowerBlock;

/// `PowerNode`
#[mindustry_attrs::loads]
pub struct PowerNode {
    pub power_block: PowerBlock,
    #[load("@-laser", fallback = "laser")]
    pub laser: RefCell<TextureRegion>,
    #[load("@-laser-end", fallback = "laser-end")]
    pub laser_end: RefCell<TextureRegion>,
    pub laser_range: Cell<f32>,
    pub max_nodes: Cell<i32>,
    pub autolink: Cell<bool>,
    pub draw_range: Cell<bool>,
    pub same_block_connection: Cell<bool>,
    pub laser_scale: Cell<f32>,
    pub use_lod: Cell<bool>,
    pub power_layer: Cell<f32>,
    pub laser_color1: Cell<Color>,
    pub laser_color2: Cell<Color>,
}

impl std::ops::Deref for PowerNode {
    type Target = PowerBlock;

    fn deref(&self) -> &PowerBlock {
        &self.power_block
    }
}

crate::impl_content!(PowerNode, power_block, PowerNode::VT, unlockable);
crate::impl_block!(PowerNode, PowerNode::BVT);

impl PowerNode {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.power.PowerNode", init: Self::init_content, ..PowerBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,
        change_placement_path: Self::cpp,
        draw_plan_config_top: Self::dpct,
        plan_config_clip_size: Self::pccs,
 build_type: Some(PowerNodeBuild::create), ..PowerBlock::BVT };

    /// The fields and the constructor body of `PowerNode(String name)`.
    pub fn new_part(name: &str) -> PowerNode {
        let this = PowerNode {
            power_block: PowerBlock::new_part(name),
            laser: RefCell::new(Default::default()),
            laser_end: RefCell::new(Default::default()),
            laser_range: Cell::new(6.0),
            max_nodes: Cell::new(3),
            autolink: Cell::new(true),
            draw_range: Cell::new(true),
            same_block_connection: Cell::new(false),
            laser_scale: Cell::new(0.25),
            use_lod: Cell::new(true),
            power_layer: Cell::new(crate::graphics::layer::Layer::power),
            laser_color1: Cell::new(Color::white),
            laser_color2: Cell::new(crate::graphics::pal::Pal::powerLight),
        };
        this.configurable.set(true);
        this.ignore_resize_config.set(true);
        this.consumes_power.set(false);
        this.outputs_power.set(false);
        this.can_overdrive.set(false);
        this.swap_diagonal_placement.set(true);
        this.schematic_priority.set(-10);
        this.draw_disabled.set(false);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        this.destructible.set(true);
        this.delay_landing_config.set(true);
        this.draw_cached.set(true);
        this.update.set(false);
        this.config(ConfigKind::Int, |entity, value| {
            if let JObj::Int(v) = value {
                PowerNode::config_link(entity, *v);
            }
        });
        this.config(ConfigKind::Point2Array, |tile, value| {
            if let JObj::Point2Array(points) = value {
                let old: Vec<i32> = {
                    let p = tile.power();
                    p.as_ref().unwrap().links.as_slice().to_vec()
                };
                for o in old {
                    PowerNode::config_link(tile, o);
                }

                for p in points {
                    PowerNode::config_link(tile, Point2::pack(p.x + tile.tile_x(), p.y + tile.tile_y()));
                }
            }
        });
        this
    }

    /// `PowerNode(String name)`
    pub fn new(name: &str) -> &'static PowerNode {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

thread_local! {
    /// `maxRange`: the maximum range of all power nodes on the map
    static MAX_RANGE: Cell<f32> = const { Cell::new(0.0) };
}

impl PowerNode {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::block::Block::init_block(c);
        let this = c.find_class::<PowerNode>().expect("ClassCastException: not a PowerNode");
        this.clip_size.set(arc_core::math::mathf::java_fmax(this.clip_size.get(), this.laser_range.get() * Vars::tilesize as f32));
    }

    /// the handler of `config(Integer.class, ...)`: toggles the link with the building at `value`
    pub fn config_link(entity: &Rc<dyn Buildingc>, value: i32) {
        let me = entity.block();
        let node = (me as &dyn ContentT).find_class::<PowerNode>().expect("PowerNode");
        let other = Vars::world().build_pos(value);
        let contains = entity.power().as_ref().unwrap().links.contains(value);
        let valid = other.as_ref().is_some_and(|o| o.power().is_some());

        if contains {
            // unlink
            entity.power().as_mut().unwrap().links.remove_value(value);
            if valid {
                other.as_ref().unwrap().power().as_mut().unwrap().links.remove_value(entity.pos());
            }

            let newgraph = PowerGraph::new();
            newgraph.reflow(entity);
            newgraph.update();

            if valid {
                let og_differs = !Rc::ptr_eq(&other.as_ref().unwrap().power().as_ref().unwrap().graph, &newgraph);
                if og_differs {
                    let og = PowerGraph::new();
                    og.reflow(other.as_ref().unwrap());
                    og.update();
                }
            }
        } else if node.link_valid(entity, other.as_ref()) && valid && entity.power().as_ref().unwrap().links.size < node.max_nodes.get() {
            let other = other.unwrap();
            entity.power().as_mut().unwrap().links.add_unique(other.pos());

            if std::ptr::eq(other.team(), entity.team()) {
                other.power().as_mut().unwrap().links.add_unique(entity.pos());
            }

            let g = other.power().as_ref().unwrap().graph.clone();
            let mine = entity.power().as_ref().unwrap().graph.clone();
            mine.add_graph(&g);
        }
    }

    fn overlaps_other(&self, srcx: f32, srcy: f32, other: &Rc<Tile>, range: f32) -> bool {
        let mut r = Rect::default();
        Intersector::overlaps(&Circle::new(srcx, srcy, range), other.get_hitbox(&mut r))
    }

    fn overlaps_block(&self, srcx: f32, srcy: f32, other: &Rc<Tile>, other_block: &dyn BlockT, range: f32) -> bool {
        let ts = Vars::tilesize as f32;
        let mut r = Rect::default();
        r.set_centered_wh(other.worldx() + other_block.offset.get(), other.worldy() + other_block.offset.get(), other_block.size.get() as f32 * ts, other_block.size.get() as f32 * ts);
        Intersector::overlaps(&Circle::new(srcx, srcy, range), &r)
    }

    fn overlaps_buildings(&self, src: &Rc<dyn Buildingc>, other: &Rc<dyn Buildingc>, range: f32) -> bool {
        self.overlaps_other(src.x(), src.y(), &other.tile(), range)
    }

    /// `overlaps(Tile src, Tile other)`
    pub fn overlaps_tiles(&self, src: Option<&Rc<Tile>>, other: Option<&Rc<Tile>>) -> bool {
        let (Some(src), Some(other)) = (src, other) else { return true };
        let ts = Vars::tilesize as f32;
        let off = self.offset.get();
        let mut r = Rect::default();
        r.set_size_xy(self.size.get() as f32 * ts).set_center(other.worldx() + off, other.worldy() + off);
        Intersector::overlaps(&Circle::new(src.worldx() + off, src.worldy() + off, self.laser_range.get() * ts), &r)
    }

    /// `linkValid(Building tile, Building link)`
    /// `setupColor(float satisfaction)`
    pub fn setup_color(&self, satisfaction: f32) {
        use arc_core::graphics::g2d::draw::Draw;
        let mut c = self.laser_color1.get();
        c.lerp(&self.laser_color2.get(), (1.0 - satisfaction) * 0.86 + arc_core::math::mathf::Mathf::absin_time(3.0, 0.1));
        c.a = crate::core::renderer::Renderer::laser_opacity() * if self.use_lod.get() { crate::graphics::lod::STATE.get().alpha2 } else { 1.0 };
        Draw::color_c(&c);
    }

    /// `drawLaser(float x1, float y1, float x2, float y2, int size1, int size2)`
    pub fn draw_laser(&self, x1: f32, y1: f32, x2: f32, y2: f32, size1: i32, size2: i32) {
        self.draw_laser_light(x1, y1, x2, y2, size1, size2, true);
    }

    /// `drawLaser(float x1, float y1, float x2, float y2, int size1, int size2, boolean light)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_laser_light(&self, x1: f32, y1: f32, x2: f32, y2: f32, size1: i32, size2: i32, light: bool) {
        use arc_core::math::angles::Angles;
        use arc_core::math::mathf::Mathf;
        let tilesize = crate::vars::Vars::tilesize as f32;
        let angle1 = Mathf::angle(x2 - x1, y2 - y1);
        let _ = Angles::angle(x1, y1, x2, y2);
        let (vx, vy) = (Mathf::cos_deg(angle1), Mathf::sin_deg(angle1));
        let len1 = size1 as f32 * tilesize / 2.0 - 1.5;
        let len2 = size2 as f32 * tilesize / 2.0 - 1.5;

        let laser_end = self.laser_end.borrow();
        crate::graphics::drawf::Drawf::laser_lod(&self.laser.borrow(), &laser_end, &laser_end, x1 + vx * len1, y1 + vy * len1, x2 - vx * len2, y2 - vy * len2, self.laser_scale.get(), light, self.use_lod.get());
    }

    pub fn link_valid(&self, tile: &Rc<dyn Buildingc>, link: Option<&Rc<dyn Buildingc>>) -> bool {
        self.link_valid_check(tile, link, true)
    }

    /// `linkValid(Building tile, Building link, boolean checkMaxNodes)`
    pub fn link_valid_check(&self, tile: &Rc<dyn Buildingc>, link: Option<&Rc<dyn Buildingc>>, check_max_nodes: bool) -> bool {
        let Some(link) = link else { return false };
        if Rc::ptr_eq(tile, link)
            || !link.block().has_power.get()
            || !link.block().connected_power.get()
            || !std::ptr::eq(tile.team(), link.team())
            || (self.same_block_connection.get() && !std::ptr::addr_eq(tile.block() as *const dyn BlockT, link.block() as *const dyn BlockT))
        {
            return false;
        }

        let ts = Vars::tilesize as f32;
        let link_node = (link.block() as &dyn ContentT).find_class::<PowerNode>();
        if self.overlaps_buildings(tile, link, self.laser_range.get() * ts) || link_node.is_some_and(|n| n.overlaps_buildings(link, tile, n.laser_range.get() * ts)) {
            if check_max_nodes {
                if let Some(node) = link_node {
                    let p = link.power();
                    let p = p.as_ref().unwrap();
                    return p.links.size < node.max_nodes.get() || p.links.contains(tile.pos());
                }
            }
            return true;
        }
        false
    }

    /// `insulated(Tile tile, Tile other)`
    pub fn insulated_tiles(tile: &Tile, other: &Tile) -> bool {
        Self::insulated(tile.x.get() as i32, tile.y.get() as i32, other.x.get() as i32, other.y.get() as i32)
    }

    /// `insulated(Building tile, Building other)`
    pub fn insulated_builds(tile: &dyn Buildingc, other: &dyn Buildingc) -> bool {
        Self::insulated(tile.tile_x(), tile.tile_y(), other.tile_x(), other.tile_y())
    }

    /// `insulated(int x, int y, int x2, int y2)`
    pub fn insulated(x: i32, y: i32, x2: i32, y2: i32) -> bool {
        World::raycast(x, y, x2, y2, |wx, wy| Vars::world().build(wx, wy).is_some_and(|t| t.is_insulated()))
    }

    /// `getPotentialLinks(Tile tile, Team team, Cons<Building> others)`
    pub fn get_potential_links(&self, tile: &Rc<Tile>, team: &'static Team, mut others: impl FnMut(&Rc<dyn Buildingc>)) {
        if !self.autolink.get() {
            return;
        }

        let mut graphs: Vec<Rc<PowerGraph>> = Vec::new();
        let ts = Vars::tilesize as f32;
        let tx = tile.x.get() as f32 * ts + self.offset.get();
        let ty = tile.y.get() as f32 * ts + self.offset.get();
        let range = self.laser_range.get() * ts;
        let size = self.size.get();
        let is_adjacent = |other: &Rc<dyn Buildingc>| {
            Edges::get_edges(size).iter().any(|p| Vars::world().tile(tile.x.get() as i32 + p.x, tile.y.get() as i32 + p.y).is_some_and(|t| t.build().is_some_and(|b| Rc::ptr_eq(&b, other))))
        };
        let valid = |other: &Rc<dyn Buildingc>, graphs: &[Rc<PowerGraph>]| -> bool {
            let ob = other.block();
            let other_node = (ob as &dyn ContentT).find_class::<PowerNode>();
            !Rc::ptr_eq(&other.tile(), tile)
                && ob.connected_power.get()
                && other.power().is_some()
                && (ob.outputs_power.get() || ob.consumes_power.get() || other_node.is_some())
                && self.overlaps_other(tx, ty, &other.tile(), range)
                && std::ptr::eq(other.team(), team)
                && !graphs.iter().any(|g| Rc::ptr_eq(g, &other.power().as_ref().unwrap().graph))
                && !PowerNode::insulated_tiles(tile, &other.tile())
                && !(other_node.is_some_and(|n| other.power().as_ref().unwrap().links.size >= n.max_nodes.get()))
                && !is_adjacent(other)
        };

        let mut temp_builds: Vec<Rc<dyn Buildingc>> = Vec::new();

        for p in Edges::get_edges(size) {
            if let Some(other) = tile.nearby(p.x, p.y) {
                if std::ptr::eq(other.team(), team) {
                    if let Some(b) = other.build() {
                        if let Some(pw) = b.power().as_ref() {
                            graphs.push(pw.graph.clone());
                        }
                    }
                }
            }
        }

        if let Some(b) = tile.build() {
            if let Some(pw) = b.power().as_ref() {
                graphs.push(pw.graph.clone());
            }
        }

        let world_range = self.laser_range.get() * ts;
        let data = team.data();
        if let Some(tree) = data.building_tree.borrow().as_ref() {
            tree.intersect_each(tile.worldx() - world_range, tile.worldy() - world_range, world_range * 2.0, world_range * 2.0, &mut |build| {
                if valid(build, &graphs) && !temp_builds.iter().any(|b| Rc::ptr_eq(b, build)) {
                    temp_builds.push(build.clone());
                }
            });
        }

        // `tempBuilds.sort`: nodes first, then by distance
        temp_builds.sort_by(|a, b| {
            let an = (a.block() as &dyn ContentT).find_class::<PowerNode>().is_some();
            let bn = (b.block() as &dyn ContentT).find_class::<PowerNode>().is_some();
            if an != bn {
                return if an { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
            }
            let da = Mathf::dst2(a.x(), a.y(), tile.worldx(), tile.worldy());
            let db = Mathf::dst2(b.x(), b.y(), tile.worldx(), tile.worldy());
            arc_core::rt::java::float_compare(da, db).cmp(&0)
        });

        let mut return_int = 0;
        let candidates = temp_builds.clone();
        for t in candidates.iter() {
            if valid(t, &graphs) {
                let n = return_int;
                return_int += 1;
                if n < self.max_nodes.get() {
                    graphs.push(t.power().as_ref().unwrap().graph.clone());
                    others(t);
                }
            }
        }
    }

    /// Iterates through linked nodes of a block at a tile. All returned buildings are power nodes.
    /// `getNodeLinks(Tile tile, Block block, Team team, Cons<Building> others)`
    pub fn get_node_links(tile: &Rc<Tile>, block: &dyn BlockT, team: &'static Team, mut others: impl FnMut(&Rc<dyn Buildingc>)) {
        let mut graphs: Vec<Rc<PowerGraph>> = Vec::new();
        let ts = Vars::tilesize as f32;
        let size = block.size.get();
        let is_adjacent = |other: &Rc<dyn Buildingc>| {
            Edges::get_edges(size).iter().any(|p| Vars::world().tile(tile.x.get() as i32 + p.x, tile.y.get() as i32 + p.y).is_some_and(|t| t.build().is_some_and(|b| Rc::ptr_eq(&b, other))))
        };
        let valid = |other: &Rc<dyn Buildingc>, graphs: &[Rc<PowerGraph>]| -> bool {
            let Some(node) = (other.block() as &dyn ContentT).find_class::<PowerNode>() else { return false };
            !Rc::ptr_eq(&other.tile(), tile)
                && node.autolink.get()
                && other.power().as_ref().unwrap().links.size < node.max_nodes.get()
                && node.overlaps_block(other.x(), other.y(), tile, block, node.laser_range.get() * ts)
                && std::ptr::eq(other.team(), team)
                && !graphs.iter().any(|g| Rc::ptr_eq(g, &other.power().as_ref().unwrap().graph))
                && !PowerNode::insulated_tiles(tile, &other.tile())
                && !is_adjacent(other)
        };

        let mut temp_builds: Vec<Rc<dyn Buildingc>> = Vec::new();

        for p in Edges::get_edges(size) {
            if let Some(other) = tile.nearby(p.x, p.y) {
                if std::ptr::eq(other.team(), team) {
                    if let Some(b) = other.build() {
                        let consumes_both = block.consumes_power.get() && other.block().consumes_power.get() && !block.outputs_power.get() && !other.block().outputs_power.get();
                        if let Some(pw) = b.power().as_ref() {
                            if !consumes_both {
                                graphs.push(pw.graph.clone());
                            }
                        }
                    }
                }
            }
        }

        if let Some(b) = tile.build() {
            if let Some(pw) = b.power().as_ref() {
                graphs.push(pw.graph.clone());
            }
        }

        let range_world = MAX_RANGE.with(|m| m.get()) * ts;
        let data = team.data();
        if let Some(tree) = data.building_tree.borrow().as_ref() {
            tree.intersect_each(tile.worldx() - range_world, tile.worldy() - range_world, range_world * 2.0, range_world * 2.0, &mut |build| {
                if valid(build, &graphs) && !temp_builds.iter().any(|b| Rc::ptr_eq(b, build)) {
                    temp_builds.push(build.clone());
                }
            });
        }

        temp_builds.sort_by(|a, b| {
            let an = (a.block() as &dyn ContentT).find_class::<PowerNode>().is_some();
            let bn = (b.block() as &dyn ContentT).find_class::<PowerNode>().is_some();
            if an != bn {
                return if an { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
            }
            let da = Mathf::dst2(a.x(), a.y(), tile.worldx(), tile.worldy());
            let db = Mathf::dst2(b.x(), b.y(), tile.worldx(), tile.worldy());
            arc_core::rt::java::float_compare(da, db).cmp(&0)
        });

        let candidates = temp_builds.clone();
        for t in candidates.iter() {
            if valid(t, &graphs) {
                graphs.push(t.power().as_ref().unwrap().graph.clone());
                others(t);
            }
        }
    }
}

/// `PowerNode.PowerNodeBuild`
pub struct PowerNodeBuild {
    pub building: Building,
    /// the outer block (`PowerNode.this`)
    pub outer: &'static PowerNode,
}

impl std::ops::Deref for PowerNodeBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(PowerNodeBuild, building, PowerNodeBuild::VT);

impl PowerNodeBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw_configure: Self::draw_configure,
        on_configure_build_tapped: Self::on_configure_build_tapped,
        draw: Self::draw,
        draw_cached: Self::draw_cached,
        created: Self::created,
        placed: Self::placed,
        dropped: Self::dropped,
        config: Self::config,
        simple_class_name: |_| "PowerNodeBuild".to_string(),
        ..Building::VT
    };

    /// `drawCached()`
    pub fn draw_cached(this: &dyn Buildingc) {
        (Building::VT.draw)(this);
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let o = Self::of(this).outer;
        if Mathf::zero(crate::core::renderer::Renderer::laser_opacity()) || this.is_payload() || std::ptr::eq(this.team(), crate::game::team::Team::derelict()) {
            return;
        }

        Draw::z(o.power_layer.get());
        let (satisfaction, links) = {
            let power = this.power();
            let power = power.as_ref().expect("NullPointerException: power");
            (power.graph.get_satisfaction(), (0..power.links.size).map(|i| power.links.get(i)).collect::<Vec<_>>())
        };
        o.setup_color(satisfaction);

        for pos in links {
            let link = Vars::world().build_pos(pos);
            if !o.link_valid(&this.tile().build().unwrap(), link.as_ref()) {
                continue;
            }
            let link = link.unwrap();

            let lc: &'static dyn crate::ctype::content::ContentT = link.block().this();
            if lc.find_class::<PowerNode>().is_some() && link.id() >= this.id() {
                continue;
            }

            o.draw_laser(this.x(), this.y(), link.x(), link.y(), this.block().size.get(), link.block().size.get());
        }

        Draw::reset();
    }

    /// The fields of a new `PowerNodeBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PowerNodeBuild {
        let c: &'static dyn ContentT = outer;
        PowerNodeBuild {
            building: Building::new_part(),
            outer: c.find_class::<PowerNode>().expect("ClassCastException: not a PowerNode"),
        }
    }

    /// `new PowerNodeBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PowerNodeBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PowerNodeBuild {
        this.find_class::<PowerNodeBuild>().expect("ClassCastException: not a PowerNodeBuild")
    }

    /// `created()`
    pub fn created(this: &dyn Buildingc) {
        // Called when one is placed/loaded in the world
        let outer = Self::of(this).outer;
        if outer.autolink.get() && outer.laser_range.get() > MAX_RANGE.with(|m| m.get()) {
            MAX_RANGE.with(|m| m.set(outer.laser_range.get()));
        }

        (Building::VT.created)(this);
    }

    /// `placed()`
    pub fn placed(this: &dyn Buildingc) {
        if Vars::net().client() || this.power().as_ref().unwrap().links.size > 0 {
            return;
        }

        let outer = Self::of(this).outer;
        let tile = this.tile();
        let mut found: Vec<Rc<dyn Buildingc>> = Vec::new();
        outer.get_potential_links(&tile, this.team(), |other| found.push(other.clone()));
        for other in found {
            if !this.power().as_ref().unwrap().links.contains(other.pos()) {
                this.configure_any(Some(JObj::Int(other.pos())));
            }
        }

        (Building::VT.placed)(this);
    }

    /// `dropped()`
    pub fn dropped(this: &dyn Buildingc) {
        this.power().as_mut().unwrap().links.clear();
        this.update_power_graph();
    }

    /// `linked(Building other)`
    pub fn linked(this: &dyn Buildingc, other: &dyn Buildingc) -> bool {
        this.power().as_ref().unwrap().links.contains(other.pos())
    }

    /// `onConfigureBuildTapped(Building other)`
    pub fn on_configure_build_tapped(this: &dyn Buildingc, other: &Rc<dyn Buildingc>) -> bool {
        let me = Self::of(this);
        let Some(this_rc) = this.rc_buildingc() else { return true };
        if me.outer.link_valid(&this_rc, Some(other)) {
            this.configure(Some(JObj::Int(other.pos())));
            return false;
        }

        if Rc::ptr_eq(&this_rc, other) {
            // double tapped
            if other.power().as_ref().unwrap().links.size == 0 {
                // find links
                let mut points: Vec<Point2> = Vec::new();
                let tile = this.tile();
                let max_nodes = me.outer.max_nodes.get();
                me.outer.get_potential_links(&tile, this.team(), |link| {
                    if !PowerNode::insulated_builds(this, &**link) && (points.len() as i32) < max_nodes {
                        points.push(Point2::new(link.tile_x() - tile.x.get() as i32, link.tile_y() - tile.y.get() as i32));
                    }
                });
                this.configure(Some(JObj::Point2Array(points)));
            } else {
                // clear links
                this.configure(Some(JObj::Point2Array(Vec::new())));
            }
            this.deselect();
            return false;
        }

        true
    }

    /// `drawConfigure()`
    pub fn draw_configure(this: &dyn Buildingc) {
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let o = me.outer;
        let ts = Vars::tilesize as f32;
        let (x, y) = (this.x(), this.y());
        let tile = this.tile();

        Drawf::circles(x, y, this.block().size.get() as f32 * ts / 2.0 + 1.0 + arc_core::math::mathf::Mathf::absin_time(4.0, 1.0));

        if o.draw_range.get() {
            Drawf::circles(x, y, o.laser_range.get() * ts);

            let range = o.laser_range.get();
            let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
            let this_rc = this.rc_buildingc();
            for xx in ((tx as f32 - range - 2.0) as i32)..=((tx as f32 + range + 2.0) as i32) {
                for yy in ((ty as f32 - range - 2.0) as i32)..=((ty as f32 + range + 2.0) as i32) {
                    let link = Vars::world().build(xx, yy);

                    if let (Some(link), Some(me_rc)) = (link, this_rc.as_ref()) {
                        if !Rc::ptr_eq(&link, me_rc) && o.link_valid_check(me_rc, Some(&link), false) && Self::linked(this, &*link) {
                            Drawf::square_color(link.x(), link.y(), link.block().size.get() as f32 * ts / 2.0 + 1.0, Pal::place);
                        }
                    }
                }
            }

            arc_core::graphics::g2d::draw::Draw::reset();
        } else {
            let links: Vec<i32> = {
                let p = this.power();
                let p = p.as_ref().unwrap();
                (0..p.links.size).map(|i| p.links.get(i)).collect()
            };
            if let Some(me_rc) = this.rc_buildingc() {
                for i in links {
                    if let Some(link) = Vars::world().build_pos(i) {
                        if o.link_valid_check(&me_rc, Some(&link), false) {
                            Drawf::square_color(link.x(), link.y(), link.block().size.get() as f32 * ts / 2.0 + 1.0, Pal::place);
                        }
                    }
                }
            }
        }
    }

    /// `config()`
    pub fn config(this: &dyn Buildingc) -> Option<JObj> {
        let tile = this.tile();
        let p = this.power();
        let p = p.as_ref().unwrap();
        let mut out = Vec::with_capacity(p.links.size as usize);
        for i in 0..p.links.size {
            let mut pt = Point2::unpack(p.links.get(i));
            pt.sub_xy(tile.x.get() as i32, tile.y.get() as i32);
            out.push(pt);
        }
        Some(JObj::Point2Array(out))
    }
}

#[allow(unused_variables)]
impl PowerNode {

    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<PowerNode>().expect("ClassCastException: not a PowerNode");
        use arc_core::graphics::g2d::{draw::Draw, lines::Lines};
        let Some(tile) = crate::vars::Vars::world().tile(x, y) else { return };
        if !this_.autolink.get() {
            return;
        }
        let ts = crate::vars::Vars::tilesize as f32;
        let off = this_.offset.get();
        Lines::stroke(1.0);
        Draw::color_c(&crate::graphics::pal::Pal::placing);
        crate::graphics::drawf::Drawf::circles(x as f32 * ts + off, y as f32 * ts + off, this_.laser_range.get() * ts);

        this_.get_potential_links(&tile, crate::vars::Vars::player().team(), |other| {
            Draw::color_ca(&this_.laser_color1.get(), crate::core::renderer::Renderer::laser_opacity() * 0.5);
            this_.draw_laser(x as f32 * ts + off, y as f32 * ts + off, other.x(), other.y(), this_.size.get(), other.block().size.get());

            crate::graphics::drawf::Drawf::square_color(other.x(), other.y(), other.block().size.get() as f32 * ts / 2.0 + 2.0, crate::graphics::pal::Pal::place);
        });

        Draw::reset();
    }

    fn cpp(this: &dyn BlockT, points: &mut arc_core::struct_::seq::Seq<arc_core::math::geom::point2::Point2>, rotation: i32) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<PowerNode>().expect("ClassCastException: not a PowerNode");
        crate::input::placement::Placement::calculate_nodes(points, this.this(), rotation, |point, other| {
            this_.overlaps_tiles(crate::vars::Vars::world().tile(point.x, point.y).as_ref(), crate::vars::Vars::world().tile(other.x, other.y).as_ref())
        });
    }

    fn dpct(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<PowerNode>().expect("ClassCastException: not a PowerNode");
        let Some(crate::io::type_io::JObj::Point2Array(ps)) = plan.config.borrow().clone() else { return };
        this_.setup_color(1.0);
        for point in ps.iter() {
            let (fx, fy) = (plan.x.get() + point.x, plan.y.get() + point.y);
            let other_req = crate::world::block::Block::find_plan_size(list, fx, fy, 1, &mut |other| {
                other.block.get().is_some_and(|b| {
                    let s = b.size.get();
                    fx >= other.x.get() - ((s - 1) / 2) && fy >= other.y.get() - ((s - 1) / 2) && fx <= other.x.get() + s / 2 && fy <= other.y.get() + s / 2 && !std::rc::Rc::ptr_eq(other, plan) && b.has_power.get()
                })
            });
            let Some(other_req) = other_req else { continue };
            let Some(ob) = other_req.block.get() else { continue };
            this_.draw_laser_light(plan.drawx(), plan.drawy(), other_req.drawx(), other_req.drawy(), this_.size.get(), ob.size.get(), false);
        }
        arc_core::graphics::g2d::draw::Draw::color();
    }

    fn pccs(this: &dyn BlockT) -> f32 {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<PowerNode>().expect("ClassCastException: not a PowerNode");
        this_.laser_range.get() * crate::vars::Vars::tilesize as f32 * 2.0 + this_.size.get() as f32 * crate::vars::Vars::tilesize as f32
    }

}

#[allow(unused_variables)]
impl PowerNode {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<PowerNode>().expect("ClassCastException: not a PowerNode");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::powerRange(), a.laser_range.get(), StatUnit::blocks());
        stats.add_num(Stat::powerConnections(), a.max_nodes.get(), StatUnit::none());
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<PowerNode>().expect("ClassCastException: not a PowerNode");
        a.add_bar("power", PowerNode::make_power_balance());
        a.add_bar("batteries", PowerNode::make_battery_balance());
        let max_nodes = a.max_nodes.get();
        a.add_bar("connections", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.powerlines", &[arc_core::rt::message_format::FmtArg::Long(e1.power().as_ref().expect("power").links.size as i64), arc_core::rt::message_format::FmtArg::Long(max_nodes as i64)])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::items),
                std::rc::Rc::new(move || e2.power().as_ref().expect("power").links.size as f32 / max_nodes as f32),
            ))
        }));
    }

    /// `makePowerBalance()`
    pub fn make_power_balance() -> crate::world::block::BarFunc {
        use std::rc::Rc;
        Rc::new(|entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                Rc::new(move || {
                    let p = e1.power();
                    let g = &p.as_ref().expect("NullPointerException: power").graph;
                    let bal = g.get_power_balance();
                    arc_core::core::Core::bundle().format("bar.powerbalance", &[arc_core::rt::message_format::FmtArg::Str(format!("{}{}", if bal >= 0.0 { "+" } else { "" }, crate::core::ui::UI::format_amount((bal * 60.0) as i64)))])
                }),
                Rc::new(|| crate::graphics::pal::Pal::powerBar),
                Rc::new(move || {
                    let p = e2.power();
                    let g = &p.as_ref().expect("NullPointerException: power").graph;
                    arc_core::math::mathf::Mathf::clamp01(g.get_last_power_produced() / g.get_last_power_needed())
                }),
            ))
        })
    }

    /// `makeBatteryBalance()`
    pub fn make_battery_balance() -> crate::world::block::BarFunc {
        use std::rc::Rc;
        Rc::new(|entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                Rc::new(move || {
                    let p = e1.power();
                    let g = &p.as_ref().expect("NullPointerException: power").graph;
                    arc_core::core::Core::bundle().format("bar.powerstored", &[arc_core::rt::message_format::FmtArg::Str(crate::core::ui::UI::format_amount(g.get_last_power_stored() as i64)), arc_core::rt::message_format::FmtArg::Str(crate::core::ui::UI::format_amount(g.get_last_capacity() as i64))])
                }),
                Rc::new(|| crate::graphics::pal::Pal::powerBar),
                Rc::new(move || {
                    let p = e2.power();
                    let g = &p.as_ref().expect("NullPointerException: power").graph;
                    arc_core::math::mathf::Mathf::clamp01(g.get_last_power_stored() / g.get_last_capacity())
                }),
            ))
        })
    }

}

#[allow(unused_variables, unused_imports)]
impl PowerNodeBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (crate::gen_::building::Building::VT.draw_select)(this);

        if !me.outer.draw_range.get() {
            return;
        }

        arc_core::graphics::g2d::lines::Lines::stroke(1.0);

        arc_core::graphics::g2d::draw::Draw::color_c(&Pal::accent);
        Drawf::circles(x, y, me.outer.laser_range.get() * crate::vars::Vars::tilesize as f32);
        arc_core::graphics::g2d::draw::Draw::reset();
    }
}
