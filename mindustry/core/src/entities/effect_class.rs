// port of: Mindustry-160.8/core/src/mindustry/entities/Effect.java

//! Port notes: effects are leaked (`&'static dyn EffectT`, the outer object so subclasses keep their class table
//! [`EffectVt`]); the constructor registers them in `Effect.all` and stores the outer object (`this()`). `data` is a
//! Java `Object`: [`AnyObj`]. An entity is stored by [`entity_data`], a content by [`content_data`], and read back with
//! `EffectContainer.data_*()`.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::g2d::draw::Draw;
use arc_core::core::Core;
use arc_core::util::time::Time;
use arc_core::graphics::color::Color;
use arc_core::math::mathf::Mathf;
use crate::vars::Vars;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::scaled::Scaled;
use arc_core::rt::global::Global;
use arc_core::rt::java::AnyObj;

use crate::graphics::layer::Layer;

/// `Cons<EffectContainer>`
pub type EffectRenderer = Rc<dyn Fn(&mut EffectContainer)>;

/// The methods subclasses override.
pub struct EffectVt {
    pub class_name: &'static str,
    pub init: fn(&dyn EffectT),
    pub render: fn(&dyn EffectT, &mut EffectContainer),
    /// `create(float x, float y, float rotation, Color color, Object data)`
    pub create: fn(&dyn EffectT, f32, f32, f32, Color, Option<AnyObj>),
}

/// An `Effect` of any class.
pub trait EffectT: Any {
    fn effect(&self) -> &Effect;
    fn vt(&self) -> &'static EffectVt;
    fn as_any(&self) -> &dyn Any;
    fn as_dyn(&self) -> &dyn EffectT;
    fn super_(&self) -> Option<&dyn EffectT>;
}

impl dyn EffectT {
    /// The `T` part of this object, walking the embedded superclass parts.
    pub fn find_class<T: Any>(&self) -> Option<&T> {
        let mut cur: &dyn EffectT = self;
        loop {
            if let Some(t) = cur.as_any().downcast_ref::<T>() {
                return Some(t);
            }
            cur = cur.super_()?;
        }
    }

    pub fn init(&self) {
        (self.vt().init)(self)
    }

    /// `create(float x, float y, float rotation, Color color, Object data)`
    pub fn create(&self, x: f32, y: f32, rotation: f32, color: Color, data: Option<AnyObj>) {
        (self.vt().create)(self, x, y, rotation, color, data)
    }

    /// `render(EffectContainer e)`
    pub fn render_container(&self, e: &mut EffectContainer) {
        (self.vt().render)(self, e)
    }

    /// `render(int id, Color color, float life, float lifetime, float rotation, float x, float y, Object data)`
    #[allow(clippy::too_many_arguments)]
    pub fn render(&self, id: i32, color: Color, life: f32, lifetime: f32, rotation: f32, x: f32, y: f32, data: Option<AnyObj>) -> f32 {
        let mut container = CONTAINER.get().take().unwrap_or_default();
        container.set(id, color, life, lifetime, rotation, x, y, data);
        Draw::z(self.effect().layer.get());
        Draw::reset();
        self.render_container(&mut container);
        Draw::reset();
        let lifetime = container.lifetime;
        *CONTAINER.get() = Some(container);
        lifetime
    }
}

impl std::ops::Deref for dyn EffectT {
    type Target = Effect;

    fn deref(&self) -> &Effect {
        self.effect()
    }
}

/// Implements [`EffectT`] for a class embedding its superclass in `$field` (`self` for `Effect`).
#[macro_export]
macro_rules! impl_effect {
    ($ty:ty, $field:ident, $vt:expr) => {
        impl $crate::entities::effect_class::EffectT for $ty {
            fn effect(&self) -> &$crate::entities::effect_class::Effect {
                $crate::entities::effect_class::EffectT::effect(&self.$field)
            }

            fn vt(&self) -> &'static $crate::entities::effect_class::EffectVt {
                &$vt
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn as_dyn(&self) -> &dyn $crate::entities::effect_class::EffectT {
                self
            }

            fn super_(&self) -> Option<&dyn $crate::entities::effect_class::EffectT> {
                Some(&self.$field)
            }
        }
    };
}

