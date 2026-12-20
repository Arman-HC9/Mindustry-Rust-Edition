// port of: Mindustry-160.8/core/src/mindustry/graphics/MenuRenderer.java

//! Port notes: `UnitType.sample` is not stored on the type: the renderer keeps one unit of the flyer type, never added to the groups.

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::camera::Camera;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::batch::Batch;
use arc_core::graphics::g2d::cache_batch::CacheBatch;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::sprite_cache::SpriteCache;
use arc_core::graphics::gl::frame_buffer::FrameBuffer;
use arc_core::math::mat::Mat;
use arc_core::math::mathf::Mathf;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::util::log::Log;
use arc_core::util::noise::ridged::Ridged;
use arc_core::util::noise::simplex::Simplex;
use arc_core::util::structs::Structs;
use arc_core::util::time::Time;

use crate::content::blocks::Blocks;
use crate::game::team::Team;
use crate::gen_::Unitc;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::cached_tile::CachedTile;

const DARKNESS: f32 = 0.3;

/// `MenuRenderer`
pub struct MenuRenderer {
    width: i32,
    height: i32,
    cache_floor: i32,
    cache_wall: i32,
    camera: Camera,
    mat: Mat,
    shadows: FrameBuffer,
    batch: Rc<CacheBatch>,
    time: f32,
    flyer_rot: f32,
    flyers: i32,
    flyer_type: &'static dyn crate::type_::unit_type::UnitTypeT,
    sample: Rc<dyn Unitc>,
}

impl MenuRenderer {
    /// `new MenuRenderer()`
    pub fn new() -> MenuRenderer {
        Time::mark();
        let (width, height) = (if !Vars::mobile() { 100 } else { 60 }, if !Vars::mobile() { 50 } else { 40 });
        let flyers = if Mathf::chance(0.2) { Mathf::random_int(35) } else { Mathf::random_int(15) };
        // no longer random or "dynamic", mod units in the menu look jarring, and it's not worth the configuration effort
        use crate::content::unit_types::UnitTypes;
        let types: [&'static dyn crate::type_::unit_type::UnitTypeT; 9] = [UnitTypes::flare(), UnitTypes::horizon(), UnitTypes::zenith(), UnitTypes::mono(), UnitTypes::poly(), UnitTypes::mega(), UnitTypes::alpha(), UnitTypes::beta(), UnitTypes::gamma()];
        let flyer_type = *Structs::random(&types).unwrap();
        let sample = flyer_type.create(Team::sharded());

        let mut this = MenuRenderer {
            width,
            height,
            cache_floor: 0,
            cache_wall: 0,
            camera: Camera::new(),
            mat: Mat::new(),
            shadows: FrameBuffer::new_size(width, height),
            batch: Rc::new(CacheBatch::new(SpriteCache::new_size(width * height * 6, false))),
            time: 0.0,
            flyer_rot: 45.0,
            flyers,
            flyer_type,
            sample,
        };
        this.generate();
        this.cache();
        Log::debug("Time to generate menu: @", &[&Time::elapsed()]);
        this
    }

    /// `generate()`
    fn generate(&mut self) {
        // suppress tile change events.
        let world = Vars::world();
        world.set_generating(true);

        let (width, height) = (self.width, self.height);
        let tiles = world.resize(width, height);
        // only uses base game ores now, mod ones usually contrast too much with the floor
        let mut ores: Vec<&'static dyn BlockT> = vec![Blocks::ore_copper(), Blocks::ore_lead(), Blocks::ore_scrap(), Blocks::ore_coal(), Blocks::ore_titanium(), Blocks::ore_thorium()];
        let offset = Mathf::random_int(100000);
        let (s1, s2, s3) = (offset, offset + 1, offset + 2);
        let selected: [&'static dyn BlockT; 2] = *Structs::random(&[
            [Blocks::sand(), Blocks::sand_wall()],
            [Blocks::shale(), Blocks::shale_wall()],
            [Blocks::ice(), Blocks::ice_wall()],
            [Blocks::sand(), Blocks::sand_wall()],
            [Blocks::shale(), Blocks::shale_wall()],
            [Blocks::ice(), Blocks::ice_wall()],
            [Blocks::moss(), Blocks::spore_pine()],
            [Blocks::dirt(), Blocks::dirt_wall()],
            [Blocks::dacite(), Blocks::dacite_wall()],
        ])
        .unwrap();
        let selected2: [&'static dyn BlockT; 2] = *Structs::random(&[
            [Blocks::basalt(), Blocks::dune_wall()],
            [Blocks::basalt(), Blocks::dune_wall()],
            [Blocks::stone(), Blocks::stone_wall()],
            [Blocks::stone(), Blocks::stone_wall()],
            [Blocks::moss(), Blocks::spore_wall()],
            [Blocks::salt(), Blocks::salt_wall()],
        ])
        .unwrap();

