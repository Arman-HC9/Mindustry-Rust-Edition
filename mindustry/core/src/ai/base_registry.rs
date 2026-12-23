// port of: Mindustry-160.8/core/src/mindustry/ai/BaseRegistry.java

//! Port notes: `reqParts` (`ObjectMap<Content, Seq<BasePart>>`) is keyed by the address of the content, and only looked
//! up (never iterated in an order-sensitive way: each list is sorted independently).

use std::collections::HashMap;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;

use crate::ctype::content::ContentT;
use crate::game::schematic::{Schematic, Stile};
use crate::game::schematics::Schematics;
use crate::io::type_io::JObj;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::blocks::environment::ore_block::OreBlock;
use crate::world::blocks::production::drill::Drill;
use crate::world::blocks::production::pump::Pump;
use crate::world::blocks::sandbox::item_source::ItemSource;
use crate::world::blocks::sandbox::liquid_source::LiquidSource;
use crate::world::blocks::storage::core_block::CoreBlock;
use crate::world::meta::build_visibility::BuildVisibility;

fn key(c: &'static dyn ContentT) -> usize {
    c as *const dyn ContentT as *const () as usize
}

#[derive(Default)]
pub struct BaseRegistry {
    /// cores, sorted by tier
    pub cores: Vec<Rc<BasePart>>,
    /// parts with no requirement
    pub parts: Vec<Rc<BasePart>>,
    pub req_parts: HashMap<usize, Vec<Rc<BasePart>>>,
    pub ores: HashMap<usize, &'static dyn BlockT>,
    pub ore_floors: HashMap<usize, &'static dyn BlockT>,
}

impl BaseRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// `forResource(Content item)`
    pub fn for_resource(&self, item: &'static dyn ContentT) -> Vec<Rc<BasePart>> {
        self.req_parts.get(&key(item)).cloned().unwrap_or_default()
    }

    pub fn load(&mut self) {
        self.cores.clear();
        self.parts.clear();
        self.req_parts.clear();

        // load ore types and corresponding items
        for block in Vars::content().blocks().iter().copied() {
            let c: &'static dyn ContentT = block;
            let drop = block.block().item_drop.get();
            if c.find_class::<OreBlock>().is_some()
                && drop.is_some_and(|d| !self.ores.contains_key(&key(d)))
                && !Floor::of_block(block).wall_ore.get()
            {
                self.ores.insert(key(drop.unwrap()), block);
            } else if block.block().is_floor() {
                if let Some(d) = Floor::of_block(block).item_drop.get() {
                    self.ore_floors.entry(key(d)).or_insert(block);
                }
            }
        }

        let text = Core::files().internal("basepartnames").read_string();
        let names = arc_core::rt::java::split_char(&text, '\n');

        for name in names {
            let schem = Schematics::read_file(&Core::files().internal(&format!("baseparts/{name}"))).expect("IOException: baseparts");
            let mut schem: Schematic = schem;

            let mut part = BasePart::new(schem.copy_data());
            let mut v1 = arc_core::math::geom::vec2::Vec2::default();
            let mut drills = 0;

            for tile in schem.tiles.iter() {
                let bc: &'static dyn ContentT = tile.block;
                // keep track of core type
                if bc.find_class::<CoreBlock>().is_some() {
                    part.core = Some(tile.block);
                }

                // save the required resource based on item source - multiple sources are not allowed
                if bc.find_class::<ItemSource>().is_some() {
                    if let Some(JObj::Content(c)) = &tile.config {
                        part.required = Some(*c);
                    }
                }

                // same for liquids - this is not used yet
                if bc.find_class::<LiquidSource>().is_some() {
                    if let Some(JObj::Content(c)) = &tile.config {
                        part.required = Some(*c);
                    }
                }

                // calculate averages
                if bc.find_class::<Drill>().is_some() || bc.find_class::<Pump>().is_some() {
                    let off = tile.block.block().offset.get();
                    v1.add_xy(tile.x as f32 * Vars::tilesize as f32 + off, tile.y as f32 * Vars::tilesize as f32 + off);
                    drills += 1;
                }
            }
            schem.tiles.retain(|s| !std::ptr::eq(s.block.block().build_visibility.get(), BuildVisibility::sandboxOnly()));
            part.schematic = schem.copy_data();

            part.tier = schem
                .tiles
                .iter()
                .map(|s| Mathf::pow(s.block.block().build_time.get() / s.block.block().build_cost_multiplier.get(), 1.4))
                .sum();

            let core = part.core.is_some();
            let required = part.required;
            let drills_center = if drills > 0 {
                v1.scl(1.0 / drills as f32).scl(1.0 / Vars::tilesize as f32);
                Some((v1.x as i32, v1.y as i32))
            } else {
                None
            };
            match drills_center {
                Some((cx, cy)) => {
                    part.center_x = cx;
                    part.center_y = cy;
                }
                None => {
                    part.center_x = part.schematic.width / 2;
                    part.center_y = part.schematic.height / 2;
                }
            }
            let part = Rc::new(part);

            if core {
                self.cores.push(part.clone());
            } else if required.is_none() {
                self.parts.push(part.clone());
            }

            if let Some(r) = required {
                if !core {
                    self.req_parts.entry(key(r)).or_default().push(part.clone());
                }
            }
        }

        self.cores.sort_by(|a, b| arc_core::rt::java::float_compare(a.tier, b.tier).cmp(&0));
        self.parts.sort_by(|a, b| a.compare_to(b).cmp(&0));
        for arr in self.req_parts.values_mut() {
            arr.sort_by(|a, b| a.compare_to(b).cmp(&0));
        }
    }
}

pub struct BasePart {
    pub schematic: Schematic,

    // offsets for drills
    pub center_x: i32,
    pub center_y: i32,

    pub required: Option<&'static dyn ContentT>,
    pub core: Option<&'static dyn BlockT>,

    // total build cost
    pub tier: f32,
}

impl BasePart {
    pub fn new(schematic: Schematic) -> Self {
        Self { schematic, center_x: 0, center_y: 0, required: None, core: None, tier: 0.0 }
    }

    /// `compareTo(BasePart other)`
    pub fn compare_to(&self, other: &BasePart) -> i32 {
        arc_core::rt::java::float_compare(self.tier, other.tier)
    }
}

#[allow(dead_code)]
fn _unused(_: &Item, _: &Stile) {}