/// `Effect.container`: the shared container of `render(...)` (taken while rendering, so an effect rendering another
/// one gets a fresh container instead of a re-entrant borrow).
static CONTAINER: Global<Option<EffectContainer>> = Global::lazy(|| Some(EffectContainer::default()));

static ALL: Global<Vec<&'static dyn EffectT>> = Global::lazy(Vec::new);

/// Leaks a new effect object (its constructor then calls [`Effect::init_part`]).
pub fn leak<T: EffectT>(e: T) -> &'static T {
    Box::leak(Box::new(e))
}

pub struct Effect {
    initialized: Cell<bool>,
    pub id: i32,
    pub renderer: RefCell<EffectRenderer>,
    pub lifetime: Cell<f32>,
    /// Clip size.
    pub clip: Cell<f32>,
    /// Time delay before the effect starts
    pub start_delay: Cell<f32>,
    /// Amount added to rotation
    pub base_rotation: Cell<f32>,
    /// If true, parent unit is data are followed.
    pub follow_parent: Cell<bool>,
    /// If this and followParent are true, the effect will offset and rotate with the parent's rotation.
    pub rot_with_parent: Cell<bool>,
    pub layer: Cell<f32>,
    pub layer_duration: Cell<f32>,
    self_ref: Cell<Option<&'static dyn EffectT>>,
}

impl EffectT for Effect {
    fn effect(&self) -> &Effect {
        self
    }

    fn vt(&self) -> &'static EffectVt {
        &Effect::VT
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_dyn(&self) -> &dyn EffectT {
        self
    }

    fn super_(&self) -> Option<&dyn EffectT> {
        None
    }
}

impl Effect {
    /// `at(Position pos)`
    pub fn at_pos(&self, pos: &dyn arc_core::math::geom::position::Position) {
        self.create(pos.get_x(), pos.get_y(), 0.0, Color::white, None);
    }

    /// `at(Position pos, boolean parentize)`
    pub fn at_entity(&self, pos: &Rc<dyn crate::gen_::Entityc>, parentize: bool) {
        let Some(p) = pos.rc_posc() else { return };
        self.create(p.x(), p.y(), 0.0, Color::white, if parentize { Some(entity_data(pos.clone())) } else { None });
    }

    /// `at(Position pos, float rotation)`
    pub fn at_pos_rot(&self, pos: &dyn arc_core::math::geom::position::Position, rotation: f32) {
        self.create(pos.get_x(), pos.get_y(), rotation, Color::white, None);
    }

    /// `at(float x, float y)`
    pub fn at(&self, x: f32, y: f32) {
        self.create(x, y, 0.0, Color::white, None);
    }

    /// `at(float x, float y, float rotation)`
    pub fn at_rot(&self, x: f32, y: f32, rotation: f32) {
        self.create(x, y, rotation, Color::white, None);
    }

    /// `at(float x, float y, float rotation, Color color)`
    pub fn at_rot_color(&self, x: f32, y: f32, rotation: f32, color: Color) {
        self.create(x, y, rotation, color, None);
    }

    /// `at(float x, float y, Color color)`
    pub fn at_color(&self, x: f32, y: f32, color: Color) {
        self.create(x, y, 0.0, color, None);
    }

    /// `at(float x, float y, float rotation, Color color, Object data)`
    pub fn at_full(&self, x: f32, y: f32, rotation: f32, color: Color, data: Option<AnyObj>) {
        self.create(x, y, rotation, color, data);
    }

    /// `at(float x, float y, float rotation, Object data)`
    pub fn at_rot_data(&self, x: f32, y: f32, rotation: f32, data: Option<AnyObj>) {
        self.create(x, y, rotation, Color::white, data);
    }

    /// `shouldCreate()`
    pub fn should_create(&self) -> bool {
        !crate::vars::Vars::headless() && !std::ptr::eq(self, crate::content::fx::Fx::none()) && crate::vars::Vars::renderer_opt().is_some_and(|r| r.enable_effects.get())
    }

    /// `create(float x, float y, float rotation, Color color, Object data)` (virtual: through the outer object)
    pub fn create(&self, x: f32, y: f32, rotation: f32, color: Color, data: Option<AnyObj>) {
        self.this().create(x, y, rotation, color, data)
    }