        let ore1 = ores[Mathf::random_int(ores.len() as i32 - 1) as usize];
        ores.retain(|o| !std::ptr::addr_eq(*o as *const dyn BlockT, ore1 as *const dyn BlockT));
        let ore2 = ores[Mathf::random_int(ores.len() as i32 - 1) as usize];

        let tr1 = Mathf::random_range(0.65, 0.85) as f64;
        let tr2 = Mathf::random_range(0.65, 0.85) as f64;
        let doheat = Mathf::chance(0.25);
        let tendrils = Mathf::chance(0.25);
        let tech = Mathf::chance(0.25);
        let sec_size = 10;

        let (floord, walld) = (selected[0], selected[1]);
        let (floord2, walld2) = (selected2[0], selected2[1]);
        let air = Blocks::air();
        let is_air = |b: &'static dyn BlockT| std::ptr::addr_eq(b as *const dyn BlockT, air as *const dyn BlockT);

        for x in 0..width {
            for y in 0..height {
                let mut floor = floord;
                let mut ore = air;
                let mut wall = air;
                let (xf, yf) = (x as f64, y as f64);

                if Simplex::noise2d(s1, 3.0, 0.5, 1.0 / 20.0, xf, yf) > 0.5 {
                    wall = walld;
                }

                if Simplex::noise2d(s3, 3.0, 0.5, 1.0 / 20.0, xf, yf) > 0.5 {
                    floor = floord2;
                    if !is_air(wall) {
                        wall = walld2;
                    }
                }

                if Simplex::noise2d(s2, 3.0, 0.3, 1.0 / 30.0, xf, yf) as f64 > tr1 {
                    ore = ore1;
                }

                if Simplex::noise2d(s2, 2.0, 0.2, 1.0 / 15.0, xf, yf + 99999.0) as f64 > tr2 {
                    ore = ore2;
                }

                if doheat {
                    let heat = Simplex::noise2d(s3, 4.0, 0.6, 1.0 / 50.0, xf, yf + 9999.0) as f64;
                    let base = 0.65;

                    if heat > base {
                        ore = air;
                        wall = air;
                        floor = Blocks::basalt();

                        if heat > base + 0.1 {
                            floor = Blocks::hotrock();

                            if heat > base + 0.15 {
                                floor = Blocks::magmarock();
                            }
                        }
                    }
                }

                if tech {
                    let (mx, my) = (x % sec_size, y % sec_size);
                    let (sclx, scly) = (x / sec_size, y / sec_size);
                    if Simplex::noise2d(s1, 2.0, (1.0f32 / 10.0) as f64, 0.5, sclx as f64, scly as f64) > 0.4 && (mx == 0 || my == 0 || mx == sec_size - 1 || my == sec_size - 1) {
                        floor = Blocks::dark_panel3();
                        if Mathf::dst(mx as f32, my as f32, (sec_size / 2) as f32, (sec_size / 2) as f32) > sec_size as f32 / 2.0 + 1.0 {
                            floor = Blocks::dark_panel4();
                        }

                        if !is_air(wall) && Mathf::chance(0.7) {
                            wall = Blocks::dark_metal();
                        }
                    }
                }

                if tendrils && Ridged::noise2d(1 + offset, xf, yf, (1.0f32 / 17.0) as f64) > 0.0 {
                    floor = if Mathf::chance(0.2) { Blocks::spore_moss() } else { Blocks::moss() };

                    if !is_air(wall) {
                        wall = Blocks::spore_wall();
                    }
                }

                let tile = CachedTile::new();
                tile.x.set(x as i16);
                tile.y.set(y as i16);
                tiles.set(x, y, tile.clone());
                tile.set_floor(floor);
                tile.set_block(wall);
                tile.set_overlay(ore);
            }
        }

