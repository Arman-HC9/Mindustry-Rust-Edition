// port of: Mindustry-160.8/core/src/mindustry/graphics/Shaders.java

// PORT-INCOMPLETE: `ShockwaveShader` (disabled in Java: `//shockwave = new ShockwaveShader()`) is not ported.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::gl::shader::{Shader, ShaderImpl};
use arc_core::graphics::texture::{Texture, TextureFilter, TextureWrap};
use arc_core::math::geom::vec3::Vec3;
use arc_core::rt::global::Global;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::util::time::Time;

use crate::vars::Vars;

macro_rules! shaders_state {
    ($($(#[$m:meta])* $name:ident: $ty:ty),* $(,)?) => {
        #[derive(Default)]
        struct ShadersState { $($name: Option<Rc<$ty>>),* }

        static STATE: Global<ShadersState> = Global::lazy(ShadersState::default);

        #[allow(non_snake_case)]
        impl Shaders {
            $(
                $(#[$m])*
                pub fn $name() -> Rc<$ty> {
                    STATE.get().$name.clone().unwrap_or_else(|| panic!("NullPointerException: Shaders.{} is null", stringify!($name)))
                }
            )*
        }
    };
}

/// `Shaders`
pub struct Shaders;

shaders_state! {
    blockbuild: BlockBuildShader,
    shield: ShieldShader,
    buildBeam: BuildBeamShader,
    build: UnitBuildShader,
    armor: UnitArmorShader,
    darkness: LoadShader,
    fog: LoadShader,
    light: LightShader,
    water: SurfaceShader,
    mud: SurfaceShader,
    tar: SurfaceShader,
    slag: SurfaceShader,
    cryofluid: SurfaceShader,
    space: SpaceShader,
    caustics: SurfaceShader,
    arkycite: SurfaceShader,
    planet: PlanetShader,
    clouds: CloudShader,
    planetGrid: PlanetGridShader,
    atmosphere: AtmosphereShader,
    mesh: LoadShader,
    unlit: LoadShader,
    unlitWhite: LoadShader,
    screenspace: LoadShader,
}

impl Shaders {
    /// Whether `Shaders.init()` has run (false on a headless launch: every shader is null).
    pub fn loaded() -> bool {
        STATE.get().mesh.is_some()
    }

    /// `shield` (nullable: the shader may fail to load)
    pub fn shield_opt() -> Option<Rc<ShieldShader>> {
        STATE.get().shield.clone()
    }

    /// `init()`
    pub fn init() {
        let s = STATE.get();
        s.mesh = Some(Rc::new(LoadShader::new("planet", "mesh")));
        s.blockbuild = Some(Rc::new(BlockBuildShader::new()));
        s.shield = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Rc::new(ShieldShader::new()))).ok();
        s.fog = Some(Rc::new(LoadShader::new("fog", "default")));
        s.buildBeam = Some(Rc::new(BuildBeamShader::new()));
        s.build = Some(Rc::new(UnitBuildShader::new()));
        s.armor = Some(Rc::new(UnitArmorShader::new()));
        s.darkness = Some(Rc::new(LoadShader::new("darkness", "default")));
        s.light = Some(Rc::new(LightShader::new()));
        s.water = Some(Rc::new(SurfaceShader::new("water")));
        s.arkycite = Some(Rc::new(SurfaceShader::new("arkycite")));
        s.mud = Some(Rc::new(SurfaceShader::new("mud")));
        s.tar = Some(Rc::new(SurfaceShader::new("tar")));
        s.slag = Some(Rc::new(SurfaceShader::new("slag")));
        s.cryofluid = Some(Rc::new(SurfaceShader::new("cryofluid")));
        s.space = Some(Rc::new(SpaceShader::new("space")));
        s.caustics = Some(Rc::new(SurfaceShader::with_texture("caustics", "caustics")));
        s.planet = Some(Rc::new(PlanetShader::new()));
        s.clouds = Some(Rc::new(CloudShader::new()));
        s.planetGrid = Some(Rc::new(PlanetGridShader::new()));
        s.atmosphere = Some(Rc::new(AtmosphereShader::new()));
        s.unlit = Some(Rc::new(LoadShader::new("planet", "unlit")));
        s.unlitWhite = Some(Rc::new(LoadShader::new("planet", "unlitwhite")));
        s.screenspace = Some(Rc::new(LoadShader::new("screenspace", "screenspace")));

        // disabled for now...
        // shockwave = new ShockwaveShader();
    }

    /// `getShaderFi(String file)`
    pub fn get_shader_fi(file: &str) -> Fi {
        Vars::tree().get(&format!("shaders/{file}"))
    }
}

macro_rules! impl_shader {
    ($t:ty) => {
        impl std::ops::Deref for $t {
            type Target = Shader;

            fn deref(&self) -> &Shader {
                &self.shader
            }
        }
    };
}

/// `Shaders.LoadShader`: a plain shader loaded from the shader files.
pub struct LoadShader {
    pub shader: Shader,
}

impl LoadShader {
    /// `LoadShader(String frag, String vert)`
    pub fn new(frag: &str, vert: &str) -> LoadShader {
        LoadShader { shader: Shader::new_files(&Shaders::get_shader_fi(&format!("{vert}.vert")), &Shaders::get_shader_fi(&format!("{frag}.frag"))) }
    }
}

impl_shader!(LoadShader);

impl ShaderImpl for LoadShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }
}

