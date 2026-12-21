// port of: Mindustry-160.8/core/src/mindustry/graphics/MinimapRenderer.java

// PORT-INCOMPLETE: the markers' drawing (`marker.draw(1)` of the objectives and `state.markers`: the marker renderers are not ported).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmaps::Pixmaps;
use arc_core::graphics::texture::{Texture, TextureFilter};
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mat::Mat;
use arc_core::math::mathf::Mathf;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::struct_::int_set::IntSet;
use arc_core::util::align::Align;
use arc_core::util::time::Time;

use crate::content::blocks::Blocks;
use crate::game::event_type::{BuildTeamChangeEvent, TileChangeEvent, TilePreChangeEvent, WorldLoadEvent};
use crate::gen_::{Groups, Indicator, Unitc};
use crate::graphics::pal::Pal;
use crate::graphics::shaders::Shaders;
use crate::io::map_io::MapIO;
use crate::ui::fonts::Fonts;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::tile::Tile;

const BASE_SIZE: f32 = 16.0;
const UPDATE_INTERVAL: f32 = 2.0;

struct State {
    units: RefCell<Vec<Rc<dyn Unitc>>>,
    pixmap: RefCell<Option<Pixmap>>,
    texture: RefCell<Option<Rc<Texture>>>,
    region: RefCell<TextureRegion>,
    rect: RefCell<Rect>,
    zoom: Cell<f32>,
    updates: RefCell<IntSet>,
    update_counter: Cell<f32>,
}

/// `MinimapRenderer`
pub struct MinimapRenderer {
    s: Rc<State>,
}

impl Default for MinimapRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl MinimapRenderer {
    /// `new MinimapRenderer()`
    pub fn new() -> MinimapRenderer {
        let this = MinimapRenderer {
            s: Rc::new(State {
                units: RefCell::new(Vec::new()),
                pixmap: RefCell::new(None),
                texture: RefCell::new(None),
                region: RefCell::new(TextureRegion::default()),
                rect: RefCell::new(Rect::default()),
                zoom: Cell::new(4.0),
                updates: RefCell::new(IntSet::new()),
                update_counter: Cell::new(0.0),
            }),
        };

        let s = this.s.clone();
        Events::on(move |_: &WorldLoadEvent| {
            let r = MinimapRenderer { s: s.clone() };
            r.reset();
            r.update_all();
        });

        let s = this.s.clone();
        Events::on(move |event: &TileChangeEvent| {
            let r = MinimapRenderer { s: s.clone() };
            if !Vars::ui().editor.borrow().as_ref().is_some_and(|e| e.is_shown()) {
                r.update_tile(&event.tile);

                // update floor below block.
                if event.tile.block().solid.get() && event.tile.y.get() > 0 && event.tile.is_center() {
                    event.tile.get_linked_tiles(|t| {
                        if let Some(tile) = Vars::world().tile(t.x.get() as i32, t.y.get() as i32 - 1) {
                            if std::ptr::addr_eq(tile.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) {
                                r.update_tile(&tile);
                            }
                        }
                    });
                }
            }
        });

        let s = this.s.clone();
        Events::on(move |e: &TilePreChangeEvent| {
            // update floor below a *recently removed* block.
            if e.tile.block().solid.get() && e.tile.y.get() > 0 {
                if let Some(tile) = Vars::world().tile(e.tile.x.get() as i32, e.tile.y.get() as i32 - 1) {
                    if std::ptr::addr_eq(tile.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) {
                        let s = s.clone();
                        Time::run(0.0, move || MinimapRenderer { s: s.clone() }.update_tile(&tile));
                    }
                }
            }
        });

        let s = this.s.clone();
        Events::on(move |event: &BuildTeamChangeEvent| {
            MinimapRenderer { s: s.clone() }.update_tile(&event.build.tile());
        });

        this
    }

    /// `update()`
    pub fn update(&self) {
        // updates are batched to occur every 2 frames
        let c = self.s.update_counter.get() + Time::get().delta;
        self.s.update_counter.set(c);
        if c >= UPDATE_INTERVAL {
            self.s.update_counter.set(c % UPDATE_INTERVAL);

            let positions: Vec<i32> = self.s.updates.borrow().iter().collect();
            for pos in positions {
                let Some(tile) = Vars::world().tile_pos(pos) else { continue };

                let color = self.color_for(Some(&tile));
                if let Some(pixmap) = self.s.pixmap.borrow_mut().as_mut() {
                    let h = pixmap.height;
                    pixmap.set(tile.x.get() as i32, h - 1 - tile.y.get() as i32, color);

                    // yes, this calls glTexSubImage2D every time, with a 1x1 region
                    if let Some(tex) = self.s.texture.borrow().as_ref() {
                        Pixmaps::draw_pixel(tex, tile.x.get() as i32, h - 1 - tile.y.get() as i32, color);
                    }
                }
            }

            self.s.updates.borrow_mut().clear();
        }
    }

