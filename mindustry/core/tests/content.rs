//! Content registration through the class tables (Content -> MappableContent -> UnlockableContent -> Item).
use mindustry::core::content_loader::{ContentLoader, ContentStage};
use mindustry::ctype::content::{same, ContentExt, ContentT};
use mindustry::ctype::content_type::ContentType;
use mindustry::ctype::unlockable_content::{UnlockableContent, UnlockableExt};
use mindustry::type_::item::Item;
use mindustry::type_::item_stack::ItemStack;
use mindustry::vars::Vars;

#[test]
fn items_register_like_java() {
    Vars::set_content(ContentLoader::new());
    let copper = Item::new_color("copper", arc_core::graphics::color::Color::orange);
    let lead = Item::new("lead");
    lead.explosiveness.set(0.25);

    assert_eq!(copper.id.get(), 0);
    assert_eq!(lead.id.get(), 1);
    assert_eq!(copper.get_content_type(), ContentType::item);
    //no bundle: localizedName falls back to the name; toString() is the localized name (Item override)
    assert_eq!(lead.to_string_(), "lead");
    assert_eq!(*lead.localized_name.borrow(), "lead");

    let c = Vars::content();
    assert!(same(c.get_by_id(ContentType::item, 1).unwrap(), lead));
    assert!(same(c.get_by_name(ContentType::item, Some("copper")).unwrap(), copper));
    assert!(c.get_by_name(ContentType::block, Some("copper")).is_none());
    assert!(same(c.by_name("lead").unwrap(), lead));
    assert_eq!(c.get_by(ContentType::item).len(), 2);

    //class data through the embedded parts
    let dynamic: &dyn ContentT = lead;
    assert!(dynamic.find_class::<UnlockableContent>().is_some());
    assert!(dynamic.as_unlockable().is_some());
    assert!(!lead.is_hidden());
    lead.hidden.set(true);
    assert!(lead.is_hidden() && !lead.logic_visible());

    //setStats through the class table
    lead.check_stats();
    assert!(!lead.stats.borrow_mut().to_map().is_empty());

    //postInit fills the database category
    c.initialize(ContentStage::PostInit);
    assert_eq!(lead.database_category.borrow().as_deref(), Some("item"));

    assert_eq!(ItemStack::new(lead, 3).to_string(), "lead: 3");
    assert_eq!(ItemStack::mult(&[ItemStack::new(copper, 3)], 1.5)[0].amount, 5);

    //same name twice: rejected and removed from the list
    let dup = std::panic::catch_unwind(|| {
        Item::new("lead");
    });
    assert!(dup.is_err());
    assert_eq!(Vars::content().get_by(ContentType::item).len(), 2);
}
