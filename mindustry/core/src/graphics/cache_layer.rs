// port of: Mindustry-160.8/core/src/mindustry/graphics/CacheLayer.java

// On a headless server `Shaders.*` are null: the layers get no shader.

//! Port notes: cache layers are static objects (`&'static dyn CacheLayerT`, leaked like content), compared by
//! identity.

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::batch::ShaderRef;
use arc_core::math::mathf::Mathf;
use arc_core::rt::global::Global;

/// The overridable methods of a cache layer.
pub trait CacheLayerT {
    fn layer(&self) -> &CacheLayer;
    /// Called before the cache layer begins rendering. Begin FBOs here.
    fn begin(&self) {}
    /// Called after the cache layer ends rendering. Blit FBOs here.
    fn end(&self) {}
    fn as_any(&self) -> &dyn std::any::Any;
}

/// `CacheLayer`
#[derive(Default)]
pub struct CacheLayer {
    pub id: Cell<i32>,
    pub liquid: Cell<bool>,
}

impl CacheLayerT for CacheLayer {
    fn layer(&self) -> &CacheLayer {
        self
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl std::ops::Deref for dyn CacheLayerT {
    type Target = CacheLayer;
    fn deref(&self) -> &CacheLayer {
        self.layer()
    }
}

/// `ShaderLayer`
pub struct ShaderLayer {
    pub cache_layer: CacheLayer,
    pub shader: RefCell<Option<ShaderRef>>,
}

impl ShaderLayer {
    /// `ShaderLayer(Shader shader)`
    pub fn new(shader: Option<ShaderRef>) -> ShaderLayer {
        Self::new_liquid(shader, true)
    }

    /// `ShaderLayer(@Nullable Shader shader, boolean liquid)`
    pub fn new_liquid(shader: Option<ShaderRef>, liquid: bool) -> ShaderLayer {
        let this = ShaderLayer { cache_layer: CacheLayer::default(), shader: RefCell::new(None) };
        this.cache_layer.liquid.set(liquid);
        *this.shader.borrow_mut() = shader;
        this
    }
}

impl CacheLayerT for ShaderLayer {
    fn layer(&self) -> &CacheLayer {
        &self.cache_layer
    }
    fn begin(&self) {
        let Some(renderer) = crate::vars::Vars::renderer_opt() else { return };
        if !renderer.animate_water.get() {
            return;
        }

        renderer.effect_buffer.borrow_mut().begin_clear(&Color::clear);
        renderer.blocks.floor.begin_draw();
    }
    fn end(&self) {
        let Some(renderer) = crate::vars::Vars::renderer_opt() else { return };
        if !renderer.animate_water.get() {
            return;
        }

        renderer.effect_buffer.borrow_mut().end();
        renderer.effect_buffer.borrow().blit(&**self.shader.borrow().as_ref().expect("NullPointerException: shader"));
        renderer.blocks.floor.begin_draw();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[derive(Default)]
struct Statics {
    water: Option<&'static dyn CacheLayerT>,
    mud: Option<&'static dyn CacheLayerT>,
    cryofluid: Option<&'static dyn CacheLayerT>,
    tar: Option<&'static dyn CacheLayerT>,
    slag: Option<&'static dyn CacheLayerT>,
    arkycite: Option<&'static dyn CacheLayerT>,
    space: Option<&'static dyn CacheLayerT>,
    normal: Option<&'static dyn CacheLayerT>,
    walls: Option<&'static dyn CacheLayerT>,
    all: Vec<&'static dyn CacheLayerT>,
}

static STATICS: Global<Statics> = Global::lazy(Statics::default);

macro_rules! layer_statics {
    ($($name:ident $opt:ident),*) => {
        impl CacheLayer {
            $(
                pub fn $name() -> &'static dyn CacheLayerT {
                    STATICS.get().$name.unwrap_or_else(|| panic!("NullPointerException: CacheLayer.{} is null", stringify!($name)))
                }
                pub fn $opt() -> Option<&'static dyn CacheLayerT> {
                    STATICS.get().$name
                }
            )*
        }
    };
}

layer_statics!(water water_opt, mud mud_opt, cryofluid cryofluid_opt, tar tar_opt, slag slag_opt, arkycite arkycite_opt,
    space space_opt, normal normal_opt, walls walls_opt);

fn leak(l: impl CacheLayerT + 'static) -> &'static dyn CacheLayerT {
    Box::leak(Box::new(l))
}

impl CacheLayer {
    /// `CacheLayer.class.getField(name)`: a built-in layer by its field name.
    pub fn by_name(name: &str) -> Option<&'static dyn CacheLayerT> {
        Some(match name {
            "water" => Self::water(),
            "mud" => Self::mud(),
            "cryofluid" => Self::cryofluid(),
            "tar" => Self::tar(),
            "slag" => Self::slag(),
            "arkycite" => Self::arkycite(),
            "space" => Self::space(),
            "normal" => Self::normal(),
            "walls" => Self::walls(),
            _ => return None,
        })
    }

    /// `all`
    pub fn all() -> &'static Vec<&'static dyn CacheLayerT> {
        &STATICS.get().all
    }

    /// Registers cache layers that will render before the 'normal' layer.
    pub fn add(layers: &[&'static dyn CacheLayerT]) {
        for layer in layers {
            // 7 = 'normal' index
            Self::add_at(7, *layer);
        }
    }

    /// Register CacheLayers at the end of the array. This will render over "normal" tiles. This is likely not the
    /// method you want to use.
    pub fn add_last(layers: &[&'static dyn CacheLayerT]) {
        let all = &mut STATICS.get().all;
        all.extend_from_slice(layers);
        for (i, l) in all.iter().enumerate() {
            l.id.set(i as i32);
        }
    }

    /// Adds a cache layer at a certain position. All layers >= this index are shifted upwards.
    /// `add(int index, CacheLayer layer)`
    pub fn add_at(index: i32, layer: &'static dyn CacheLayerT) {
        let all = &mut STATICS.get().all;
        let index = Mathf::clamp_int(index, 0, all.len() as i32 - 1);
        all.insert(index as usize, layer);
        for (i, l) in all.iter().enumerate() {
            l.id.set(i as i32);
        }
    }

    /// Loads default cache layers.
    pub fn init() {
        use crate::graphics::shaders::Shaders;
        let s = STATICS.get();
        let loaded = Shaders::loaded();
        s.water = Some(leak(ShaderLayer::new(loaded.then(|| Shaders::water() as ShaderRef))));
        s.mud = Some(leak(ShaderLayer::new(loaded.then(|| Shaders::mud() as ShaderRef))));
        s.tar = Some(leak(ShaderLayer::new(loaded.then(|| Shaders::tar() as ShaderRef))));
        s.slag = Some(leak(ShaderLayer::new(loaded.then(|| Shaders::slag() as ShaderRef))));
        s.arkycite = Some(leak(ShaderLayer::new(loaded.then(|| Shaders::arkycite() as ShaderRef))));
        s.cryofluid = Some(leak(ShaderLayer::new(loaded.then(|| Shaders::cryofluid() as ShaderRef))));
        s.space = Some(leak(ShaderLayer::new_liquid(loaded.then(|| Shaders::space() as ShaderRef), false)));
        s.normal = Some(leak(CacheLayer::default()));
        s.walls = Some(leak(CacheLayer::default()));
        let list = [s.water, s.mud, s.tar, s.slag, s.arkycite, s.cryofluid, s.space, s.normal, s.walls].map(Option::unwrap);
        Self::add_last(&list);
    }

    /// Identity comparison (`==` on layers).
    pub fn same(a: &dyn CacheLayerT, b: &dyn CacheLayerT) -> bool {
        std::ptr::addr_eq(a as *const dyn CacheLayerT, b as *const dyn CacheLayerT)
    }
}
