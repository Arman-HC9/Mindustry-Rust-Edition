// port of: Mindustry-160.8/core/src/mindustry/game/Schematic.java

//! Port notes: `save()` is `Schematics::modify` (schematics are shared immutably). The `Publishable` methods that create the files of a
//! Steam workshop item are deferred with the Steam integration.

use arc_core::files::fi::Fi;
use arc_core::struct_::string_map::StringMap;

use crate::content::blocks::Blocks;
use crate::io::type_io::JObj;
use crate::type_::item_seq::ItemSeq;
use crate::world::block::BlockT;
use crate::world::blocks::power::power_generator::PowerGenerator;
use crate::world::blocks::storage::core_block::CoreBlock;

fn is<T: 'static>(b: &'static dyn BlockT) -> bool {
    (b as &dyn crate::ctype::content::ContentT).find_class::<T>().is_some()
}

/// `Schematic`
pub struct Schematic {
    pub tiles: Vec<Stile>,
    /// These are used for the schematic tag UI.
    pub labels: Vec<String>,
    /// Internal meta tags.
    pub tags: StringMap,
    pub width: i32,
    pub height: i32,
    pub file: Option<Fi>,
    /// Associated mod. If null, no mod is associated with this schematic.
    pub mod_: Option<std::rc::Rc<crate::mod_::mods::LoadedMod>>,
}

impl Schematic {
    /// A copy of the tiles, tags and size (without the file), as Java's `Schematic.tiles.copy()` users expect.
    pub fn copy_data(&self) -> Schematic {
        Schematic {
            tiles: self.tiles.clone(),
            labels: self.labels.clone(),
            tags: self.tags.clone(),
            width: self.width,
            height: self.height,
            file: self.file.clone(),
            mod_: self.mod_.clone(),
        }
    }

    /// `Schematic(Seq<Stile> tiles, StringMap tags, int width, int height)`
    pub fn new(tiles: Vec<Stile>, tags: StringMap, width: i32, height: i32) -> Schematic {
        Schematic { tiles, labels: Vec::new(), tags, width, height, file: None, mod_: None }
    }

    /// `powerProduction()`
    pub fn power_production(&self) -> f32 {
        self.tiles
            .iter()
            .map(|s| (s.block as &dyn crate::ctype::content::ContentT).find_class::<PowerGenerator>().map_or(0.0, |p| p.get_displayed_power_production()))
            .sum()
    }

    /// `powerConsumption()`
    pub fn power_consumption(&self) -> f32 {
        self.tiles.iter().map(|s| s.block.cons_power.get().map_or(0.0, |c| c.power_part().usage.get())).sum()
    }

    /// `requirements()`
    pub fn requirements(&self) -> ItemSeq {
        let mut requirements = ItemSeq::new();

        for t in &self.tiles {
            for stack in t.block.requirements.borrow().iter() {
                requirements.add_amount(stack.item, stack.amount);
            }
        }

        requirements
    }

    /// `hasCore()`
    pub fn has_core(&self) -> bool {
        self.tiles.iter().any(|s| is::<CoreBlock>(s.block))
    }

    /// `findCore()`
    pub fn find_core(&self) -> &'static dyn BlockT {
        match self.tiles.iter().find(|s| is::<CoreBlock>(s.block)) {
            Some(tile) => tile.block,
            None => panic!("IllegalArgumentException: Schematic is missing a core!"),
        }
    }

    /// `name()`
    pub fn name(&self) -> String {
        self.tags.get(&"name".to_string()).cloned().unwrap_or_else(|| "unknown".into())
    }

    /// `description()`
    pub fn description(&self) -> String {
        self.tags.get(&"description".to_string()).cloned().unwrap_or_default()
    }

    /// `getSteamID()`
    pub fn get_steam_id(&self) -> Option<String> {
        self.tags.get(&"steamid".to_string()).cloned()
    }

    /// `steamTitle()`
    pub fn steam_title(&self) -> String {
        self.name()
    }

    /// `steamDescription()`
    pub fn steam_description(&self) -> String {
        self.description()
    }

    /// `steamTag()`
    pub fn steam_tag(&self) -> &'static str {
        "schematic"
    }

    /// `compareTo(Schematic schematic)`
    pub fn compare_to(&self, schematic: &Schematic) -> i32 {
        arc_core::rt::java::string_compare_to(&self.name(), &schematic.name())
    }
}

/// `Schematic.Stile`
#[derive(Clone)]
pub struct Stile {
    pub block: &'static dyn BlockT,
    pub x: i16,
    pub y: i16,
    pub config: Option<JObj>,
    pub rotation: i8,
}

impl Stile {
    /// `Stile(Block block, int x, int y, Object config, byte rotation)`
    pub fn new(block: &'static dyn BlockT, x: i32, y: i32, config: Option<JObj>, rotation: i8) -> Stile {
        Stile { block, x: x as i16, y: y as i16, config, rotation }
    }

    /// pooling only
    /// `Stile()`
    pub fn new_empty() -> Stile {
        Stile { block: Blocks::air(), x: 0, y: 0, config: None, rotation: 0 }
    }

    /// `set(Stile other)`
    pub fn set(&mut self, other: &Stile) -> &mut Self {
        self.block = other.block;
        self.x = other.x;
        self.y = other.y;
        self.config = other.config.clone();
        self.rotation = other.rotation;
        self
    }

    /// `copy()`
    pub fn copy(&self) -> Stile {
        Stile::new(self.block, self.x as i32, self.y as i32, self.config.clone(), self.rotation)
    }
}