    /// `getTexture()`
    pub fn get_texture(&self) -> Option<Rc<Texture>> {
        self.s.texture.borrow().clone()
    }

    /// `zoomBy(float amount)`
    pub fn zoom_by(&self, amount: f32) {
        self.s.zoom.set(self.s.zoom.get() + amount);
        self.set_zoom(self.s.zoom.get());
    }

    /// `setZoom(float amount)`
    pub fn set_zoom(&self, amount: f32) {
        let world = Vars::world();
        self.s.zoom.set(Mathf::clamp(amount, 1.0, (world.width().min(world.height()) as f32) / BASE_SIZE / 2.0));
    }

    /// `getZoom()`
    pub fn get_zoom(&self) -> f32 {
        self.s.zoom.get()
    }

    /// `reset()`
    pub fn reset(&self) {
        self.s.updates.borrow_mut().clear();
        if let Some(mut p) = self.s.pixmap.borrow_mut().take() {
            p.dispose();
        }
        if let Some(t) = self.s.texture.borrow_mut().take() {
            t.dispose();
        }
        self.set_zoom(4.0);
        let world = Vars::world();
        let pixmap = Pixmap::new(world.width(), world.height());
        let texture = Rc::new(Texture::new_pixmap(&pixmap));
        *self.s.region.borrow_mut() = TextureRegion::new_texture(&texture);
        *self.s.pixmap.borrow_mut() = Some(pixmap);
        *self.s.texture.borrow_mut() = Some(texture);
    }

