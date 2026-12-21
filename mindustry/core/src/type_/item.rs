// port of: Mindustry-160.8/core/src/mindustry/type/Item.java

//! Port notes: an animated item (`frames > 0`, mod content) updates its own `full_icon`/`ui_icon` every frame; the
//! regions are values in Rust, so UI elements that copied them do not follow the animation as Java's shared
//! `TextureRegion` objects do.

use std::cell::Cell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::util::time::Time;

use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::{UnlockableContent, UnlockableExt};
use crate::game::event_type::Trigger;
use crate::logic::l_access::LAccess;
use crate::logic::l_var::LObj;
use crate::logic::senseable::{Senseable, Sensed};
use crate::vars::Vars;
use crate::world::blocks::environment::ore_block::OreBlock;
use crate::world::meta::stat::Stat;

pub struct Item {
    pub unlockable: UnlockableContent,
    pub color: Cell<Color>,
    /// how explosive this item is.
    pub explosiveness: Cell<f32>,
    /// flammability above 0.3 makes this eligible for item burners.
    pub flammability: Cell<f32>,
    /// how radioactive this item is.
    pub radioactivity: Cell<f32>,
    /// how electrically potent this item is.
    pub charge: Cell<f32>,
    /// drill hardness of the item
    pub hardness: Cell<i32>,
    /// base material cost of this item, used for calculating place times
    /// 1 cost = 1 tick added to build time
    pub cost: Cell<f32>,
    /// When this item is present in the build cost, a block's **default** health is multiplied by 1 + scaling, where
    /// 'scaling' is summed together for all item requirement types.
    pub health_scaling: Cell<f32>,
    /// if true, this item is of the lowest priority to drills.
    pub low_priority: Cell<bool>,
    /// If >0, this item is animated.
    pub frames: Cell<i32>,
    /// Number of generated transition frames between each frame
    pub transition_frames: Cell<i32>,
    /// Ticks in-between animation frames.
    pub frame_time: Cell<f32>,
    /// If true, this material is used by buildings. If false, this material will be incinerated in certain cores.
    pub buildable: Cell<bool>,
    pub hidden: Cell<bool>,
}

impl std::ops::Deref for Item {
    type Target = UnlockableContent;

    fn deref(&self) -> &UnlockableContent {
        &self.unlockable
    }
}

crate::impl_content!(Item, unlockable, Item::VT, unlockable);