        // don't fire a world load event, it just causes lag and confusion
        world.set_generating(false);
    }

    /// `cache()`
    fn cache(&mut self) {
        let world = Vars::world();
        let (width, height) = (self.width, self.height);

        // draw shadows
        Draw::proj_ortho(0.0, 0.0, self.shadows.get_width() as f32, self.shadows.get_height() as f32);
        self.shadows.begin_clear(&Color::clear);
        Draw::color_c(&Color::black);

        for tile in world.tiles().iter() {
            if !std::ptr::addr_eq(tile.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) {
                Fill::rect(tile.x.get() as f32 + 0.5, tile.y.get() as f32 + 0.5, 1.0, 1.0);
            }
        }

        Draw::color();
        self.shadows.end();

        let prev = Core::batch();

        Core::set_batch(self.batch.clone() as Rc<dyn Batch>);
        self.batch.begin_cache();

        for tile in world.tiles().iter() {
            tile.floor.get().draw_base(&tile);
        }

        for tile in world.tiles().iter() {
            tile.overlay.get().draw_base(&tile);
        }

        self.cache_floor = self.batch.end_cache();
        self.batch.begin_cache();

        for tile in world.tiles().iter() {
            tile.block().draw_base(&tile);
        }

        self.cache_wall = self.batch.end_cache();

        Core::set_batch(prev);
        let _ = (width, height);
    }

    /// `render()`
    pub fn render(&mut self) {
        self.time += Time::get().delta;
        let ts = Vars::tilesize as f32;
        let scaling = Scl::scl(4.0).max((Core::graphics().get_width() as f32 / ((self.width as f32 - 1.0) * ts)).max(Core::graphics().get_height() as f32 / ((self.height as f32 - 1.0) * ts)));
        self.camera.position.set_xy(self.width as f32 * ts / 2.0, self.height as f32 * ts / 2.0);
        self.camera.resize(Core::graphics().get_width() as f32 / scaling, Core::graphics().get_height() as f32 / scaling);

        self.mat.set(&Draw::proj());
        Draw::flush();
        Draw::proj_camera(&self.camera);
        self.batch.set_projection(&self.camera.mat);
        self.batch.begin_draw();
        self.batch.draw_cache(self.cache_floor);
        self.batch.end_draw();
        Draw::color();
        Draw::rect_wh(&Draw::wrap(self.shadows.get_texture()), self.width as f32 * ts / 2.0 - 4.0, self.height as f32 * ts / 2.0 - 4.0, self.width as f32 * ts, -(self.height as f32) * ts);
        Draw::flush();
        self.batch.begin_draw();
        self.batch.draw_cache(self.cache_wall);
        self.batch.end_draw();

        self.draw_flyers();

        Draw::proj_set(&self.mat);
        Draw::color_rgba(0.0, 0.0, 0.0, DARKNESS);
        Fill::crect(0.0, 0.0, Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
        Draw::color();
    }

    /// `drawFlyers()`
    fn draw_flyers(&self) {
        let s = &self.sample;
        s.set_elevation(1.0);
        s.set_team(Team::sharded());
        s.set_rotation(self.flyer_rot);
        s.set_type_(self.flyer_type);
        s.heal();

        self.flyers_each(|x, y| {
            s.set_x(x);
            s.set_y(y);
            self.flyer_type.draw_shadow(&**s);
            self.flyer_type.draw(&**s);
        });
    }

    /// `flyers(Floatc2 cons)`
    fn flyers_each(&self, mut cons: impl FnMut(f32, f32)) {
        let ts = Vars::tilesize as f32;
        let tw = self.width as f32 * ts + ts;
        let th = self.height as f32 * ts + ts;
        let range = 500.0;
        let offset = -100.0;

        for i in 0..self.flyers {
            let mut v1 = arc_core::math::geom::vec2::Vec2::default();
            v1.trns(self.flyer_rot, self.time * self.flyer_type.speed.get());
            let i = i as i64;
            let x = (Mathf::random_seed_range_sym(i, range) + v1.x + Mathf::absin(self.time + Mathf::random_seed_range_sym(i + 2, 500.0), 10.0, 3.4) + offset) % (tw + Mathf::random_seed_int(i + 5, 0, 500) as f32);
            let y = (Mathf::random_seed_range_sym(i + 1, range) + v1.y + Mathf::absin(self.time + Mathf::random_seed_range_sym(i + 3, 500.0), 10.0, 3.4) + offset) % th;
            cons(x, y);
        }
    }

    /// `dispose()`
    pub fn dispose(&mut self) {
        self.batch.dispose();
        self.shadows.dispose();
    }
}

impl Default for MenuRenderer {
    fn default() -> Self {
        Self::new()
    }
}
