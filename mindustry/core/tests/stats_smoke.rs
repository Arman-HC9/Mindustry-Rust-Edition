//! Smoke test: computes the stats (`setStats`) and bars (`setBars`, run by `Block.init`) of every piece of content
//! after a full headless `ContentLoader.init()`; any borrow or unwrap failure in a stats body shows up here.
use mindustry::ai::unit_command::UnitCommand;
use mindustry::ai::unit_stance::UnitStance;
use mindustry::content::blocks::Blocks;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::game_state::GameState;
use mindustry::ctype::content_type::ContentType;
use mindustry::ctype::unlockable_content::{UnlockableExt, UnlockableT};
use mindustry::vars::Vars;

#[test]
fn stats_smoke() {
    Vars::set_headless(true);
    arc_core::core::Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    arc_core::core::Core::set_audio(arc_core::mock::mock_audio::MockAudio::new());
    Vars::set_content(ContentLoader::new());
    UnitCommand::load_all();
    Items::load();
    UnitStance::load_all();
    StatusEffects::load();
    Liquids::load();
    Bullets::load();
    UnitTypes::load();
    Blocks::load();
    Vars::set_state(GameState::new());
    Vars::content().init();

    let mut n = 0;
    for ty in [ContentType::item, ContentType::liquid, ContentType::status, ContentType::unit, ContentType::block] {
        let list: Vec<_> = Vars::content().get_by(ty).clone();
        for c in list {
            let Some(u) = c.as_unlockable() else { continue };
            let u: &dyn UnlockableT = u;
            let _ = u.compute_stats();
            n += 1;
        }
    }
    assert!(n > 500, "only {n} contents had stats");
}