impl Item {
    /// `createIcons(MultiPacker packer)`: the transition frames of animated items.
    fn create_icons_item(this: &dyn ContentT, packer: &mut crate::graphics::multi_packer::MultiPacker) {
        use crate::graphics::multi_packer::PageType;
        let i = this.find_class::<Item>().expect("ClassCastException: not an Item");
        let (frames, transition_frames) = (i.frames.get(), i.transition_frames.get());

        // create transitions
        if frames > 0 && transition_frames > 0 {
            let pixmaps: Vec<_> = (0..frames).map(|k| packer.get(&format!("{}{}", i.name, k + 1))).collect();

            for k in 0..frames {
                for j in 1..=transition_frames {
                    let f = j as f32 / (transition_frames + 1) as f32;
                    let index = k * (transition_frames + 1) + j;

                    let mut res = arc_core::graphics::pixmaps::Pixmaps::blend(&pixmaps[k as usize], &pixmaps[((k + 1) % frames) as usize], f);
                    packer.add_pixmap(PageType::main, &format!("{}-t{}", i.name, index), &res);
                    res.dispose();
                }
            }
        }
    }

    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.type.Item",
        create_icons: Self::create_icons_item,
        is_hidden: Self::is_hidden,
        load_icon: Self::load_icon,
        set_stats: Self::set_stats,
        to_string: Self::to_string,
        get_content_type: |_| ContentType::item,
        ..UnlockableContent::VT
    };

    /// The fields, before the constructor body runs.
    pub fn new_part(name: &str, color: Color) -> Item {
        Item {
            unlockable: UnlockableContent::new_part(name),
            color: Cell::new(color),
            explosiveness: Cell::new(0.0),
            flammability: Cell::new(0.0),
            radioactivity: Cell::new(0.0),
            charge: Cell::new(0.0),
            hardness: Cell::new(0),
            cost: Cell::new(1.0),
            health_scaling: Cell::new(0.0),
            low_priority: Cell::new(false),
            frames: Cell::new(0),
            transition_frames: Cell::new(0),
            frame_time: Cell::new(5.0),
            buildable: Cell::new(true),
            hidden: Cell::new(false),
        }
    }

    /// `Item(String name, Color color)`
    pub fn new_color(name: &str, color: Color) -> &'static Item {
        let item = leak(Item::new_part(name, color));
        UnlockableContent::init(item);
        item
    }

    /// `Item(String name)`
    pub fn new(name: &str) -> &'static Item {
        Self::new_color(name, Color::black)
    }

    fn of(this: &dyn ContentT) -> &Item {
        this.find_class::<Item>().unwrap()
    }

    fn is_hidden(this: &dyn ContentT) -> bool {
        Self::of(this).hidden.get()
    }

    fn load_icon(this: &dyn ContentT) {
        (UnlockableContent::VT.load_icon)(this);
        let item = Self::of(this);

        //animation code ""borrowed"" from Project Unity - original implementation by GlennFolker and sk7725
        let frames = item.frames.get();
        if frames > 0 {
            let transition_frames = item.transition_frames.get();
            let name = &item.name;
            let atlas = Core::atlas();
            let mut regions: Vec<Option<TextureRegion>> = vec![None; (frames * (transition_frames + 1)) as usize];
            if transition_frames <= 0 {
                for i in 1..=frames {
                    regions[(i - 1) as usize] = Some(atlas.find(&format!("{name}{i}")));
                }
            } else {
                for i in 0..frames {
                    regions[(i * (transition_frames + 1)) as usize] = Some(atlas.find(&format!("{name}{}", i + 1)));
                    for j in 1..=transition_frames {
                        let index = i * (transition_frames + 1) + j;
                        regions[index as usize] = Some(atlas.find(&format!("{name}-t{index}")));
                    }
                }
            }
            let regions: Vec<TextureRegion> = regions.into_iter().map(Option::unwrap).collect();

            let this: &'static Item = Self::of(this.this());
            let regions = Rc::new(regions);
            Events::run(Trigger::update, move || {
                let frame = (Time::get().global_time / this.frame_time.get()) as i32 % regions.len() as i32;
                let region = &regions[frame as usize];
                if let Some(full) = this.full_icon.borrow_mut().as_mut() {
                    full.set_region(region);
                }
                if let Some(ui) = this.ui_icon.borrow_mut().as_mut() {
                    ui.set_region(region);
                }
            });
        }
    }

    fn set_stats(this: &dyn ContentT) {
        let item = Self::of(this);
        let mut stats = item.stats.borrow_mut();
        stats.add_percent(Stat::explosiveness(), item.explosiveness.get());
        stats.add_percent(Stat::flammability(), item.flammability.get());
        stats.add_percent(Stat::radioactivity(), item.radioactivity.get());
        stats.add_percent(Stat::charge(), item.charge.get());
    }

    fn to_string(this: &dyn ContentT) -> String {
        Self::of(this).localized_name.borrow().clone()
    }

    /// Allocates a new array containing all items that generate ores.
    /// `getAllOres()`
    pub fn get_all_ores() -> Vec<&'static Item> {
        Vars::content().blocks().into_iter().filter(|b| (*b as &dyn ContentT).is::<OreBlock>()).filter_map(|b| b.item_drop.get()).collect()
    }
}

impl Senseable for Item {
    /// `sense(LAccess sensor)`
    fn sense(&self, sensor: LAccess) -> f64 {
        match sensor {
            LAccess::color => self.color.get().to_double_bits(),
            LAccess::id => self.get_logic_id() as f64,
            _ => f64::NAN,
        }
    }

    /// `senseObject(LAccess sensor)`
    fn sense_object(&self, sensor: LAccess) -> Sensed {
        if sensor == LAccess::name { Sensed::Value(Some(LObj::Str(self.name.as_str().into()))) } else { Sensed::NoSensed }
    }
}

/// `mindustry.type.Item` for reflection.
pub static ITEM_CLASS: arc_core::rt::reflect::Class =
    arc_core::rt::reflect::Class::plain("mindustry.type.Item", Some(&crate::ctype::content::UNLOCKABLE_CONTENT_CLASS));
crate::content_value!(Item, &ITEM_CLASS);

/// `Content` does not override `equals`: identity.
impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

/// `Content` does not override `hashCode`: an identity hash (Java's differs on every run; only lookups use it).
impl arc_core::rt::java::JavaHash for &'static Item {
    fn java_hash(&self) -> i32 {
        *self as *const Item as usize as i32
    }
}