/// `Shaders.AtmosphereShader`
pub struct AtmosphereShader {
    pub shader: Shader,
    /// `planet`: PORT-INCOMPLETE (the planet renderer)
    pub planet: Cell<Option<&'static crate::type_::planet::Planet>>,
}

impl AtmosphereShader {
    pub fn new() -> AtmosphereShader {
        AtmosphereShader { shader: LoadShader::new("atmosphere", "atmosphere").shader, planet: Cell::new(None) }
    }
}

impl_shader!(AtmosphereShader);

impl ShaderImpl for AtmosphereShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        let planets = Vars::renderer().planets();
        let cam = planets.cam.borrow();
        let planet = self.planet.get().expect("NullPointerException: AtmosphereShader.planet");
        let sh = &self.shader;
        sh.set_uniformf2("u_resolution", Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);

        sh.set_uniformf("u_time", Time::get().global_time / 10.0);
        sh.set_uniformf_vec3("u_campos", &cam.position);
        let mut rc = cam.position;
        arc_core::math::geom::vector::Vector::sub(&mut rc, &planet.position.get());
        sh.set_uniformf_vec3("u_rcampos", &rc);
        sh.set_uniformf_vec3("u_light", &planet.get_light_normal());
        let c = planet.atmosphere_color.get();
        sh.set_uniformf3("u_color", c.r, c.g, c.b);
        sh.set_uniformf("u_innerRadius", planet.radius.get() + planet.atmosphere_rad_in.get());
        sh.set_uniformf("u_outerRadius", planet.radius.get() + planet.atmosphere_rad_out.get());

        let mut mat = arc_ext_g3d::math::geom::mat3_d::Mat3D::new();
        sh.set_uniform_matrix4_values("u_model", &planet.get_transform(&mut mat).val);
        sh.set_uniform_matrix4_values("u_projection", &cam.combined.val);
        sh.set_uniform_matrix4_values("u_invproj", &cam.inv_projection_view.val);
    }
}

/// `Shaders.PlanetShader`
pub struct PlanetShader {
    pub shader: Shader,
    pub light_dir: Cell<Vec3>,
    pub ambient_color: Cell<Color>,
    pub cam_dir: Cell<Vec3>,
    pub cam_pos: Cell<Vec3>,
    pub emissive: Cell<bool>,
    pub planet: Cell<Option<&'static crate::type_::planet::Planet>>,
}

impl PlanetShader {
    pub fn new() -> PlanetShader {
        let mut ld = Vec3::new(1.0, 1.0, 1.0);
        arc_core::math::geom::vector::Vector::nor(&mut ld);
        PlanetShader {
            shader: LoadShader::new("planet", "planet").shader,
            light_dir: Cell::new(ld),
            ambient_color: Cell::new(Color::white),
            cam_dir: Cell::new(Vec3::default()),
            cam_pos: Cell::new(Vec3::default()),
            emissive: Cell::new(false),
            planet: Cell::new(None),
        }
    }
}

impl_shader!(PlanetShader);

