//! Static instance classes keep Java's declaration-order ids.
use mindustry::world::meta::stat::Stat;
use mindustry::world::meta::stat_cat::StatCat;
use mindustry::world::meta::stat_unit::StatUnit;

#[test]
fn stat_ids_follow_declaration_order() {
    //first access to any constant initializes them all, in order
    assert_eq!(Stat::armor().id, 1);
    assert_eq!(Stat::health().id, 0);
    assert_eq!(Stat::all().len(), 88);
    assert_eq!(StatCat::optional().id, 6);
    assert!(std::ptr::eq(Stat::itemCapacity().category, StatCat::items()));
    let icon = StatUnit::powerSecond().icon.borrow().clone().unwrap();
    assert_eq!(icon, format!("[accent]{}[]", String::from_utf16_lossy(&[mindustry::gen_::Iconc::power])));
    assert!(!StatUnit::perSecond().space);
}
