//! FogControl: static and dynamic fog around turrets and units on a small world.

use mindustry::ai::block_indexer::BlockIndexer;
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
use mindustry::core::world::World;
use mindustry::ctype::content_type::ContentType;
use mindustry::game::team::Team;
use mindustry::vars::Vars;

#[test]
fn fog_control() {
    Vars::set_headless(true);
    Vars::set_content(ContentLoader::new());
    UnitCommand::load_all();
    Items::load();
    UnitStance::load_all();
    StatusEffects::load();
    Liquids::load();
    Bullets::load();
    UnitTypes::load();
    Blocks::load();
    Vars::content().init();
    let _ = ContentType::status;
    Vars::set_state(GameState::new());
    Vars::set_world(World::new());
    Vars::set_indexer(BlockIndexer::new());
    Vars::set_fog_control(mindustry::game::fog_control::FogControl::new());
    Vars::state().rules.fog = true;
    Vars::state().rules.static_fog = true;
    Vars::state().rules.waves = true;
    Vars::state().rules.wave_team = Team::crux();

    Vars::world().load_generator(60, 50, |tiles| {
        tiles.fill();
        tiles.getn(20, 20).set_block_team(Blocks::duo(), Team::sharded());
    });
    let fc = Vars::fog_control();
    let s = Team::sharded();
    // the duo sees (radius 20 tiles): static fog is discovered at once, dynamic fog after the first update
    assert!(fc.is_discovered(Some(s), 20, 20));
    assert!(fc.is_discovered(Some(s), 20, 30));
    assert!(!fc.is_discovered(Some(s), 20, 45));
    assert!(!fc.is_discovered(Some(s), 50, 10));
    // AI teams and no team always see everything
    assert!(fc.is_discovered(Some(Team::crux()), 50, 10));
    assert!(fc.is_visible_tile(None, 50, 10));
    assert!(!fc.is_visible_tile(Some(s), 20, 20));
    Vars::state().teams.update_team_stats();
    fc.update();
    assert!(fc.is_visible_tile(Some(s), 20, 20));
    assert!(fc.is_visible_tile(Some(s), 20, 30));
    assert!(!fc.is_visible_tile(Some(s), 20, 45));
    assert!(!fc.is_visible_tile(Some(s), 50, 10));
}
