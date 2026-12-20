// port of: Mindustry-160.8/core/src/mindustry/graphics/FogRenderer.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::scissor_stack::ScissorStack;
use arc_core::graphics::gl::frame_buffer::FrameBuffer;
use arc_core::graphics::texture::{Texture, TextureFilter};
use arc_core::math::geom::rect::Rect;

use crate::game::event_type::WorldLoadEvent;
use crate::game::fog_control::FogEvent;
use crate::game::team::Team;
use crate::graphics::shaders::Shaders;
use crate::vars::Vars;
use crate::world::meta::block_flag::BlockFlag;

/// `FogRenderer`
pub struct FogRenderer {
    static_fog: RefCell<FrameBuffer>,
    dynamic_fog: RefCell<FrameBuffer>,
    events: Rc<RefCell<Vec<FogEvent>>>,
    rect: RefCell<Rect>,
    last_team: Rc<Cell<Option<&'static Team>>>,
}

impl FogRenderer {
    /// `FogRenderer()`
    pub fn new() -> FogRenderer {
        let events: Rc<RefCell<Vec<FogEvent>>> = Rc::new(RefCell::new(Vec::new()));
        let last_team: Rc<Cell<Option<&'static Team>>> = Rc::new(Cell::new(None));
        let (e, l) = (events.clone(), last_team.clone());
        Events::on(move |_: &WorldLoadEvent| {
            l.set(None);
            e.borrow_mut().clear();
        });
        FogRenderer { static_fog: RefCell::new(FrameBuffer::new()), dynamic_fog: RefCell::new(FrameBuffer::new()), events, rect: RefCell::new(Rect::default()), last_team }
    }

    /// `handleEvent(long event)`
    pub fn handle_event(&self, event: FogEvent) {
        self.events.borrow_mut().push(event);
    }

    /// `getStaticTexture()`
    pub fn get_static_texture(&self) -> Rc<Texture> {
        self.static_fog.borrow().get_texture().clone()
    }

    /// `getDynamicTexture()`
    pub fn get_dynamic_texture(&self) -> Rc<Texture> {
        self.dynamic_fog.borrow().get_texture().clone()
    }

    /// `drawFog()`
    pub fn draw_fog(&self) {
        let player_team = Vars::player().team();
        // there is no fog.
        if Vars::fog_control().get_discovered(player_team).is_none() {
            return;
        }

        let world = Vars::world();
        let state = Vars::state();
        let tilesize = Vars::tilesize as f32;

        // resize if world size changes
        let mut clear_static = self.static_fog.borrow_mut().resize_check(world.width(), world.height());
        self.dynamic_fog.borrow_mut().resize(world.width(), world.height());

        if state.rules.static_fog && !self.last_team.get().is_some_and(|t| std::ptr::eq(t, player_team)) {
            self.copy_from_cpu();
            self.last_team.set(Some(player_team));
            clear_static = false;
        }

        let (sw, sh) = (self.static_fog.borrow().get_width(), self.static_fog.borrow().get_height());

        // draw dynamic fog every frame
        {
            Draw::proj_ortho(0.0, 0.0, sw as f32 * tilesize, sh as f32 * tilesize);
            self.dynamic_fog.borrow_mut().begin_clear(&Color::black);
            ScissorStack::push(self.rect.borrow_mut().set(1.0, 1.0, (sw - 2) as f32, (sh - 2) as f32));

            let team = Vars::player().team();
            for build in Vars::indexer().get_flagged(team, BlockFlag::hasFogRadius).iter() {
                Self::poly(build.x(), build.y(), build.fog_radius() * tilesize);
            }

            for unit in team.data().units.borrow().iter() {
                Self::poly(unit.x(), unit.y(), unit.type_().fog_radius.get() * tilesize);
            }

            self.dynamic_fog.borrow_mut().end();
            ScissorStack::pop();
            Draw::proj_camera(Core::camera());
        }

        // grab static events
        if state.rules.static_fog && (clear_static || !self.events.borrow().is_empty()) {
            // set projection to whole map
            Draw::proj_ortho(0.0, 0.0, sw as f32, sh as f32);

            // if the buffer resized, it contains garbage now, clearStatic it.
            if clear_static {
                self.static_fog.borrow_mut().begin_clear(&Color::black);
            } else {
                self.static_fog.borrow_mut().begin();
            }

            ScissorStack::push(self.rect.borrow_mut().set(1.0, 1.0, (sw - 2) as f32, (sh - 2) as f32));

            Draw::color_c(&Color::white);

            // process new static fog events
            let events = std::mem::take(&mut *self.events.borrow_mut());
            for e in events {
                Self::render_event(e);
            }

            self.static_fog.borrow_mut().end();
            ScissorStack::pop();
            Draw::proj_camera(Core::camera());
        }

        if state.rules.static_fog {
            self.static_fog.borrow().get_texture().set_filter(TextureFilter::linear);
        }
        self.dynamic_fog.borrow().get_texture().set_filter(TextureFilter::linear);

        Draw::shader(Shaders::fog());
        let dc = state.rules.dynamic_color;
        Draw::color_ca(&dc, if dc.a.is_nan() { 0.5 } else { dc.a.max(0.5) });
        Draw::fbo(self.dynamic_fog.borrow().get_texture(), world.width(), world.height(), Vars::tilesize);

        // TODO ai check?
        if state.rules.static_fog {
            // TODO why does this require a half-tile offset while dynamic does not
            Draw::color_ca(&state.rules.static_color, 1.0);
            Draw::fbo_offset(self.static_fog.borrow().get_texture(), world.width(), world.height(), Vars::tilesize, tilesize / 2.0);
        }

        Draw::shader_reset();
    }

    fn poly(x: f32, y: f32, rad: f32) {
        Fill::poly(x, y, 20, rad);
    }

    fn render_event(e: FogEvent) {
        let (x, y, radius, _team) = e;
        let tile = Vars::world().tile(x, y);
        let mut o = 0.0;

        // visual offset for uneven blocks; this is not reflected on the CPU, but it doesn't really matter
        if tile.is_some_and(|t| t.block().size.get() % 2 == 0 && t.is_center()) {
            o = 0.5;
        }

        Fill::poly(x as f32 + 0.5 + o, y as f32 + 0.5 + o, 20, radius as f32 + 0.3);
    }

    /// `copyFromCpu()`
    pub fn copy_from_cpu(&self) {
        let world = Vars::world();
        self.static_fog.borrow_mut().resize(world.width(), world.height());
        self.static_fog.borrow_mut().begin_clear(&Color::black);
        let (sw, sh) = (self.static_fog.borrow().get_width(), self.static_fog.borrow().get_height());
        Draw::proj_ortho(0.0, 0.0, sw as f32, sh as f32);
        Draw::color();

        let (ww, wh) = (world.width(), world.height());
        let data = Vars::fog_control().get_discovered(Vars::player().team());
        let len = world.width() * world.height();
        if let Some(data) = data {
            for i in 0..len {
                if data.get(i) {
                    // TODO slow, could do scanlines instead at the very least.
                    let (x, y) = (i % ww, i / ww);

                    // manually clip with 1 pixel of padding so the borders are never fully revealed
                    if x > 0 && y > 0 && x < ww - 1 && y < wh - 1 {
                        Fill::rect(x as f32 + 0.5, y as f32 + 0.5, 1.0, 1.0);
                    }
                }
            }
        }

        self.static_fog.borrow_mut().end();
        Draw::proj_camera(Core::camera());
    }
}

impl Default for FogRenderer {
    fn default() -> Self {
        Self::new()
    }
}
