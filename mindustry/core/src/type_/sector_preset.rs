// port of: Mindustry-160.8/core/src/mindustry/type/SectorPreset.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::util::log::Log;

use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::UnlockableContent;
use crate::game::rules::Rules;
use crate::graphics::pal::Pal;
use crate::maps::generators::file_map_generator::FileMapGenerator;
use crate::type_::planet::Planet;
use crate::type_::sector::Sector;

pub struct SectorPreset {
    pub unlockable: UnlockableContent,
    pub generator: RefCell<Option<Rc<FileMapGenerator>>>,
    pub planet: Cell<Option<&'static Planet>>,
    pub sector: RefCell<Option<Rc<Sector>>>,

    pub capture_wave: Cell<i32>,
    pub rules: RefCell<Rc<dyn Fn(&mut Rules)>>,
    /// Difficulty, 0-10.
    pub difficulty: Cell<f32>,
    pub start_wave_time_multiplier: Cell<f32>,
    pub add_starting_items: Cell<bool>,
    pub no_lighting: Cell<bool>,
    /// If true, this is the last sector in its planetary campaign.
    pub is_last_sector: Cell<bool>,
    /// If true, this sector must be unlocked before landing is permitted.
    pub require_unlock: Cell<bool>,
    /// If true, the icon and name is shown, even when it's a 'hidden' always-unlocked sector.
    pub show_hidden: Cell<bool>,
    pub show_sector_land_info: Cell<bool>,
    /// If true, uses this sector's launch fields instead
    pub override_launch_defaults: Cell<bool>,
    /// Whether to allow users to specify a custom launch schematic for this map.
    pub allow_launch_schematics: Cell<bool>,
    /// Whether to allow users to specify the resources they take to this map.
    pub allow_launch_loadout: Cell<bool>,
    /// If true, switches to attack mode after waves end.
    pub attack_after_waves: Cell<bool>,
    /// The original position of this sector; used for migration. Internal use for vanilla campaign only!
    pub original_position: Cell<i32>,
    /// Sectors that prevent this sector from being landed on until they are completed.
    pub shield_sectors: RefCell<Vec<Rc<Sector>>>,
    /// Set to false to disable outline generation.
    pub outline: Cell<bool>,
    pub outline_radius: Cell<i32>,
    pub outline_color: Cell<Color>,

    /// (private in Java, but readable from JSON)
    pub file_name: RefCell<Option<String>>,
}

impl std::ops::Deref for SectorPreset {
    type Target = UnlockableContent;

    fn deref(&self) -> &UnlockableContent {
        &self.unlockable
    }
}

crate::impl_content!(SectorPreset, unlockable, SectorPreset::VT, unlockable);
crate::content_value!(SectorPreset, &SECTOR_PRESET_CLASS);

pub static SECTOR_PRESET_CLASS: arc_core::rt::reflect::Class =
    arc_core::rt::reflect::Class::plain("mindustry.type.SectorPreset", Some(&crate::ctype::content::UNLOCKABLE_CONTENT_CLASS));

