// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/PlanetRenderer.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::cubemap::Cubemap;
use arc_core::graphics::g2d::batch::Batch;
use arc_core::graphics::g2d::bloom::Bloom;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::gl_class::Gl;
use arc_core::graphics::mesh::Mesh;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec3::Vec3;
use arc_core::math::geom::vector::Vector;
use arc_core::util::disposable::Disposable;
use arc_ext_g3d::graphics::g3d::camera3_d::Camera3D;
use arc_ext_g3d::graphics::g3d::plane_batch3_d::PlaneBatch3D;
use arc_ext_g3d::graphics::g3d::vertex_batch3_d::VertexBatch3D;
use arc_ext_g3d::math::geom::mat3_d::Mat3D;

use crate::game::event_type::Trigger;
use crate::graphics::cubemap_mesh::CubemapMesh;
use crate::graphics::g3d::mesh_builder::MeshBuilder;
use crate::graphics::g3d::planet_params::PlanetParams;
use crate::graphics::pal::Pal;
use crate::type_::planet::Planet;
use crate::type_::sector::Sector;

pub const OUTLINE_RAD: f32 = 1.17;
pub const CAM_LENGTH: f32 = 4.0;

/// `outlineColor`
pub fn outline_color() -> Color {
    let mut c = Pal::accent;
    c.a = 1.0;
    c
}

/// `hoverColor`
pub fn hover_color() -> Color {
    let mut c = Pal::accent;
    c.a = 0.5;
    c
}

/// `borderColor`
pub fn border_color() -> Color {
    let mut c = Pal::accent;
    c.a = 0.3;
    c
}

/// `shadowColor`
pub fn shadow_color() -> Color {
    Color::rgbaf(0.0, 0.0, 0.0, 0.7)
}