impl ShaderImpl for PlanetShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        let planets = Vars::renderer().planets();
        let cam = planets.cam.borrow();
        let mut cam_dir = cam.direction;
        arc_core::math::geom::vector::Vector::set(&mut cam_dir, &cam.direction);
        cam_dir.rotate(&Vec3::Y, self.planet.get().expect("NullPointerException: PlanetShader.planet").get_rotation());
        self.cam_dir.set(cam_dir);
        self.cam_pos.set(cam.position);

        self.shader.set_uniformf_vec3("u_lightdir", &self.light_dir.get());
        let c = self.ambient_color.get();
        self.shader.set_uniformf3("u_ambientColor", c.r, c.g, c.b);
        self.shader.set_uniformf_vec3("u_camdir", &self.cam_dir.get());
        self.shader.set_uniformf_vec3("u_campos", &cam.position);
        self.shader.set_uniformf("u_emissive", if self.emissive.get() { 1.0 } else { 0.0 });
    }
}

/// `Shaders.CloudShader`
pub struct CloudShader {
    pub shader: Shader,
    pub light_dir: Cell<Vec3>,
    pub ambient_color: Cell<Color>,
    pub cam_dir: Cell<Vec3>,
    pub alpha: Cell<f32>,
    pub planet: Cell<Option<&'static crate::type_::planet::Planet>>,
}

impl CloudShader {
    pub fn new() -> CloudShader {
        let mut ld = Vec3::new(1.0, 1.0, 1.0);
        arc_core::math::geom::vector::Vector::nor(&mut ld);
        CloudShader { shader: LoadShader::new("planet", "clouds").shader, light_dir: Cell::new(ld), ambient_color: Cell::new(Color::white), cam_dir: Cell::new(Vec3::default()), alpha: Cell::new(1.0), planet: Cell::new(None) }
    }
}

impl_shader!(CloudShader);

impl ShaderImpl for CloudShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        let planets = Vars::renderer().planets();
        let mut cam_dir = planets.cam.borrow().direction;
        cam_dir.rotate(&Vec3::Y, self.planet.get().expect("NullPointerException: CloudShader.planet").get_rotation());
        self.cam_dir.set(cam_dir);

        self.shader.set_uniformf("u_alpha", self.alpha.get());
        self.shader.set_uniformf("u_emissive", 0.0);
        self.shader.set_uniformf_vec3("u_lightdir", &self.light_dir.get());
        let c = self.ambient_color.get();
        self.shader.set_uniformf3("u_ambientColor", c.r, c.g, c.b);
    }
}

/// `Shaders.PlanetGridShader`
pub struct PlanetGridShader {
    pub shader: Shader,
    pub mouse: Cell<Vec3>,
}

impl PlanetGridShader {
    pub fn new() -> PlanetGridShader {
        PlanetGridShader { shader: LoadShader::new("planetgrid", "planetgrid").shader, mouse: Cell::new(Vec3::default()) }
    }
}

impl_shader!(PlanetGridShader);

impl ShaderImpl for PlanetGridShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        self.shader.set_uniformf_vec3("u_mouse", &self.mouse.get());
    }
}

/// `Shaders.LightShader`
pub struct LightShader {
    pub shader: Shader,
    pub ambient: Cell<Color>,
}

impl LightShader {
    pub fn new() -> LightShader {
        LightShader { shader: LoadShader::new("light", "screenspace").shader, ambient: Cell::new(Color::rgbaf(0.01, 0.01, 0.04, 0.99)) }
    }
}

impl_shader!(LightShader);

impl ShaderImpl for LightShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        self.shader.set_uniformf_color("u_ambient", &self.ambient.get());
    }
}

/// `Shaders.UnitBuildShader`
pub struct UnitBuildShader {
    pub shader: Shader,
    pub progress: Cell<f32>,
    pub time: Cell<f32>,
    pub color: Cell<Color>,
    pub region: RefCell<TextureRegion>,
}

impl UnitBuildShader {
    pub fn new() -> UnitBuildShader {
        UnitBuildShader {
            shader: LoadShader::new("unitbuild", "default").shader,
            progress: Cell::new(0.0),
            time: Cell::new(0.0),
            color: Cell::new(Color::default()),
            region: RefCell::new(TextureRegion::default()),
        }
    }
}

impl_shader!(UnitBuildShader);

impl ShaderImpl for UnitBuildShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        let region = self.region.borrow();
        self.shader.set_uniformf("u_time", self.time.get());
        self.shader.set_uniformf_color("u_color", &self.color.get());
        self.shader.set_uniformf("u_progress", self.progress.get());
        self.shader.set_uniformf2("u_uv", region.u, region.v);
        self.shader.set_uniformf2("u_uv2", region.u2, region.v2);
        let tex = region.texture.as_ref().expect("NullPointerException: region.texture");
        self.shader.set_uniformf2("u_texsize", tex.width() as f32, tex.height() as f32);
    }
}