    /// `drawEntities(float x, float y, float w, float h, boolean fullView)`
    pub fn draw_entities(&self, x: f32, y: f32, w: f32, h: f32, full_view: bool) {
        let world = Vars::world();
        let ts = Vars::tilesize as f32;
        let state = Vars::state();

        if !full_view {
            self.update_unit_array();
        } else {
            *self.s.units.borrow_mut() = Groups::unit().iter().collect();
        }

        let sz = BASE_SIZE * self.s.zoom.get();
        let camera = Core::camera();
        let mut dx = camera.position.x / ts;
        let mut dy = camera.position.y / ts;
        dx = Mathf::clamp(dx, sz, world.width() as f32 - sz);
        dy = Mathf::clamp(dy, sz, world.height() as f32 - sz);

        self.s.rect.borrow_mut().set((dx - sz) * ts, (dy - sz) * ts, sz * 2.0 * ts, sz * 2.0 * ts);
        let rect = *self.s.rect.borrow();

        let saved = Draw::trans();

        let mut scale_factor;
        let mut trans = Mat::new();
        trans.idt();
        trans.translate(x, y);
        if !full_view {
            scale_factor = w / rect.width;
            trans.scale(scale_factor, h / rect.height);
            trans.translate(-rect.x, -rect.y);
        } else {
            scale_factor = w / world.unit_width() as f32;
            trans.scale(scale_factor, h / world.unit_height() as f32);
        }
        trans.translate(ts / 2.0, ts / 2.0);
        Draw::trans_set(&trans);

        scale_factor = 1.0 / scale_factor;

        let player = Vars::player();
        for unit in self.s.units.borrow().iter() {
            if unit.in_fog_to(player.team()) || !unit.type_().draw_minimap.get() {
                continue;
            }

            let scale = Scl::scl1() * ts * 3.0;
            let Some(region) = crate::ctype::unlockable_content::UnlockableExt::unlockable_part(unit.type_()).full_icon.borrow().clone() else { continue };

            Draw::mixcol_a(&unit.team().color.get(), 1.0);
            Draw::rect_rot_wh(&region, unit.x(), unit.y(), scale, scale * region.height as f32 / region.width as f32, unit.rotation() - 90.0);
            Draw::reset();
        }

        if full_view {
            for p in Groups::player().iter() {
                if !p.dead() && Vars::net().active() {
                    self.draw_label(p.x(), p.y(), &p.name(), &p.color(), scale_factor);
                }
                if p.ping_time() > 0.0 && Vars::renderer().show_pings.get() {
                    let rad = 12.0;

                    let mut c = p.color();
                    c.mul(&Color::darkGray);
                    Draw::color_c(&c);
                    Lines::stroke(Scl::scl(scale_factor * 9.0));
                    Lines::poly(p.ping_x(), p.ping_y(), 4, scale_factor * rad);

                    Fill::poly_rot(p.ping_x(), p.ping_y() + scale_factor * 30.0, 3, scale_factor * 16.0, -90.0);

                    Draw::color_c(&p.color());
                    Lines::stroke(Scl::scl(scale_factor * 3.0));
                    Lines::poly(p.ping_x(), p.ping_y(), 4, scale_factor * rad);

                    Fill::poly_rot(p.ping_x(), p.ping_y() + scale_factor * 30.0, 3, scale_factor * 10.0, -90.0);

                    match p.ping_text() {
                        Some(text) => {
                            self.draw_label_bg(p.ping_x(), p.ping_y() + scale_factor * 65.0, &p.name(), &p.color(), scale_factor * 0.7, false);
                            self.draw_label_bg(p.ping_x(), p.ping_y() + scale_factor * 50.0, &text, &Color::white, scale_factor, false);
                        }
                        None => {
                            self.draw_label_bg(p.ping_x(), p.ping_y() + scale_factor * 50.0, &p.name(), &p.color(), scale_factor, false);
                        }
                    }

                    Draw::color();
                }
            }
        }

        Draw::reset();

        if state.rules.fog {
            if full_view {
                let z = self.s.zoom.get();
                // max zoom out fixes everything, somehow?
                self.set_zoom(99999.0);
                self.get_region();
                self.s.zoom.set(z);
            }
            Draw::shader(Shaders::fog());
            let renderer = Vars::renderer();
            let (static_tex, dynamic_tex) = (renderer.fog.get_static_texture(), renderer.fog.get_dynamic_texture());

            // crisp pixels
            dynamic_tex.set_filter(TextureFilter::nearest);

            let mut tr1 = TextureRegion::new_texture(&dynamic_tex);
            tr1.set_uv(0.0, 1.0, 1.0, 0.0);

            let wf = world.width() as f32 * ts;
            let hf = world.height() as f32 * ts;

            let dc = state.rules.dynamic_color;
            Draw::color_ca(&dc, if dc.a.is_nan() { 0.5 } else { dc.a.max(0.5) });
            Draw::rect_wh(&tr1, wf / 2.0, hf / 2.0, wf, hf);

            if state.rules.static_fog {
                static_tex.set_filter(TextureFilter::nearest);

                tr1.set_texture(&static_tex);
                // must be black to fit with borders
                Draw::color_rgba(0.0, 0.0, 0.0, 1.0);
                Draw::rect_wh(&tr1, wf / 2.0, hf / 2.0, wf, hf);
            }

            Draw::color();
            Draw::shader_reset();
        }

        // TODO might be useful in the standard minimap too
        if full_view {
            self.draw_spawns();

            if !Vars::mobile() {
                // draw bounds for camera - not drawn on mobile because you can't shift it by tapping anyway
                let mut r = Rect::default();
                Core::camera().bounds(&mut r);
                Lines::stroke(Scl::scl(3.0) * scale_factor);
                Draw::color_c(&Pal::accent);
                Lines::rect(r.x, r.y, r.width, r.height);
                Draw::reset();
            }
        }

        let control = Vars::control();
        let indicators = control.indicators.borrow();
        let list = indicators.list();
        let fin = (Time::get().global_time / 30.0) % 1.0;
        let rad = fin * 5.0 + ts - 2.0;
        Lines::stroke(Scl::scl((1.0 - fin) * 4.0 + 0.5));

        for i in 0..list.size {
            let ind = list.items[i as usize];
            let pos = Indicator::pos(ind);
            let p = Point2::unpack(pos);
            let (ix, iy) = (p.x, p.y);
            let time = Indicator::time(ind);
            let mut offset = 0.0;

            // fix multiblock offset - this is suboptimal
            if let Some(build) = world.build_pos(pos) {
                offset = build.block().offset.get() / ts;
            }

            let mut c = Color::orange;
            c.lerp(&Color::scarlet, Mathf::clamp01(time / 70.0));
            Draw::color_c(&c);

            Lines::square((ix as f32 + 0.5 + offset) * ts, (iy as f32 + 0.5 + offset) * ts, rad);
        }

        Draw::reset();

        // TODO autoscale markers
        for m in crate::game::map_objectives::visible_markers(1) {
            crate::game::map_objectives::draw_marker(&m, 1.0, false);
        }
        Draw::reset();

        Draw::trans_set(&saved);
    }