impl SectorPreset {
    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.type.SectorPreset",
        create_icons: |this, packer| {
            let s = this.find_class::<SectorPreset>().expect("ClassCastException: not a SectorPreset");
            let name = format!("sector-{}", s.unlockable.name);
            if s.outline.get() && arc_core::core::Core::atlas().has(&name) {
                let (c, r) = (s.outline_color.get(), s.outline_radius.get());
                crate::ctype::unlockable_content::make_outline(crate::graphics::multi_packer::PageType::ui, packer, &arc_core::core::Core::atlas().find(&name), false, &c, r, r);
            }
        },
        load_icon: |this| {
            // (`Icon.terrain != null`)
            if crate::gen_::Icon::icons().is_empty() {
                return;
            }
            let Some(terrain) = crate::gen_::Icon::terrain().as_texture_region_drawable().and_then(|d| d.get_region()) else { return };
            let s = this.find_class::<SectorPreset>().expect("ClassCastException: not a SectorPreset");
            let icon = arc_core::core::Core::atlas().find_or(&format!("sector-{}", s.unlockable.name), &terrain);
            *s.unlockable.ui_icon.borrow_mut() = Some(icon.clone());
            *s.unlockable.full_icon.borrow_mut() = Some(icon);
        },
        get_content_type: |_| ContentType::sector,
        remove_content: Self::remove_content,
        init: Self::init_content,
        is_hidden: Self::is_hidden,
        ..UnlockableContent::VT
    };

    /// `SectorPreset(String name, @Nullable String fileName, LoadedMod mod)` (the constructor with no sector assigned)
    pub fn new_file(name: &str, file_name: Option<&str>) -> &'static SectorPreset {
        let p: &'static SectorPreset = leak(SectorPreset {
            unlockable: UnlockableContent::new_part(name),
            generator: RefCell::new(None),
            planet: Cell::new(None),
            sector: RefCell::new(None),
            capture_wave: Cell::new(0),
            rules: RefCell::new(Rc::new(|_| {})),
            difficulty: Cell::new(0.0),
            start_wave_time_multiplier: Cell::new(2.0),
            add_starting_items: Cell::new(false),
            no_lighting: Cell::new(false),
            is_last_sector: Cell::new(false),
            require_unlock: Cell::new(true),
            show_hidden: Cell::new(false),
            show_sector_land_info: Cell::new(true),
            override_launch_defaults: Cell::new(false),
            allow_launch_schematics: Cell::new(false),
            allow_launch_loadout: Cell::new(false),
            attack_after_waves: Cell::new(false),
            original_position: Cell::new(0),
            shield_sectors: RefCell::new(Vec::new()),
            outline: Cell::new(true),
            outline_radius: Cell::new(5),
            outline_color: Cell::new(Pal::gray),
            file_name: RefCell::new(file_name.map(str::to_string)),
        });
        UnlockableContent::init(p);
        // `rules = rules -> rules.winWave = captureWave`
        *p.rules.borrow_mut() = Rc::new(move |rules: &mut Rules| rules.win_wave = p.capture_wave.get());
        p
    }

    /// `SectorPreset(String name, Planet planet, int sector)`
    pub fn new(name: &str, planet: &'static Planet, sector: i32) -> &'static SectorPreset {
        Self::new_name_file(name, None, planet, sector)
    }

    /// `SectorPreset(String name, String fileName, Planet planet, int sector)`
    pub fn new_name_file(name: &str, file_name: Option<&str>, planet: &'static Planet, sector: i32) -> &'static SectorPreset {
        let p = Self::new_file(name, file_name);
        p.initialize(planet, sector);
        p
    }

    fn of(this: &dyn ContentT) -> &SectorPreset {
        this.find_class::<SectorPreset>().unwrap()
    }

    /// `initialize(Planet planet, int sector)`
    pub fn initialize(&'static self, planet: &'static Planet, sector: i32) {
        self.initialize_override(planet, sector, false);
    }

    /// `initialize(Planet planet, int sector, boolean override)`
    pub fn initialize_override(&'static self, planet: &'static Planet, sector: i32, override_: bool) {
        let mut sector = sector;
        self.planet.set(Some(planet));
        if self.generator.borrow().is_none() {
            let file = self.file_name.borrow().clone().unwrap_or_else(|| self.name.clone());
            *self.generator.borrow_mut() = Some(Rc::new(FileMapGenerator::new_named(&file, self)));
        }
        self.original_position.set(sector);
        if !override_ {
            // auto remap based on data
            if let Some(data) = planet.get_data() {
                sector = data.presets.get_or(&self.name, sector);
            }
        }
        let len = planet.sectors.borrow().len() as i32;
        sector %= len;
        let sectors = planet.sectors.borrow();
        *self.sector.borrow_mut() = Some(sectors[if sector == -1 { 0 } else { sector } as usize].clone());
        drop(sectors);

        if sector != -1 {
            planet.preset(sector, self);
        } else {
            Log::warn(&format!("Preset '{}' doesn't have a sector assigned.", self.name), &[]);
        }
    }

    /// The sector of this preset (non-null once `initialize` ran).
    pub fn sector(&self) -> Rc<Sector> {
        self.sector.borrow().clone().expect("NullPointerException: sector")
    }

    /// The map generator of this preset (non-null once `initialize` ran).
    pub fn generator(&self) -> Rc<FileMapGenerator> {
        self.generator.borrow().clone().expect("NullPointerException: generator")
    }

    fn remove_content(this: &dyn ContentT) {
        (UnlockableContent::VT.remove_content)(this);
        let p = Self::of(this);
        let mut s = p.sector.borrow_mut();
        if let Some(sec) = s.as_ref() {
            if sec.preset.get().is_some_and(|q| std::ptr::eq(q, p)) {
                sec.preset.set(None);
            }
        }
        let _ = &mut s;
    }

    fn init_content(this: &dyn ContentT) {
        (UnlockableContent::VT.init)(this);
        let p = Self::of(this);

        // note that sectors can only have one visual shield target
        let sector = p.sector.borrow().clone();
        for other in p.shield_sectors.borrow().iter() {
            *other.shield_target.borrow_mut() = sector.clone();
        }
    }

    fn is_hidden(this: &dyn ContentT) -> bool {
        Self::of(this).description.borrow().is_none()
    }
}
