//! World, Tiles, Tile and Building (the generated non-final entity): placing and removing blocks, multiblocks,
//! proximity, the building group, darkness.
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::settings::Settings;

use mindustry::content::blocks::Blocks;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::game_state::GameState;
use mindustry::core::world::World;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::vars::Vars;
use mindustry::world::block::{Block, BlockT};

fn same(a: &Rc<dyn Buildingc>, b: &Rc<dyn Buildingc>) -> bool {
    Rc::ptr_eq(a, b)
}

#[test]
fn world_tiles() {
    Vars::set_headless(true);
    Core::set_settings(Settings::new());
    Vars::set_content(ContentLoader::new());
    mindustry::ai::unit_command::UnitCommand::load_all();
    Items::load();
    mindustry::ai::unit_stance::UnitStance::load_all();
    StatusEffects::load();
    Liquids::load();
    mindustry::content::bullets::Bullets::load();
    mindustry::content::unit_types::UnitTypes::load();
    Blocks::load();
    Vars::set_state(GameState::new());
    Vars::set_world(World::new());

    let wall: &'static dyn BlockT = Block::new("test-wall");
    wall.destructible.set(true);
    wall.solid.set(true);
    wall.health.set(80);
    let big: &'static dyn BlockT = Block::new("test-big");
    big.destructible.set(true);
    big.size.set(2);
    big.offset.set(4.0);
    big.update.set(true);

    let world = Vars::world();
    world.load_generator(10, 8, |t| t.fill());
    assert_eq!((world.width(), world.height()), (10, 8));
    assert!(world.is_in_map_area(9, 7) && !world.is_in_map_area(10, 0));
    assert_eq!(world.tile(3, 4).unwrap().block().name, "air");
    assert!(world.tile(-1, 0).is_none());

    let t = world.tile(2, 2).unwrap();
    t.set_block_team(wall, Team::sharded());
    let b = t.build().expect("a building");
    assert_eq!(b.tile_x(), 2);
    assert_eq!(b.block().name, "test-wall");
    assert!(std::ptr::eq(b.team(), Team::sharded()));
    assert_eq!(b.health(), 80.0);
    assert_eq!((b.x(), b.y()), (16.0, 16.0));
    assert!(b.is_valid());
    // destructible solid blocks are passable (they can be destroyed)
    assert!(t.solid() && t.passable());
    // blocks that do not update are not added to the groups
    assert_eq!(Groups::build().size(), 0);
    assert_eq!(b.java_to_string(), format!("Building#{}[2,2]:test-wall", b.id()));

    // a neighbour: proximity on both sides
    let t2 = world.tile(3, 2).unwrap();
    t2.set_block_team(wall, Team::sharded());
    let b2 = t2.build().unwrap();
    assert_eq!(b.proximity().size(), 1);
    assert_eq!(b2.proximity().size(), 1);
    assert!(same(b.proximity().get(0), &b2));
    assert_eq!(b.relative_to_build(&*b2), 0);
    assert!(same(&b.nearby(0).unwrap(), &b2));
    // another team is not in the proximity
    let t3 = world.tile(2, 3).unwrap();
    t3.set_block_team(wall, Team::crux());
    assert_eq!(b.proximity().size(), 1);

    // removal
    t.remove();
    assert!(t.build().is_none());
    assert!(!b.is_valid());
    assert_eq!(b2.proximity().size(), 0);

    // multiblock: 2x2 at (6,5) covers (6..7, 5..6), proxies share the building
    let m = world.tile(6, 5).unwrap();
    m.set_block_team(big, Team::sharded());
    let mb = m.build().unwrap();
    for (x, y) in [(6, 5), (7, 5), (6, 6), (7, 6)] {
        let o = world.tile(x, y).unwrap();
        assert!(same(&o.build().unwrap(), &mb), "{x},{y}");
        assert_eq!(o.block().name, "test-big");
        assert_eq!(o.is_center(), (x, y) == (6, 5));
    }
    assert_eq!(world.tile(5, 5).unwrap().block().name, "air");
    assert_eq!(Groups::build().size(), 1);
    assert_eq!((mb.x(), mb.y()), (52.0, 44.0));
    // a neighbour of the big block
    world.tile(8, 6).unwrap().set_block_team(wall, Team::sharded());
    assert_eq!(mb.proximity().size(), 1);
    // replacing a proxy tile removes the whole multiblock
    world.tile(7, 6).unwrap().set_block(Blocks::stone_wall());
    assert!(world.tile(6, 5).unwrap().build().is_none());
    assert_eq!(Groups::build().size(), 0);
    assert_eq!(world.tile(6, 6).unwrap().block().name, "air");
    assert_eq!(world.tile(7, 6).unwrap().block().name, "stone-wall");
    assert_eq!(world.tile(8, 6).unwrap().build().unwrap().proximity().size(), 0);

    // static walls darken their tiles after a map load
    world.load_generator(12, 12, |tiles| {
        tiles.fill();
        for x in 0..12 {
            for y in 0..12 {
                if x < 6 {
                    tiles.getn(x, y).set_block(Blocks::stone_wall());
                }
            }
        }
    });
    let data: Vec<i8> = (0..8).map(|x| world.tile(x, 6).unwrap().data.get()).collect();
    // x = 0: darkRadius + 1 (all its neighbours inside the map are fully dark)
    assert_eq!(data, vec![5, 4, 3, 2, 1, 0, 0, 0]);
    assert_eq!(world.get_wall_darkness(&world.tile(2, 6).unwrap()), 3);
    assert_eq!(world.get_darkness(4, 6), 1.0);
    // border darkness near the edge of the map
    assert_eq!(world.get_darkness(11, 6), 4.0);
}