    /// `drawSpawns()`
    pub fn draw_spawns(&self) {
        let state = Vars::state();
        if state.rules.hide_spawns || !state.has_spawns() || !state.rules.waves {
            return;
        }

        let Some(icon) = crate::gen_::Icon::units().as_texture_region_drawable().and_then(|t| t.get_region()) else { return };

        Lines::stroke(Scl::scl(3.0));

        let mut c2 = state.rules.wave_team.color.get();
        c2.set_value(1.2);
        Draw::color_lerp(&state.rules.wave_team.color.get(), &c2, Mathf::absin(Time::get().time, 16.0, 1.0));

        let rad = state.rules.drop_zone_radius;
        let curve = Mathf::curve_range(Time::get().time % 240.0, 120.0, 240.0);

        for tile in Vars::spawner().get_spawns().iter() {
            let (tx, ty) = (tile.worldx(), tile.worldy());

            Draw::rect_wh(&icon, tx, ty, icon.width as f32, icon.height as f32);
            Lines::circle(tx, ty, rad);
            if curve > 0.0 {
                Lines::circle(tx, ty, rad * arc_core::math::interp::Interp::apply(&arc_core::math::interp::pow3Out, curve));
            }
        }

        Draw::reset();
    }

    /// `getPixmap()`: runs `f` with the pixmap of the minimap (the current world must be loaded).
    pub fn with_pixmap<R>(&self, f: impl FnOnce(&Pixmap) -> R) -> Option<R> {
        self.s.pixmap.borrow().as_ref().map(f)
    }

    /// `getRegion()`
    pub fn get_region(&self) -> Option<TextureRegion> {
        let texture = self.s.texture.borrow().clone()?;
        let world = Vars::world();

        let sz = Mathf::clamp(BASE_SIZE * self.s.zoom.get(), BASE_SIZE, world.width().min(world.height()) as f32);
        let ts = Vars::tilesize as f32;
        let camera = Core::camera();
        let mut dx = camera.position.x / ts;
        let mut dy = camera.position.y / ts;
        dx = Mathf::clamp(dx, sz, world.width() as f32 - sz);
        dy = Mathf::clamp(dy, sz, world.height() as f32 - sz);
        let inv_tex_width = 1.0 / texture.width() as f32;
        let inv_tex_height = 1.0 / texture.height() as f32;
        let (x, y, width, height) = (dx - sz, world.height() as f32 - dy - sz, sz * 2.0, sz * 2.0);
        self.s.region.borrow_mut().set_uv(x * inv_tex_width, y * inv_tex_height, (x + width) * inv_tex_width, (y + height) * inv_tex_height);
        Some(self.s.region.borrow().clone())
    }

    /// `updateAll()`
    pub fn update_all(&self) {
        let (Some(texture), true) = (self.s.texture.borrow().clone(), self.s.pixmap.borrow().is_some()) else { return };
        if texture.is_disposed() || self.s.pixmap.borrow().as_ref().unwrap().is_disposed() {
            return;
        }
        let tiles = Vars::world().tiles();
        let mut colors = Vec::new();
        for tile in tiles.iter() {
            colors.push((tile.x.get() as i32, tile.y.get() as i32, self.color_for(Some(&tile))));
        }
        let mut pm = self.s.pixmap.borrow_mut();
        let pixmap = pm.as_mut().unwrap();
        let h = pixmap.height;
        for (x, y, c) in colors {
            pixmap.set(x, h - 1 - y, c);
        }
        texture.draw(pixmap);
    }

    /// `update(Tile tile)`
    pub fn update_tile(&self, tile: &Rc<Tile>) {
        if Vars::world().is_generating() || !Vars::state().is_game() {
            return;
        }

        if tile.build().is_some() && tile.is_center() {
            tile.get_linked_tiles(|other| {
                if !other.is_center() {
                    self.update_pixel(&other);
                }

                if tile.block().solid.get() && other.y.get() > 0 {
                    if let Some(low) = Vars::world().tile(other.x.get() as i32, other.y.get() as i32 - 1) {
                        if !low.solid() {
                            self.update_pixel(&low);
                        }
                    }
                }
            });
        }

        self.update_pixel(tile);
    }

