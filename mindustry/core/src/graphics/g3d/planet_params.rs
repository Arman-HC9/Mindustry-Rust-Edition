// port of: Mindustry-160.8/core/src/mindustry/graphics/g3d/PlanetParams.java

use std::rc::Rc;

use arc_core::math::geom::vec3::Vec3;
use mindustry_attrs::Reflect;

use crate::content::planets::Planets;
use crate::graphics::g3d::planet_renderer::PlanetInterfaceRenderer;
use crate::type_::planet::Planet;

/// Parameters for rendering a solar system.
#[derive(Clone, Reflect)]
#[java(class = "mindustry.graphics.g3d.PlanetParams")]
pub struct PlanetParams {
    /// Camera direction relative to the planet. Length is determined by zoom.
    pub cam_pos: Vec3,
    /// If not null, this is the position of the "previous" planet for smooth camera movement.
    pub other_cam_pos: Option<Vec3>,
    /// Interpolation value for otherCamPos.
    pub other_cam_alpha: f32,
    /// Camera up vector.
    pub cam_up: Vec3,
    /// the unit length direction vector of the camera
    pub cam_dir: Vec3,
    /// Planet being looked at.
    pub planet: &'static Planet,

    /// Zoom relative to planet.
    pub zoom: f32,
    /// Alpha of orbit rings and other UI elements.
    pub ui_alpha: f32,
    /// If false, orbit and sector grid are not drawn.
    pub draw_ui: bool,
    /// If true, a space skybox is drawn.
    pub draw_skybox: bool,

    /// Handles drawing details (transient).
    #[java(skip)]
    pub renderer: Option<Rc<dyn PlanetInterfaceRenderer>>,
    /// Viewport size. <=0 to use screen size. Do not change in rules (transient).
    #[java(transient)]
    pub view_w: i32,
    #[java(transient)]
    pub view_h: i32,
    /// If true, atmosphere will be drawn regardless of player options (transient).
    #[java(transient)]
    pub always_draw_atmosphere: bool,
}

impl PlanetParams {
    /// `new PlanetParams()` (needs the content loaded: `planet = Planets.serpulo`)
    pub fn new() -> PlanetParams {
        PlanetParams {
            cam_pos: Vec3::new(0.0, 0.0, 4.0),
            other_cam_pos: None,
            other_cam_alpha: 0.0,
            cam_up: Vec3::new(0.0, 1.0, 0.0),
            cam_dir: Vec3::new(0.0, 0.0, -1.0),
            planet: Planets::serpulo(),
            zoom: 1.0,
            ui_alpha: 1.0,
            draw_ui: false,
            draw_skybox: true,
            renderer: None,
            view_w: -1,
            view_h: -1,
            always_draw_atmosphere: false,
        }
    }
}

impl Default for PlanetParams {
    fn default() -> Self {
        Self::new()
    }
}