    fn create_base(this: &dyn EffectT, x: f32, y: f32, rotation: f32, color: Color, data: Option<AnyObj>) {
        let me = this.effect();
        if std::env::var_os("MINDUSTRY_TRACE_FX").is_some() {
            eprintln!("[fx] tick={} id={} lifetime={} clip={} at=({x:.2},{y:.2})", crate::vars::Vars::state().tick, me.id, me.lifetime.get(), me.clip.get());
        }
        if !me.should_create() {
            return;
        }

        let mut r1 = arc_core::math::geom::rect::Rect::default();
        let mut r2 = arc_core::math::geom::rect::Rect::default();
        if Core::camera().bounds(&mut r1).overlaps(r2.set_centered(x, y, me.clip.get())) {
            if !me.initialized.get() {
                me.initialized.set(true);
                this.init();
            }

            if me.start_delay.get() <= 0.0 {
                me.add(x, y, rotation, color, data);
            } else {
                let this = me.this();
                Time::run(me.start_delay.get(), move || this.effect().add(x, y, rotation, color, data.clone()));
            }
        }
    }

    /// `add(float x, float y, float rotation, Color color, Object data)`
    pub fn add(&self, x: f32, y: f32, rotation: f32, color: Color, data: Option<AnyObj>) {
        use crate::gen_::{Childc, EffectStatec, Posc, Rotc, Timedc};
        let entity = crate::gen_::EffectState::create();
        entity.set_effect(Some(self.this()));
        entity.set_rotation(self.base_rotation.get() + rotation);
        entity.set_data(data.clone());
        entity.set_lifetime(self.lifetime.get());
        entity.set_x(x);
        entity.set_y(y);
        *entity.color() = color;
        if self.follow_parent.get() {
            if let Some(p) = data.as_ref().and_then(entity_of).and_then(|e| e.rc_posc()) {
                entity.set_parent(Some(p));
                entity.set_rot_with_parent(self.rot_with_parent.get());
            }
        }
        crate::gen_::Entityc::add(&*entity);
    }

    pub const VT: EffectVt = EffectVt { class_name: "mindustry.entities.Effect", init: |_| {}, render: Self::render_base, create: Self::create_base };

    const SHAKE_FALLOFF: f32 = 10000.0;

    /// `all`
    pub fn all() -> &'static Vec<&'static dyn EffectT> {
        ALL.get()
    }

    /// The fields (`Effect()` for custom implementations: the id is assigned by [`Effect::init_part`]).
    pub fn new_part() -> Effect {
        Effect {
            initialized: Cell::new(false),
            id: ALL.get().len() as i32,
            renderer: RefCell::new(Rc::new(|_| {})),
            lifetime: Cell::new(50.0),
            clip: Cell::new(0.0),
            start_delay: Cell::new(0.0),
            base_rotation: Cell::new(0.0),
            follow_parent: Cell::new(true),
            rot_with_parent: Cell::new(false),
            layer: Cell::new(Layer::effect),
            layer_duration: Cell::new(0.0),
            self_ref: Cell::new(None),
        }
    }

    /// The constructor body: `all.add(this)`.
    pub fn init_part(this: &'static dyn EffectT) {
        this.effect().self_ref.set(Some(this));
        ALL.get().push(this);
    }

    /// `Effect(float life, float clipsize, Cons<EffectContainer> renderer)`
    pub fn new_clip(life: f32, clipsize: f32, renderer: impl Fn(&mut EffectContainer) + 'static) -> &'static Effect {
        let effect: &'static Effect = Box::leak(Box::new(Effect::new_part()));
        effect.lifetime.set(life);
        *effect.renderer.borrow_mut() = Rc::new(renderer);
        effect.clip.set(clipsize);
        Effect::init_part(effect);
        effect
    }

    /// `Effect(float life, Cons<EffectContainer> renderer)`
    pub fn new(life: f32, renderer: impl Fn(&mut EffectContainer) + 'static) -> &'static Effect {
        Self::new_clip(life, 50.0, renderer)
    }

    /// `Effect()` (for custom implementations)
    pub fn new_empty() -> &'static Effect {
        let effect: &'static Effect = Box::leak(Box::new(Effect::new_part()));
        Effect::init_part(effect);
        effect
    }

    /// This effect as the outer object.
    pub fn this(&self) -> &'static dyn EffectT {
        self.self_ref.get().unwrap_or_else(|| panic!("effect used before its constructor ran"))
    }

