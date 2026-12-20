//! Loads real `.msav` maps of the game with SaveIO (all versions in the assets) and checks the round trip through the writer.
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::settings::Settings;
use mindustry::ai::block_indexer::BlockIndexer;
use mindustry::ai::wave_spawner::WaveSpawner;
use mindustry::core::content_loader::{ContentLoader, ContentStage};
use mindustry::core::game_state::GameState;
use mindustry::core::logic::Logic;
use mindustry::core::world::World;
use mindustry::gen_::Groups;
use mindustry::io::save_io::SaveIO;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::vars::Vars;

struct DummyNet;
impl NetProvider for DummyNet {
    fn connect_client(&self, _: &str, _: i32, _: Box<dyn FnOnce()>) -> std::io::Result<()> { Ok(()) }
    fn send_client(&self, _: std::sync::Arc<dyn Packet>, _: bool) {}
    fn disconnect_client(&self) {}
    fn discover_servers(&self, _: Rc<dyn Fn(Host)>, _: Box<dyn FnOnce()>) {}
    fn ping_host(&self, _: &str, _: i32, _: Box<dyn FnOnce(Host) + Send>, _: Box<dyn FnOnce(String) + Send>) {}
    fn host_server(&self, _: i32) -> std::io::Result<()> { Ok(()) }
    fn get_connections(&self) -> Vec<std::sync::Arc<dyn NetConnection>> { Vec::new() }
    fn close_server(&self) {}
}

fn snapshot() -> Vec<(i16, i16, i16, i8, bool)> {
    let tiles = Vars::world().tiles();
    tiles.iter().map(|t| (t.floor_id(), t.overlay_id(), t.block_id(), t.data.get(), t.build().is_some())).collect()
}

#[test]
fn save_io() {
    Vars::set_headless(true);
    Core::set_settings(Settings::new());
    Vars::set_content(ContentLoader::new());
    ContentLoader::create_base_content();
    Vars::content().initialize(ContentStage::Init);
    Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    Core::set_audio(arc_core::mock::mock_audio::MockAudio::new());
    Vars::set_state(GameState::new());
    Vars::set_world(World::new());
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Vars::set_indexer(BlockIndexer::new());
    Vars::set_spawner(WaveSpawner::new());
    Vars::set_waves(mindustry::game::waves::Waves::new());
    Vars::set_logic(Logic::new());

    let dir = std::env::temp_dir().join(format!("save_io_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    Vars::set_asset_cache_directory(Some(Fi::new(dir.join("cache").to_str().unwrap())));
    std::fs::create_dir_all(dir.join("cache")).unwrap();
    Vars::set_custom_map_directory(Some(Fi::new(dir.join("maps").to_str().unwrap())));

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Mindustry-160.8/core/assets/maps/serpulo");
    if let Ok(only) = std::env::var("SAVE_ONLY") {
        let file = Fi::new(&only);
        let r = SaveIO::load(&file);
        println!("{only}: {:?}", r.map_err(|e| e.0));
        return;
    }
    for name in ["groundZero", "frozenForest"] {
        let file = Fi::new(root.join(format!("{name}.msav")).to_str().unwrap());
        let meta = SaveIO::get_meta(&file).unwrap_or_else(|e| panic!("{name}: {e}"));
        println!("{name}: version={} build={} wave={} tags={}", meta.version, meta.build, meta.wave, meta.tags.size());

        let map = mindustry::io::map_io::MapIO::create_map(&file, false).unwrap_or_else(|e| panic!("{name}: {e}"));
        let preview = mindustry::io::map_io::MapIO::generate_preview(&map).unwrap_or_else(|e| panic!("{name} preview: {e}"));
        println!("{name}: preview {}x{} spawns={} teams={}", preview.width, preview.height, map.spawns.get(), map.teams.borrow().size());
        assert_eq!((preview.width, preview.height), (map.width.get(), map.height.get()));

        SaveIO::load(&file).unwrap_or_else(|e| panic!("{name}: {e}"));
        let w = Vars::world().width();
        let h = Vars::world().height();
        println!("{name}: {w}x{h} entities={} builds={}", Groups::all().size(), Groups::build().size());
        assert!(w > 0 && h > 0);
        let before = snapshot();

        let out = Fi::new(dir.join(format!("{name}-out.msav")).to_str().unwrap());
        SaveIO::save(&out);
        SaveIO::load(&out).unwrap_or_else(|e| panic!("{name} reload: {e}"));
        assert_eq!(Vars::world().width(), w);
        assert_eq!(Vars::world().height(), h);
        assert!(snapshot() == before, "{name}: tiles differ after a save/load round trip");
    }

    // every map shipped with the game must load (all save versions present in the assets)
    let maps = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Mindustry-160.8/core/assets/maps");
    let mut failures = Vec::new();
    let mut count = 0;
    // a sample by default (the whole set takes ~1 min in debug): SAVE_ALL=1 loads every map
    let sample = ["serpulo/atolls.msav", "serpulo/windsweptIslands.msav", "erekir/peaks.msav", "erekir/atlas.msav", "default/moltenLake.msav", "default/fork.msav"];
    let all = std::env::var("SAVE_ALL").is_ok();
    for sub in ["serpulo", "erekir", "default"] {
        let Ok(rd) = std::fs::read_dir(maps.join(sub)) else { continue };
        let mut files: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "msav")).collect();
        files.sort();
        for path in files {
            let name = format!("{sub}/{}", path.file_name().unwrap().to_string_lossy());
            if !all && !sample.contains(&name.as_str()) {
                continue;
            }
            count += 1;
            let file = Fi::new(path.to_str().unwrap());
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| SaveIO::load(&file)));
            match r {
                Ok(Ok(())) => {}
                Ok(Err(e)) => failures.push(format!("{name}: {e}")),
                Err(_) => failures.push(format!("{name}: panic")),
            }
        }
    }
    println!("{count} maps loaded, {} failures", failures.len());
    for f in &failures {
        println!("FAIL {f}");
    }
    assert!(failures.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}