/// `Shaders.UnitArmorShader`
pub struct UnitArmorShader {
    pub shader: Shader,
    pub progress: Cell<f32>,
    pub time: Cell<f32>,
    pub region: RefCell<TextureRegion>,
}

impl UnitArmorShader {
    pub fn new() -> UnitArmorShader {
        UnitArmorShader { shader: LoadShader::new("unitarmor", "default").shader, progress: Cell::new(0.0), time: Cell::new(0.0), region: RefCell::new(TextureRegion::default()) }
    }
}

impl_shader!(UnitArmorShader);

impl ShaderImpl for UnitArmorShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        let region = self.region.borrow();
        self.shader.set_uniformf("u_time", self.time.get());
        self.shader.set_uniformf("u_progress", self.progress.get());
        self.shader.set_uniformf2("u_uv", region.u, region.v);
        self.shader.set_uniformf2("u_uv2", region.u2, region.v2);
        let tex = region.texture.as_ref().expect("NullPointerException: region.texture");
        self.shader.set_uniformf2("u_texsize", tex.width() as f32, tex.height() as f32);
    }
}

/// `Shaders.BlockBuildShader`
pub struct BlockBuildShader {
    pub shader: Shader,
    pub progress: Cell<f32>,
    /// Alpha changes the opacity of *everything*, while the provided batch color only changes the outline
    pub alpha: Cell<f32>,
    pub region: RefCell<TextureRegion>,
    pub time: Cell<f32>,
}

impl BlockBuildShader {
    pub fn new() -> BlockBuildShader {
        BlockBuildShader {
            shader: LoadShader::new("blockbuild", "default").shader,
            progress: Cell::new(0.0),
            alpha: Cell::new(1.0),
            region: RefCell::new(TextureRegion::default()),
            time: Cell::new(0.0),
        }
    }
}

impl_shader!(BlockBuildShader);

impl ShaderImpl for BlockBuildShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        self.shader.set_uniformf("u_progress", self.progress.get());
        self.shader.set_uniformf("u_time", self.time.get());
        self.shader.set_uniformf("u_alpha", self.alpha.get());

        let region = self.region.borrow();
        match &region.texture {
            None => {
                self.shader.set_uniformf2("u_uv", 0.0, 0.0);
                self.shader.set_uniformf2("u_uv2", 1.0, 1.0);
                self.shader.set_uniformf2("u_texsize", 1.0, 1.0);
            }
            Some(tex) => {
                self.shader.set_uniformf2("u_uv", region.u, region.v);
                self.shader.set_uniformf2("u_uv2", region.u2, region.v2);
                self.shader.set_uniformf2("u_texsize", tex.width() as f32, tex.height() as f32);
            }
        }
    }
}

/// `Shaders.ShieldShader`
pub struct ShieldShader {
    pub shader: Shader,
}

impl ShieldShader {
    pub fn new() -> ShieldShader {
        ShieldShader { shader: LoadShader::new("shield", "screenspace").shader }
    }
}

impl_shader!(ShieldShader);

fn camera_uniforms(shader: &Shader) {
    shader.set_uniformf("u_dp", Scl::scl(1.0));
    shader.set_uniformf("u_time", Time::get().time / Scl::scl(1.0));
    let cam = Core::camera();
    shader.set_uniformf2("u_offset", cam.position.x - cam.width / 2.0, cam.position.y - cam.height / 2.0);
    shader.set_uniformf2("u_texsize", cam.width, cam.height);
    shader.set_uniformf2("u_invsize", 1.0 / cam.width, 1.0 / cam.height);
}

impl ShaderImpl for ShieldShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        camera_uniforms(&self.shader);
    }
}

/// `Shaders.BuildBeamShader`
pub struct BuildBeamShader {
    pub shader: Shader,
}

impl BuildBeamShader {
    pub fn new() -> BuildBeamShader {
        BuildBeamShader { shader: LoadShader::new("buildbeam", "screenspace").shader }
    }
}

impl_shader!(BuildBeamShader);

impl ShaderImpl for BuildBeamShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        camera_uniforms(&self.shader);
    }
}

/// `Shaders.SurfaceShader`
pub struct SurfaceShader {
    pub shader: Shader,
    texture_name: &'static str,
    noise_tex: RefCell<Option<Rc<Texture>>>,
}