    pub fn start_delay(&self, d: f32) -> &Self {
        self.start_delay.set(d);
        self
    }

    /// `followParent(boolean follow)`
    pub fn follow_parent(&self, follow: bool) -> &Self {
        self.follow_parent.set(follow);
        self
    }

    /// `rotWithParent(boolean follow)`
    pub fn rot_with_parent(&self, follow: bool) -> &Self {
        self.rot_with_parent.set(follow);
        self
    }

    /// `layer(float l)`
    pub fn layer(&self, l: f32) -> &Self {
        self.layer.set(l);
        self
    }

    /// `baseRotation(float d)`
    pub fn base_rotation(&self, d: f32) -> &Self {
        self.base_rotation.set(d);
        self
    }

    /// `layer(float l, float duration)`
    pub fn layer_duration(&self, l: f32, duration: f32) -> &Self {
        self.layer.set(l);
        self.layer_duration.set(duration);
        self
    }

    /// Whether `init()` already ran (set by `create`).
    pub fn initialized(&self) -> bool {
        self.initialized.get()
    }

    fn render_base(this: &dyn EffectT, e: &mut EffectContainer) {
        let renderer = this.effect().renderer.borrow().clone();
        renderer(e);
    }

    pub fn get(id: i32) -> Option<&'static dyn EffectT> {
        let all = ALL.get();
        if id >= all.len() as i32 || id < 0 { None } else { Some(all[id as usize]) }
    }

    /// `shakeFalloff`
    pub fn shake_falloff() -> f32 {
        Self::SHAKE_FALLOFF
    }

    /// `shake(float intensity, float duration)` (private)
    fn shake_global(intensity: f32, duration: f32) {
        if let Some(renderer) = Vars::renderer_opt().filter(|_| !Vars::headless()) {
            renderer.shake(intensity, duration);
        }
    }

    /// `floorDust(float x, float y, float size)`
    pub fn floor_dust(x: f32, y: f32, size: f32) {
        if let Some(tile) = Vars::world().tile_world(x, y) {
            let color = tile.get_floor_color();
            crate::content::fx::Fx::unit_land().at_full(x, y, size, color, None);
        }
    }

    /// `floorDustAngle(Effect effect, float x, float y, float angle)`
    pub fn floor_dust_angle(effect: &dyn EffectT, x: f32, y: f32, angle: f32) {
        if let Some(tile) = Vars::world().tile_world(x, y) {
            let color = tile.get_floor_color();
            effect.at_full(x, y, angle, color, None);
        }
    }

    /// `shockwaveDust(float x, float y, float rad)`
    pub fn shockwave_dust(x: f32, y: f32, rad: f32) {
        Self::shockwave_dust_density(x, y, rad, 1.0);
    }

    /// `shockwaveDust(float x, float y, float rad, float density)`
    pub fn shockwave_dust_density(x: f32, y: f32, rad: f32, density: f32) {
        let spacing = 12.0;
        let waves = std::cmp::max(1, Mathf::ceil(rad / spacing));
        for i in 0..waves {
            let fi = i;
            Time::run(i as f32 * 3.5, move || {
                let radius = 1.0 + spacing * fi as f32;
                let rays = Mathf::ceil(radius * std::f32::consts::PI * 2.0 / 6.0 * density);
                for r in 0..rays {
                    if Mathf::chance((0.7 - fi as f32 * 0.02) as f64) {
                        let angle = r as f32 * 360.0 / rays as f32;
                        let ox = arc_core::math::angles::Angles::trnsx(angle, radius);
                        let oy = arc_core::math::angles::Angles::trnsy(angle, radius);
                        if let Some(t) = Vars::world().tile_world(x + ox, y + oy) {
                            // (the angle is drawn before the color)
                            let angle = angle + Mathf::range(30.0);
                            let mut c = t.get_floor_color();
                            c.mul_f(1.7 + Mathf::range(0.15));
                            crate::content::fx::Fx::pod_land_dust().at_full(t.worldx(), t.worldy(), angle, c, None);
                        }
                    }
                }
            });
        }
    }

    /// `decal(TextureRegion region, float x, float y, float rotation)`
    pub fn decal(region: &arc_core::graphics::g2d::texture_region::TextureRegion, x: f32, y: f32, rotation: f32) {
        Self::decal_full(region, x, y, rotation, 3600.0, &crate::graphics::pal::Pal::rubble);
    }

    /// `decal(TextureRegion region, float x, float y, float rotation, float lifetime, Color color)`
    pub fn decal_full(region: &arc_core::graphics::g2d::texture_region::TextureRegion, x: f32, y: f32, rotation: f32, lifetime: f32, color: &arc_core::graphics::color::Color) {
        if Vars::headless() || !Core::atlas().is_found(region) {
            return;
        }

        let tile = Vars::world().tile_world(x, y);
        if tile.is_none_or(|t| !crate::world::blocks::environment::floor::Floor::of_block(t.floor()).has_surface()) {
            return;
        }

        let decal = crate::gen_::Decal::create();
        crate::gen_::Posc::set(&*decal, x, y);
        crate::gen_::Rotc::set_rotation(&*decal, rotation);
        crate::gen_::Timedc::set_lifetime(&*decal, lifetime);
        *crate::gen_::Decalc::color(&*decal) = *color;
        *crate::gen_::Decalc::region(&*decal) = Some(region.clone());
        crate::gen_::Entityc::add(&*decal);
    }

    /// `scorch(float x, float y, int size)`
    pub fn scorch(x: f32, y: f32, size: i32) {
        if Vars::headless() {
            return;
        }

        let size = Mathf::clamp_int(size, 0, 9);

        let region = Core::atlas().find(&format!("scorch-{}-{}", size, Mathf::random_int(2)));
        Self::decal_full(&region, x, y, Mathf::random_int(4) as f32 * 90.0, 3600.0, &crate::graphics::pal::Pal::rubble);
    }

    /// `rubble(float x, float y, int blockSize)`
    pub fn rubble(x: f32, y: f32, block_size: i32) {
        if Vars::headless() {
            return;
        }

        let suffix = if Core::atlas().has(&format!("rubble-{}-1", block_size)) { Mathf::random_int_range(0, 1).to_string() } else { "0".to_string() };
        let region = Core::atlas().find(&format!("rubble-{}-{}", block_size, suffix));
        Self::decal_full(&region, x, y, Mathf::random_int(4) as f32 * 90.0, 3600.0, &crate::graphics::pal::Pal::rubble);
    }

    /// `shake(float intensity, float duration, float x, float y)`
    pub fn shake_xy(intensity: f32, duration: f32, x: f32, y: f32) {
        if !Core::has_camera() {
            return;
        }

        let mut distance = Core::camera().position.dst_xy(x, y);
        if distance < 1.0 {
            distance = 1.0;
        }

        Self::shake_global(Mathf::clamp(1.0 / (distance * distance / Self::SHAKE_FALLOFF), 0.0, 1.0) * intensity, duration);
    }

    /// `shake(float intensity, float duration, Position loc)`
    pub fn shake(intensity: f32, duration: f32, loc: &dyn arc_core::math::geom::position::Position) {
        Self::shake_xy(intensity, duration, loc.get_x(), loc.get_y());
    }
}

