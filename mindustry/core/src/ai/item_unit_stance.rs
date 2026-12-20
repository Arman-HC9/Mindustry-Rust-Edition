// port of: Mindustry-160.8/core/src/mindustry/ai/ItemUnitStance.java

use arc_core::core::Core;
use arc_core::rt::global::Global;
use arc_core::rt::message_format::FmtArg;

use crate::ai::unit_stance::UnitStance;
use crate::ctype::content::{leak, ContentVt};
use crate::ctype::mappable_content::MappableContent;
use crate::type_::item::Item;

struct Statics {
    /// `itemToStance` (an ObjectMap keyed by items, only looked up)
    item_to_stance: Vec<(&'static Item, &'static ItemUnitStance)>,
    all: Vec<&'static ItemUnitStance>,
}

static STATICS: Global<Statics> = Global::lazy(|| Statics { item_to_stance: Vec::new(), all: Vec::new() });

/// `ItemUnitStance`
pub struct ItemUnitStance {
    pub stance: UnitStance,
    pub item: &'static Item,
}

impl std::ops::Deref for ItemUnitStance {
    type Target = UnitStance;

    fn deref(&self) -> &UnitStance {
        &self.stance
    }
}

crate::impl_content!(ItemUnitStance, stance, ItemUnitStance::VT);

impl ItemUnitStance {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.ai.ItemUnitStance", ..UnitStance::VT };

    /// `getIcon()`
    pub fn get_icon(&self) -> arc_core::scene::style::drawable::DrawableRef {
        std::rc::Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&self.item.ui_icon.borrow().clone().unwrap_or_default()))
    }

    /// `ItemUnitStance(Item item)`
    pub fn new(item: &'static Item) -> &'static ItemUnitStance {
        let name = format!("item-{}", item.name);
        let s = leak(ItemUnitStance { stance: UnitStance::new_part(&name, &name, None, true), item });
        MappableContent::init(s);

        {
            let mine_auto = UnitStance::mine_auto();
            let mut inc = s.incompatible_stances.borrow_mut();
            inc.push(mine_auto);
            inc.extend(mine_auto.incompatible_stances.borrow().iter().copied());
        }

        let st = STATICS.get();
        match st.item_to_stance.iter_mut().find(|(i, _)| std::ptr::eq(*i, item)) {
            Some(e) => e.1 = s,
            None => st.item_to_stance.push((item, s)),
        }
        st.all.push(s);
        s
    }

    /// `getByItem(Item item)`
    pub fn get_by_item(item: Option<&'static Item>) -> Option<&'static ItemUnitStance> {
        let item = item?;
        STATICS.get().item_to_stance.iter().find(|(i, _)| std::ptr::eq(*i, item)).map(|(_, s)| *s)
    }

    /// `all()`
    pub fn all() -> &'static Vec<&'static ItemUnitStance> {
        &STATICS.get().all
    }

    /// `localized()`
    pub fn localized(&self) -> String {
        Core::bundle().format("stance.mine", &[FmtArg::from(self.item.localized_name.borrow().clone())])
    }
}