    /// `updatePixel(Tile tile)`
    pub fn update_pixel(&self, tile: &Rc<Tile>) {
        self.s.updates.borrow_mut().add(tile.pos());
    }

    /// `updateUnitArray()`
    pub fn update_unit_array(&self) {
        let world = Vars::world();
        let ts = Vars::tilesize as f32;
        let sz = BASE_SIZE * self.s.zoom.get();
        let camera = Core::camera();
        let mut dx = camera.position.x / ts;
        let mut dy = camera.position.y / ts;
        dx = Mathf::clamp(dx, sz, world.width() as f32 - sz);
        dy = Mathf::clamp(dy, sz, world.height() as f32 - sz);

        let mut units = Vec::new();
        crate::entities::units_class::Units::nearby_rect((dx - sz) * ts, (dy - sz) * ts, sz * 2.0 * ts, sz * 2.0 * ts, &mut |u| units.push(u.clone()));
        *self.s.units.borrow_mut() = units;
    }

    fn real_block(&self, tile: &Rc<Tile>) -> &'static dyn BlockT {
        // TODO doesn't work properly until player goes and looks at block
        match tile.build() {
            None => tile.block(),
            Some(b) => {
                if Vars::state().rules.fog && !b.was_visible() {
                    Blocks::air()
                } else {
                    tile.block()
                }
            }
        }
    }

    fn color_for(&self, tile: Option<&Rc<Tile>>) -> i32 {
        let Some(tile) = tile else { return 0 };
        let world = Vars::world();
        let real = self.real_block(tile);
        let mut bc = real.minimap_color(tile);
        if bc == 0 && std::ptr::addr_eq(tile.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) && std::ptr::addr_eq(tile.overlay() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) {
            bc = tile.floor().minimap_color(tile);
        }

        let mut color = Color::default();
        color.set_rgba8888(if bc == 0 { MapIO::color_for(real, tile.floor(), tile.overlay(), tile.team()) } else { bc });
        color.mul_f(1.0 - Mathf::clamp01(world.get_darkness(tile.x.get() as i32, tile.y.get() as i32) / 4.0));

        let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
        let above_solid = ty < world.height() - 1 && world.tile(tx, ty + 1).is_some_and(|t| self.real_block(&t).solid.get());
        if std::ptr::addr_eq(real as *const dyn BlockT, Blocks::air() as *const dyn BlockT) && above_solid {
            color.mul_f(0.7);
        } else if tile.floor().is_liquid.get() && (ty >= world.height() - 1 || !world.tile(tx, ty + 1).is_some_and(|t| t.floor().is_liquid.get())) {
            color.mul_rgba(0.84, 0.84, 0.9, 1.0);
        }

        color.rgba()
    }

    /// `drawLabel(float x, float y, String text, Color color, float scaleFactor)`
    pub fn draw_label(&self, x: f32, y: f32, text: &str, color: &Color, scale_factor: f32) {
        self.draw_label_bg(x, y, text, color, scale_factor, true);
    }

    /// `drawLabel(float x, float y, String text, Color color, float scaleFactor, boolean bg)`
    pub fn draw_label_bg(&self, x: f32, y: f32, text: &str, color: &Color, scale_factor: f32, bg: bool) {
        let font = Fonts::outline();
        let mut l = GlyphLayout::new();
        let ints = font.uses_integer_positions();
        font.get_data().set_scale(1.0 / 1.25 / Scl::scl1() * scale_factor);
        font.set_use_integer_positions(false);

        l.set_text_wrap(&font, text, color, 90.0 * scale_factor, Align::left, false);

        if bg {
            let margin = 3.0 * scale_factor;
            Draw::color_rgba(0.0, 0.0, 0.0, 0.2);
            Fill::rect(x, y + l.height / 2.0 - l.height / 2.0, l.width + margin, l.height + margin);
            Draw::color();
        }

        font.set_color(color);
        font.draw_wrap(text, x - l.width / 2.0, y + l.height / 2.0, 90.0 * scale_factor, Align::left, false);
        font.set_use_integer_positions(ints);

        font.get_data().set_scale(1.0);
    }
}