#[derive(Default)]
pub struct EffectContainer {
    pub x: f32,
    pub y: f32,
    pub time: f32,
    pub lifetime: f32,
    pub rotation: f32,
    pub color: Color,
    pub id: i32,
    pub data: Option<AnyObj>,
    /// A separate object (renderers read the outer container while filling the inner one).
    inner_container: RefCell<Option<Box<EffectContainer>>>,
}

impl EffectContainer {
    #[allow(clippy::too_many_arguments)]
    pub fn set(&mut self, id: i32, color: Color, life: f32, lifetime: f32, rotation: f32, x: f32, y: f32, data: Option<AnyObj>) {
        self.x = x;
        self.y = y;
        self.color = color;
        self.time = life;
        self.lifetime = lifetime;
        self.id = id;
        self.rotation = rotation;
        self.data = data;
    }

    /// `data()`: the data as `T` (`None` when it is null or another type; Java would throw on the cast).
    pub fn data<T: Any>(&self) -> Option<&T> {
        let data = self.data.as_ref()?;
        let found = data.downcast_ref::<T>();
        if found.is_none() {
            self.wrong_data(std::any::type_name::<T>());
        }
        found
    }

    /// `data instanceof Position p`: a vector, an entity or a tile.
    pub fn data_position(&self) -> Option<Vec2> {
        let data = self.data.as_ref()?;
        if let Some(v) = data.downcast_ref::<Vec2>() {
            return Some(*v);
        }
        if let Some(p) = self.data_entity().and_then(|e| e.rc_posc()) {
            return Some(Vec2::new(p.x(), p.y()));
        }
        let tile = data.downcast_ref::<Rc<crate::world::tile::Tile>>();
        if tile.is_none() {
            self.wrong_data("a position");
        }
        tile.map(|t| Vec2::new(t.drawx(), t.drawy()))
    }