/// `PlanetRenderer.PlanetInterfaceRenderer`
pub trait PlanetInterfaceRenderer {
    fn render_sectors(&self, planet: &'static Planet);
    fn render_projections(&self, planet: &'static Planet);
    fn render_over_projections(&self, _planet: &'static Planet) {}
}

/// `PlanetRenderer`
pub struct PlanetRenderer {
    /// Camera used for rendering.
    pub cam: RefCell<Camera3D>,
    /// Raw vertex batch.
    pub batch: RefCell<VertexBatch3D>,
    pub projector: Rc<PlaneBatch3D>,
    pub mat: RefCell<Mat3D>,
    pub bloom: RefCell<Bloom>,
    pub atmosphere: RefCell<Mesh>,
    // seed: 8kmfuix03fw
    pub skybox: CubemapMesh,
}

impl PlanetRenderer {
    /// `new PlanetRenderer()`
    pub fn new() -> PlanetRenderer {
        let projector = Rc::new(PlaneBatch3D::new());
        projector.set_scaling(1.0 / 150.0);
        let mut cam = Camera3D::new();
        cam.fov = 60.0;
        cam.far = 150.0;

        let mut bloom = Bloom::new_size(Core::graphics().get_width() / 4, Core::graphics().get_height() / 4, true, false);
        bloom.set_threshold(0.8);
        bloom.blur_passes = 6;

        PlanetRenderer {
            cam: RefCell::new(cam),
            batch: RefCell::new(VertexBatch3D::with_max(20000, false, true, 0)),
            projector,
            mat: RefCell::new(Mat3D::new()),
            bloom: RefCell::new(bloom),
            atmosphere: RefCell::new(MeshBuilder::build_hex_color(&Color::white, 2, 1.5)),
            skybox: CubemapMesh::new(Cubemap::new_base("cubemaps/stars/")),
        }
    }

    /// Render the entire planet scene to the screen.
    pub fn render(&self, params: &mut PlanetParams) {
        Draw::flush();
        Gl::clear(Gl::depthBufferBit);
        Gl::enable(Gl::depthTest);
        Gl::depth_mask(true);

        Gl::enable(Gl::cullFace);
        Gl::cull_face(Gl::back);

        let w = if params.view_w <= 0 { Core::graphics().get_width() } else { params.view_w };
        let h = if params.view_h <= 0 { Core::graphics().get_height() } else { params.view_h };

        self.bloom.borrow_mut().blending = !params.draw_skybox;

        {
            let mut cam = self.cam.borrow_mut();
            // lock to up vector so it doesn't get confusing
            cam.up.set(&Vec3::Y);

            cam.resize(w as f32, h as f32);
            let planet = params.planet;
            let reach = planet.radius.get() + planet.cam_radius.get();
            params.cam_pos.set_length(reach * CAM_LENGTH + (params.zoom - 1.0) * reach * 2.0);

            if let Some(other) = params.other_cam_pos {
                cam.position.set(&other);
                cam.position.lerp(&planet.position.get(), params.other_cam_alpha);
                cam.position.add(&params.cam_pos);
            } else {
                cam.position.set(&planet.position.get());
                cam.position.add(&params.cam_pos);
            }
            // cam.up.set(params.camUp); //TODO broken
            cam.look_at(&planet.position.get());
            cam.update();
            // write back once it changes.
            params.cam_up.set(&cam.up);
            params.cam_dir.set(&cam.direction);

            self.projector.proj(&cam.combined);
            self.batch.borrow_mut().set_proj(&cam.combined);
        }

        Events::fire_enum(Trigger::universeDrawBegin);

        // begin bloom
        {
            let mut bloom = self.bloom.borrow_mut();
            bloom.resize(w, h);
            bloom.capture();
        }

        if params.draw_skybox {
            // render skybox at 0,0,0
            let combined = {
                let mut cam = self.cam.borrow_mut();
                let last_pos = cam.position;
                cam.position.set(&Vec3::Zero);
                cam.update();
                let c = cam.combined;
                cam.position = last_pos;
                c
            };

            Gl::depth_mask(false);

            self.skybox.render(&combined);

            Gl::depth_mask(true);

            self.cam.borrow_mut().update();
        }

        Events::fire_enum(Trigger::universeDraw);

        let solar_system = params.planet.solar_system.get().expect("solar system");
        self.render_planet(solar_system, params);
        self.render_transparent(solar_system, params);

        // TODO: will draw under icons and look bad. maybe limit arcs based on facing dot product
        if let Some(renderer) = params.renderer.clone() {
            let mut m = Mat3D::new();
            params.planet.get_transform(&mut m);
            self.batch.borrow_mut().proj().mul(&m);
            renderer.render_over_projections(params.planet);
        }

        self.bloom.borrow_mut().render();

        Events::fire_enum(Trigger::universeDrawEnd);

        Gl::enable(Gl::blend);

        if let Some(renderer) = params.renderer.clone() {
            renderer.render_projections(params.planet);
        }

        Gl::disable(Gl::cullFace);
        Gl::disable(Gl::depthTest);

        self.cam.borrow_mut().update();
    }

    /// `renderPlanet(Planet planet, PlanetParams params)`
    pub fn render_planet(&self, planet: &'static Planet, params: &PlanetParams) {
        if !planet.visible() {
            return;
        }

        let (contains, combined) = {
            let mut cam = self.cam.borrow_mut();
            cam.update();
            (cam.frustum.contains_sphere(&planet.position.get(), planet.clip_radius.get()), cam.combined)
        };

        if contains {
            // render planet at offsetted position in the world
            let mut m = Mat3D::new();
            planet.get_transform(&mut m);
            planet.draw(params, &combined, &m);
        }

        let children = planet.children.borrow().clone();
        for child in children {
            self.render_planet(child, params);
        }
    }

    /// `renderTransparent(Planet planet, PlanetParams params)`
    pub fn render_transparent(&self, planet: &'static Planet, params: &PlanetParams) {
        if !planet.visible() {
            return;
        }

        let combined = self.cam.borrow().combined;
        let mut m = Mat3D::new();
        planet.get_transform(&mut m);
        planet.draw_clouds(params, &combined, &m);

        if planet.has_grid() && std::ptr::eq(planet, params.planet) && params.draw_ui {
            self.render_sectors(planet, params);
        }

        let contains = self.cam.borrow().frustum.contains_sphere(&planet.position.get(), planet.clip_radius.get());
        if contains && planet.parent.get().is_some() && planet.has_atmosphere.get() && (params.always_draw_atmosphere || Core::settings().get_bool("atmosphere")) {
            planet.draw_atmosphere(&mut self.atmosphere.borrow_mut());
        }

        let children = planet.children.borrow().clone();
        for child in children {
            self.render_transparent(child, params);
        }

        self.batch.borrow_mut().set_proj(&combined);

        if params.draw_ui {
            self.render_orbit(planet, params);
        }
    }

    /// `renderOrbit(Planet planet, PlanetParams params)`
    pub fn render_orbit(&self, planet: &'static Planet, params: &PlanetParams) {
        let Some(parent) = planet.parent.get() else { return };
        if !planet.visible() || params.ui_alpha <= 0.02 || !planet.draw_orbit.get() {
            return;
        }

        let center = parent.position.get();
        let radius = planet.orbit_radius.get();
        let points = (radius * 10.0) as i32;
        let mut batch = self.batch.borrow_mut();
        Angles::circle_vectors(points, radius, |cx, cy| {
            let mut v = center;
            v.add_xyz(cx, 0.0, cy);
            let mut c = Pal::gray;
            c.a = params.ui_alpha;
            batch.vertex_vec_color(&v, &c);
        });
        batch.flush(Gl::lineLoop);
    }

    /// `renderSectors(Planet planet, PlanetParams params)`
    pub fn render_sectors(&self, planet: &'static Planet, params: &PlanetParams) {
        if params.ui_alpha <= 0.02 {
            return;
        }
        planet.render_sectors(self, params);
    }

    /// `drawArcLine(Planet planet, Vec3 a, Vec3 b)`
    pub fn draw_arc_line(&self, planet: &'static Planet, a: &Vec3, b: &Vec3) {
        let mut to = Pal::accent;
        to.a = 0.0;
        self.draw_arc_line_full(planet, a, b, &Pal::accent, &to, 1.0, 80.0, 25, 0.006);
    }

    /// `drawArc(Planet planet, Vec3 a, Vec3 b)`
    pub fn draw_arc(&self, planet: &'static Planet, a: &Vec3, b: &Vec3) {
        self.draw_arc_colors(planet, a, b, &Pal::accent, &Color::clear, 1.0);
    }

    /// `drawArc(Planet planet, Vec3 a, Vec3 b, Color from, Color to, float length)`
    pub fn draw_arc_colors(&self, planet: &'static Planet, a: &Vec3, b: &Vec3, from: &Color, to: &Color, length: f32) {
        self.draw_arc_full(planet, a, b, from, to, length, 80.0, 25);
    }

    /// `drawArc(Planet planet, Vec3 a, Vec3 b, Color from, Color to, float length, float timeScale, int pointCount)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_arc_full(&self, planet: &'static Planet, a: &Vec3, b: &Vec3, from: &Color, to: &Color, length: f32, time_scale: f32, point_count: i32) {
        planet.draw_arc(&mut self.batch.borrow_mut(), a, b, from, to, length, time_scale, point_count);
    }

    /// `drawArcLine(Planet planet, Vec3 a, Vec3 b, Color from, Color to, float length, float timeScale, int pointCount, float stroke)`
    #[allow(clippy::too_many_arguments)]
    pub fn draw_arc_line_full(&self, planet: &'static Planet, a: &Vec3, b: &Vec3, from: &Color, to: &Color, length: f32, time_scale: f32, point_count: i32, stroke: f32) {
        planet.draw_arc_line(&mut self.batch.borrow_mut(), a, b, from, to, length, time_scale, point_count, stroke);
    }

    /// `drawBorders(Sector sector, Color base, float alpha)`
    pub fn draw_borders(&self, sector: &Sector, base: &Color, alpha: f32) {
        let mut batch = self.batch.borrow_mut();
        sector.planet.draw_borders(&mut batch, sector, base, alpha);
        if batch.get_num_vertices() >= batch.get_max_vertices() - 6 * 6 {
            batch.flush(Gl::triangles);
        }
    }

    /// `drawPlane(Sector sector, Runnable run)`
    pub fn draw_plane(&self, sector: &Sector, run: impl FnOnce()) {
        Draw::batch_run(self.projector.clone() as Rc<dyn Batch>, || {
            self.set_plane(sector);
            run();
        });
    }

    /// `setPlane(Sector sector)`
    pub fn set_plane(&self, sector: &Sector) {
        sector.planet.set_plane(sector, &self.projector);
    }

    /// `fill(Sector sector, Color color, float offset)`
    pub fn fill(&self, sector: &Sector, color: &Color, offset: f32) {
        sector.planet.fill(&mut self.batch.borrow_mut(), sector, color, offset);
    }

    /// `drawSelection(Sector sector, float alpha)`
    pub fn draw_selection_alpha(&self, sector: &Sector, alpha: f32) {
        let mut c = Pal::accent;
        c.a = alpha;
        self.draw_selection(sector, &c, 0.04, 0.001);
    }

    /// `drawSelection(Sector sector, Color color, float stroke, float length)`
    pub fn draw_selection(&self, sector: &Sector, color: &Color, stroke: f32, length: f32) {
        sector.planet.draw_selection(&mut self.batch.borrow_mut(), sector, color, stroke, length);
    }

    /// Draws sector when selected. Supply the batch with triangle vertices.
    /// `drawSpecialSelection(Sector sector, Color color, float stroke, float length)`
    pub fn draw_special_selection(&self, sector: &Sector, color: &Color, stroke: f32, length: f32) {
        self.draw_selection(sector, color, stroke, length);

        let planet = sector.planet;
        let grid = planet.grid.borrow().clone().expect("planet grid");
        let arad = (OUTLINE_RAD + length) * planet.radius.get();
        let span = 0.1;

        let corners = &sector.tile.corners;
        let mut i = 0;
        while i < corners.len() {
            let next = &grid.corners[corners[(i + 1) % corners.len()] as usize];
            let curr = &grid.corners[corners[i] as usize];

            let (mut nv, mut cv, mut tv) = (next.v, curr.v, sector.tile.v);
            nv.scl(arad);
            cv.scl(arad);
            tv.scl(arad);

            let mut v31 = cv;
            v31.sub(&tv).set_length(cv.dst(&tv) - stroke).add(&tv);
            let mut v32 = nv;
            v32.sub(&tv).set_length(nv.dst(&tv) - stroke).add(&tv);
            let mut v33 = v31;
            v33.lerp(&v32, span);
            let mut v34 = v31;
            v34.lerp(&v32, 1.0 - span);

            // the setLength argument of Java is evaluated after `set(...).sub(...)`: it is the length of (v - tile.v)
            let mut p31 = v33;
            p31.sub(&tv);
            let l31 = p31.len() - stroke;
            p31.set_length(l31).add(&tv);
            let mut p32 = v34;
            p32.sub(&tv);
            let l32 = p32.len() - stroke;
            p32.set_length(l32).add(&tv);

            self.batch.borrow_mut().quad(&v33, &v34, &p32, &p31, color);

            i += 2;
        }
    }
}

impl Default for PlanetRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Disposable for PlanetRenderer {
    fn dispose(&mut self) {
        self.skybox.dispose();
        self.batch.borrow_mut().dispose();
        self.bloom.borrow_mut().dispose();
        self.atmosphere.borrow_mut().dispose();
    }
}