impl SurfaceShader {
    /// `SurfaceShader(String frag)`
    pub fn new(frag: &str) -> SurfaceShader {
        Self::with_texture(frag, "noise")
    }

    /// `SurfaceShader(String frag)` of a subclass that overrides `textureName()`
    pub fn with_texture(frag: &str, texture_name: &'static str) -> SurfaceShader {
        let s = SurfaceShader {
            shader: Shader::new_files(&Shaders::get_shader_fi("screenspace.vert"), &Shaders::get_shader_fi(&format!("{frag}.frag"))),
            texture_name,
            noise_tex: RefCell::new(None),
        };
        s.load_noise();
        s
    }

    /// `loadNoise()`
    pub fn load_noise(&self) {
        let desc = Core::assets().load(&format!("sprites/{}.png", self.texture_name), arc_core::assets::asset_descriptor::AssetType::of::<Texture>());
        desc.borrow_mut().loaded = Rc::new(|t| {
            if let Ok(t) = t.clone().downcast::<Texture>() {
                t.set_filter(TextureFilter::linear);
                t.set_wrap(TextureWrap::repeat);
            }
        });
    }

    /// `textureName()`
    pub fn texture_name(&self) -> &'static str {
        self.texture_name
    }
}

impl_shader!(SurfaceShader);

impl ShaderImpl for SurfaceShader {
    fn shader(&self) -> &Shader {
        &self.shader
    }

    fn apply(&self) {
        let cam = Core::camera();
        self.shader.set_uniformf2("u_campos", cam.position.x - cam.width / 2.0, cam.position.y - cam.height / 2.0);
        self.shader.set_uniformf2("u_resolution", cam.width, cam.height);
        self.shader.set_uniformf("u_time", Time::get().time);

        if self.shader.has_uniform("u_noise") {
            if self.noise_tex.borrow().is_none() {
                *self.noise_tex.borrow_mut() = Some(Core::assets().get_typed::<Texture>(&format!("sprites/{}.png", self.texture_name)));
            }

            self.noise_tex.borrow().as_ref().unwrap().bind_unit(1);
            Vars::renderer().effect_buffer.borrow().get_texture().bind_unit(0);

            self.shader.set_uniformi("u_noise", 1);
        }
    }
}

/// `Shaders.SpaceShader` (seed: 8kmfuix03fw)
pub struct SpaceShader {
    pub surface: SurfaceShader,
    texture: Rc<RefCell<Option<Rc<Texture>>>>,
}

impl SpaceShader {
    pub fn new(frag: &str) -> SpaceShader {
        let surface = SurfaceShader::new(frag);
        let texture: Rc<RefCell<Option<Rc<Texture>>>> = Rc::new(RefCell::new(None));

        let params = arc_core::assets::loaders::texture_loader::TextureParameter {
            mag_filter: TextureFilter::linear,
            min_filter: TextureFilter::mipMapLinearLinear,
            wrap_u: TextureWrap::mirroredRepeat,
            wrap_v: TextureWrap::mirroredRepeat,
            gen_mip_maps: true,
            ..Default::default()
        };
        let desc = Core::assets().load_params("sprites/space.png", arc_core::assets::asset_descriptor::AssetType::of::<Texture>(), Some(Rc::new(params)));
        let slot = texture.clone();
        desc.borrow_mut().loaded = Rc::new(move |t| {
            if let Ok(t) = t.clone().downcast::<Texture>() {
                *slot.borrow_mut() = Some(t);
            }
        });
        SpaceShader { surface, texture }
    }
}

impl std::ops::Deref for SpaceShader {
    type Target = Shader;

    fn deref(&self) -> &Shader {
        &self.surface.shader
    }
}

impl ShaderImpl for SpaceShader {
    fn shader(&self) -> &Shader {
        &self.surface.shader
    }

    fn apply(&self) {
        let s = &self.surface.shader;
        let cam = Core::camera();
        s.set_uniformf2("u_campos", cam.position.x, cam.position.y);
        s.set_uniformf2("u_ccampos", cam.position.x, cam.position.y);
        s.set_uniformf2("u_resolution", Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
        s.set_uniformf("u_time", Time::get().time);

        self.texture.borrow().as_ref().expect("NullPointerException: texture").bind_unit(1);
        Vars::renderer().effect_buffer.borrow().get_texture().bind_unit(0);

        s.set_uniformi("u_stars", 1);
    }
}