    /// Tells the scripted comparisons (`ui_tour`) that an effect got data that its renderer does not know: it would not be drawn.
    fn wrong_data(&self, wanted: &str) {
        thread_local! {
            static SEEN: RefCell<std::collections::BTreeSet<String>> = const { RefCell::new(std::collections::BTreeSet::new()) };
        }
        if cfg!(debug_assertions) && SEEN.with(|s| s.borrow_mut().insert(wanted.to_string())) {
            crate::ui_tour::event(format!("effect data is not {wanted}"));
        }
    }

    /// `data instanceof Entityc e`
    pub fn data_entity(&self) -> Option<Rc<dyn crate::gen_::Entityc>> {
        self.data.as_ref().and_then(entity_of)
    }

    /// `data instanceof Unit u`
    pub fn data_unit(&self) -> Option<Rc<dyn crate::gen_::Unitc>> {
        self.data_entity().and_then(|e| e.rc_unitc())
    }

    pub fn inner(&self) -> std::cell::RefMut<'_, EffectContainer> {
        std::cell::RefMut::map(self.inner_container.borrow_mut(), |c| &mut **c.get_or_insert_with(Default::default))
    }

    pub fn scaled(&self, lifetime: f32, cons: impl FnOnce(&mut EffectContainer)) {
        let mut inner = self.inner_container.borrow_mut().take().unwrap_or_default();
        if self.time <= lifetime {
            inner.set(self.id, self.color, self.time, lifetime, self.rotation, self.x, self.y, self.data.clone());
            cons(&mut inner);
        }
        *self.inner_container.borrow_mut() = Some(inner);
    }
}

impl Scaled for EffectContainer {
    fn fin(&self) -> f32 {
        self.time / self.lifetime
    }
}

/// An entity as effect data (`Object data` holding an entity): `Rc<Rc<dyn Entityc>>` in an [`AnyObj`].
pub fn entity_data(entity: Rc<dyn crate::gen_::Entityc>) -> AnyObj {
    Rc::new(entity)
}

/// The entity that an effect holds as its data, whatever the interface it was stored with.
pub fn entity_of(data: &AnyObj) -> Option<Rc<dyn crate::gen_::Entityc>> {
    use crate::gen_::{Buildingc, Entityc, Posc, Unitc};
    if let Some(e) = data.downcast_ref::<Rc<dyn Entityc>>() {
        Some(e.clone())
    } else if let Some(u) = data.downcast_ref::<Rc<dyn Unitc>>() {
        u.rc_entityc()
    } else if let Some(b) = data.downcast_ref::<Rc<dyn Buildingc>>() {
        b.rc_entityc()
    } else {
        data.downcast_ref::<Rc<dyn Posc>>().and_then(|p| p.rc_entityc())
    }
}

/// A content as effect data: the renderers test its class (`e.data instanceof Block block`).
pub fn content_data(content: &'static dyn crate::ctype::content::ContentT) -> AnyObj {
    use crate::ctype::content::ContentExt;
    use crate::ctype::content_type::ContentType;
    match content.get_content_type() {
        ContentType::block => Rc::new(crate::world::block::Block::of(content).this()),
        ContentType::unit => Rc::new(crate::type_::unit_type::UnitType::of(content).this()),
        ContentType::item => Rc::new(content.find_class::<crate::type_::item::Item>().expect("ClassCastException")),
        _ => Rc::new(content),
    }
}
