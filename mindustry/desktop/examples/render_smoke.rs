//! Smoke test of the client render path: loads the content with its regions, the sprite atlas (`tools/java-sprites.sh --install`),
//! a map, and renders frames with `Renderer.draw`; writes the last frame to `target/render_smoke.png`.
use std::cell::RefCell;
use std::rc::Rc;

use arc_backend_sdl::backend::sdl::sdl_application::SdlApplication;
use arc_backend_sdl::backend::sdl::sdl_config::SdlConfig;
use arc_core::application_listener::ApplicationListener;
use arc_core::core::Core;
use arc_core::graphics::g2d::sprite_batch::SpriteBatch;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmap_io::PixmapIO;
use arc_core::util::screen_utils::ScreenUtils;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::logic::Logic;
use mindustry::core::renderer::Renderer;
use mindustry::core::ui::UI;
use mindustry::gen_::Player;
use mindustry::vars::Vars;

struct Smoke {
    frames: i32,
}

impl ApplicationListener for Smoke {
    fn init(&mut self) {
        Core::settings().set_data_directory(Core::files().local("config"));
        Vars::set_net(mindustry::net::net::Net::new(Box::new(mindustry::net::arc_net_provider::ArcNetProvider::new())));
        Vars::set_headless(false);
        Vars::load_settings();
        Core::set_batch(Rc::new(SpriteBatch::new()));
        Vars::init();
        UI::load_colors();

        let atlas = TextureAtlas::new_file(&Core::files().local("../../resources/sprites/sprites.aatls"));
        Core::set_atlas(Rc::new(atlas));

        ContentLoader::create_base_content();
        Vars::content().init();
        Vars::init_state();
        // `Control.loadAsync` (not ported yet) sets the sprite scale before the content loads its regions
        arc_core::graphics::g2d::draw::Draw::set_scl(1.0 / Core::atlas().find("scale_marker").width as f32);
        Vars::content().load();

        Vars::set_logic(Logic::new());
        Vars::set_player(Some(Player::create()));
        Vars::set_net_server(mindustry::core::net_server::NetServer::new());
        Vars::set_control(mindustry::core::control::Control::new());
        Vars::control().create_player();
        Core::set_assets(arc_core::assets::asset_manager::AssetManager::new());
        Vars::set_renderer(Some(Rc::new(Renderer::new())));
        Core::assets().finish_loading();
        Vars::renderer().init();
        Core::assets().finish_loading();

        let map = Vars::maps().by_name("Fortress").expect("map");
        Vars::world().load_map(&map).expect("load map");
        Vars::logic().play();
        {
            use mindustry::content::unit_types::UnitTypes;
            use mindustry::game::team::Team;
            let (cx, cy) = (w_center().0, w_center().1);
            for (i, t) in [UnitTypes::dagger(), UnitTypes::mace(), UnitTypes::flare(), UnitTypes::horizon(), UnitTypes::atrax(), UnitTypes::fortress()].iter().enumerate() {
                t.spawn(Team::sharded(), cx + (i as f32 - 2.0) * 24.0, cy + 40.0);
            }
        }
        Vars::renderer().enable_effects.set(true);
        {
            use mindustry::content::fx::Fx;
            let (cx, cy) = (w_center().0, w_center().1);
            for (i, fx) in [Fx::explosion(), Fx::shoot_big(), Fx::block_explosion_smoke(), Fx::hit_laser(), Fx::big_shockwave(), Fx::fire_smoke()].iter().enumerate() {
                fx.at_rot(cx + (i as f32 - 2.0) * 20.0, cy - 30.0, 45.0);
            }
        }
        let w = Vars::world();
        Core::camera().position.set_xy(w.width() as f32 * 4.0, w.height() as f32 * 4.0);
    }

    fn update(&mut self) {
        self.frames += 1;
        Vars::renderer().update();
        mindustry::gen_::Groups::update();
        mindustry::gen_::Groups::unit().update();
        if self.frames == 5 {
            let w = Core::graphics().get_width();
            let h = Core::graphics().get_height();
            let pixels = ScreenUtils::get_frame_buffer_pixels_area(0, 0, w, h, true);
            let pm = Pixmap::new(w, h);
            pm.pixels.as_mut_slice().copy_from_slice(&pixels);
            PixmapIO::write_png(&Core::files().local("../../target/render_smoke.png"), &pm);
            println!("frame written");
            Core::app().exit();
        }
    }
}

fn w_center() -> (f32, f32) {
    let w = Vars::world();
    (w.width() as f32 * 4.0, w.height() as f32 * 4.0)
}

fn main() {
    let assets = std::env::var("MINDUSTRY_ASSETS").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Mindustry-160.8/core/assets").to_string());
    let resources = std::env::var("MINDUSTRY_RESOURCES").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources").to_string());
    arc_core::rt::jfile::add_classpath_root(assets);
    arc_core::rt::jfile::add_classpath_root(resources);
    let config = SdlConfig { title: "mindustry-rs render smoke".into(), width: 960, height: 540, gl_versions: vec![[3, 2], [2, 0]], ..SdlConfig::default() };
    SdlApplication::run(Rc::new(RefCell::new(Smoke { frames: 0 })), config);
}
