// port of: Mindustry-160.8/core/src/mindustry/entities/part/DrawPart.java

//! Port notes: parts are configuration objects of unit types, weapons, bullets and turrets (leaked,
//! `&'static dyn DrawPartT`; every class derives `Clone`). `draw`, `load` and `getOutlines` go through the class
//! table [`DrawPartVt`]. `PartProgress` (a functional interface with composing default methods) is a cloneable handle
//! on a shared closure. `DrawPart.params` is a thread_local.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::interp::Interp;
use arc_core::math::mathf::{java_fmax, java_fmin, Mathf};
use arc_core::util::time::Time;

/// The methods subclasses override (`const PVT: DrawPartVt = DrawPartVt { draw: Self::draw, ..Parent::PVT }`).
pub struct DrawPartVt {
    pub class_name: &'static str,
    /// `draw(PartParams params)` (abstract in `DrawPart`)
    pub draw: fn(&dyn DrawPartT, &PartParams),
    /// `load(String name)`
    pub load: fn(&dyn DrawPartT, &str),
    /// `getOutlines(Seq<TextureRegion> out)`
    pub get_outlines: fn(&dyn DrawPartT, &mut Vec<TextureRegion>),
}

/// A `DrawPart` of any class.
pub trait DrawPartT: Any {
    fn draw_part(&self) -> &DrawPart;

    fn vt(&self) -> &'static DrawPartVt;

    fn as_any(&self) -> &dyn Any;

    fn super_(&self) -> Option<&dyn DrawPartT>;

    /// `Object.clone()` (leaked).
    fn copy(&self) -> &'static dyn DrawPartT;
}

impl dyn DrawPartT {
    /// The `T` part of this object, walking the embedded superclass parts.
    pub fn find_class<T: Any>(&self) -> Option<&T> {
        let mut cur: &dyn DrawPartT = self;
        loop {
            if let Some(t) = cur.as_any().downcast_ref::<T>() {
                return Some(t);
            }
            cur = cur.super_()?;
        }
    }

    /// `draw(PartParams params)`
    pub fn draw(&self, params: &PartParams) {
        (self.vt().draw)(self, params)
    }

    /// `load(String name)`
    pub fn load(&self, name: &str) {
        (self.vt().load)(self, name)
    }

    /// `getOutlines(Seq<TextureRegion> out)`
    pub fn get_outlines(&self, out: &mut Vec<TextureRegion>) {
        (self.vt().get_outlines)(self, out)
    }
}

impl std::ops::Deref for dyn DrawPartT {
    type Target = DrawPart;

    fn deref(&self) -> &DrawPart {
        self.draw_part()
    }
}

pub fn leak<T: DrawPartT>(a: T) -> &'static T {
    Box::leak(Box::new(a))
}

/// Implements [`DrawPartT`] for a class embedding its superclass in `$parent`, with the class table `$vt`.
#[macro_export]
macro_rules! impl_draw_part {
    ($ty:ident, $parent:ident, $vt:expr) => {
        impl $crate::entities::part::draw_part::DrawPartT for $ty {
            fn draw_part(&self) -> &$crate::entities::part::draw_part::DrawPart {
                $crate::entities::part::draw_part::DrawPartT::draw_part(&self.$parent)
            }

            fn vt(&self) -> &'static $crate::entities::part::draw_part::DrawPartVt {
                &$vt
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn super_(&self) -> Option<&dyn $crate::entities::part::draw_part::DrawPartT> {
                Some(&self.$parent)
            }

            fn copy(&self) -> &'static dyn $crate::entities::part::draw_part::DrawPartT {
                $crate::entities::part::draw_part::leak(self.clone())
            }
        }
    };
}

/// `DrawPart` (abstract): the fields every part has.
#[derive(Clone)]
pub struct DrawPart {
    /// If true, turret shading is used. Don't touch this, it is set up in unit/block init()!
    pub turret_shading: Cell<bool>,
    /// If true, the layer is overridden to be under the weapon/turret itself.
    pub under: Cell<bool>,
    /// For units, this is the index of the weapon this part gets its progress for.
    pub weapon_index: Cell<i32>,
    /// Which recoil counter to use. < 0 to use base recoil.
    pub recoil_index: Cell<i32>,
}

impl DrawPartT for DrawPart {
    fn draw_part(&self) -> &DrawPart {
        self
    }

    fn vt(&self) -> &'static DrawPartVt {
        &DrawPart::PVT
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn super_(&self) -> Option<&dyn DrawPartT> {
        None
    }

    fn copy(&self) -> &'static dyn DrawPartT {
        leak(self.clone())
    }
}

impl DrawPart {
    /// `draw` is abstract: every concrete class sets it.
    pub const PVT: DrawPartVt = DrawPartVt {
        class_name: "mindustry.entities.part.DrawPart",
        draw: |_, _| {},
        load: |_, _| {},
        get_outlines: |_, _| {},
    };

    pub fn new_part() -> DrawPart {
        DrawPart { turret_shading: Cell::new(false), under: Cell::new(false), weapon_index: Cell::new(0), recoil_index: Cell::new(-1) }
    }

    /// `params`: the shared parameters (a thread_local, reached through this function).
    pub fn with_params<R>(f: impl FnOnce(&mut PartParams) -> R) -> R {
        PARAMS.with(|p| f(&mut p.borrow_mut()))
    }
}

thread_local! {
    static PARAMS: RefCell<PartParams> = RefCell::new(PartParams::default());
}

/// Parameters for drawing a part in draw().
#[derive(Clone, Debug)]
pub struct PartParams {
    pub warmup: f32,
    pub reload: f32,
    pub smooth_reload: f32,
    pub heat: f32,
    pub recoil: f32,
    pub life: f32,
    pub charge: f32,
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
    pub side_override: i32,
    pub side_multiplier: i32,
}

impl Default for PartParams {
    fn default() -> Self {
        PartParams {
            warmup: 0.0,
            reload: 0.0,
            smooth_reload: 0.0,
            heat: 0.0,
            recoil: 0.0,
            life: 0.0,
            charge: 0.0,
            x: 0.0,
            y: 0.0,
            rotation: 0.0,
            side_override: -1,
            side_multiplier: 1,
        }
    }
}

impl PartParams {
    /// `set(float warmup, float reload, float smoothReload, float heat, float recoil, float charge, float x, float y, float rotation)`
    #[allow(clippy::too_many_arguments)]
    pub fn set(&mut self, warmup: f32, reload: f32, smooth_reload: f32, heat: f32, recoil: f32, charge: f32, x: f32, y: f32, rotation: f32) -> &mut Self {
        self.warmup = warmup;
        self.reload = reload;
        self.heat = heat;
        self.recoil = recoil;
        self.smooth_reload = smooth_reload;
        self.charge = charge;
        self.x = x;
        self.y = y;
        self.rotation = rotation;
        self.side_override = -1;
        self.life = 0.0;
        self.side_multiplier = 1;
        self
    }

    /// `setRecoil(float recoils)`
    pub fn set_recoil(&mut self, recoils: f32) -> &mut Self {
        self.recoil = recoils;
        self
    }
}

/// `PartMove`
#[derive(Clone)]
pub struct PartMove {
    pub progress: PartProgress,
    pub x: f32,
    pub y: f32,
    pub gx: f32,
    pub gy: f32,
    pub rot: f32,
}

impl PartMove {
    /// `PartMove(PartProgress progress, float x, float y, float gx, float gy, float rot)`
    pub fn new_full(progress: PartProgress, x: f32, y: f32, gx: f32, gy: f32, rot: f32) -> PartMove {
        PartMove { progress, x, y, gx, gy, rot }
    }

    /// `PartMove(PartProgress progress, float x, float y, float rot)`
    pub fn new_rot(progress: PartProgress, x: f32, y: f32, rot: f32) -> PartMove {
        Self::new_full(progress, x, y, 0.0, 0.0, rot)
    }

    /// `PartMove()`
    pub fn new() -> PartMove {
        PartMove { progress: PartProgress::warmup(), x: 0.0, y: 0.0, gx: 0.0, gy: 0.0, rot: 0.0 }
    }
}

impl Default for PartMove {
    fn default() -> Self {
        Self::new()
    }
}

/// `PartFunc`
pub type PartFunc = Rc<dyn Fn(f32, f32) -> f32>;

/// `PartProgress`: `float get(PartParams p)`, composable.
#[derive(Clone)]
pub struct PartProgress(pub Rc<dyn Fn(&PartParams) -> f32>);

impl PartProgress {
    pub fn of(f: impl Fn(&PartParams) -> f32 + 'static) -> PartProgress {
        PartProgress(Rc::new(f))
    }

    /// Reload of the weapon - 1 right after shooting, 0 when ready to fire
    pub fn reload() -> PartProgress {
        Self::of(|p| p.reload)
    }

    /// Reload, but smoothed out, so there is no sudden jump between 0-1.
    pub fn smooth_reload() -> PartProgress {
        Self::of(|p| p.smooth_reload)
    }

    /// Weapon warmup, 0 when not firing, 1 when actively shooting. Not equivalent to heat.
    pub fn warmup() -> PartProgress {
        Self::of(|p| p.warmup)
    }

    /// Weapon charge, 0 when beginning to charge, 1 when finished
    pub fn charge() -> PartProgress {
        Self::of(|p| p.charge)
    }

    /// Weapon recoil with no curve applied.
    pub fn recoil() -> PartProgress {
        Self::of(|p| p.recoil)
    }

    /// Weapon heat, 1 when just fired, 0, when it has cooled down (duration depends on weapon)
    pub fn heat() -> PartProgress {
        Self::of(|p| p.heat)
    }

    /// Lifetime fraction, 0 to 1. Only for missiles.
    pub fn life() -> PartProgress {
        Self::of(|p| p.life)
    }

    /// Current unscaled value of Time.time.
    pub fn time() -> PartProgress {
        Self::of(|_| Time::get().time)
    }

    /// `get(PartParams p)`
    pub fn get(&self, p: &PartParams) -> f32 {
        (self.0)(p)
    }

    /// `constant(float value)`
    pub fn constant(value: f32) -> PartProgress {
        Self::of(move |_| value)
    }

    /// `getClamp(PartParams p)`
    pub fn get_clamp(&self, p: &PartParams) -> f32 {
        self.get_clamp_opt(p, true)
    }

    /// `getClamp(PartParams p, boolean clamp)`
    pub fn get_clamp_opt(&self, p: &PartParams, clamp: bool) -> f32 {
        if clamp { Mathf::clamp01(self.get(p)) } else { self.get(p) }
    }

    /// `inv()`
    pub fn inv(&self) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| 1.0 - s.get(p))
    }

    /// `slope()`
    pub fn slope(&self) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| Mathf::slope(s.get(p)))
    }

    /// `clamp()`
    pub fn clamp(&self) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| Mathf::clamp01(s.get(p)))
    }

    /// `add(float amount)`
    pub fn add(&self, amount: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| s.get(p) + amount)
    }

    /// `add(PartProgress other)`
    pub fn add_progress(&self, other: PartProgress) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| s.get(p) + other.get(p))
    }

    /// `delay(float amount)`
    pub fn delay(&self, amount: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| (s.get(p) - amount) / (1.0 - amount))
    }

    /// `curve(float offset, float duration)`
    pub fn curve(&self, offset: f32, duration: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| (s.get(p) - offset) / duration)
    }

    /// `sustain(float offset, float grow, float sustain)`
    pub fn sustain(&self, offset: f32, grow: f32, sustain: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| {
            let val = s.get(p) - offset;
            java_fmin(java_fmax(val, 0.0) / grow, (grow + sustain + grow - val) / grow)
        })
    }

    /// `shorten(float amount)`
    pub fn shorten(&self, amount: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| s.get(p) / (1.0 - amount))
    }

    /// `compress(float start, float end)`
    pub fn compress(&self, start: f32, end: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| Mathf::curve_range(s.get(p), start, end))
    }

    /// `blend(PartProgress other, float amount)`
    pub fn blend(&self, other: PartProgress, amount: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| Mathf::lerp(s.get(p), other.get(p), amount))
    }

    /// `mul(PartProgress other)`
    pub fn mul_progress(&self, other: PartProgress) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| s.get(p) * other.get(p))
    }

    /// `mul(float amount)`
    pub fn mul(&self, amount: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| s.get(p) * amount)
    }

    /// `min(PartProgress other)`
    pub fn min(&self, other: PartProgress) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| java_fmin(s.get(p), other.get(p)))
    }

    /// `sin(float offset, float scl, float mag)`
    pub fn sin_offset(&self, offset: f32, scl: f32, mag: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| s.get(p) + Mathf::sin_scl(Time::get().time + offset, scl, mag))
    }

    /// `sin(float scl, float mag)`
    pub fn sin(&self, scl: f32, mag: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| s.get(p) + Mathf::sin_time(scl, mag))
    }

    /// `absin(float scl, float mag)`
    pub fn absin(&self, scl: f32, mag: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| s.get(p) + Mathf::absin_time(scl, mag))
    }

    /// `mod(float amount)`
    pub fn mod_(&self, amount: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| Mathf::mod_(s.get(p), amount))
    }

    /// `loop(float time)`
    pub fn loop_(&self, time: f32) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| Mathf::mod_(s.get(p) / time, 1.0))
    }

    /// `apply(PartProgress other, PartFunc func)`
    pub fn apply(&self, other: PartProgress, func: PartFunc) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| func(s.get(p), other.get(p)))
    }

    /// `curve(Interp interp)`
    pub fn curve_interp(&self, interp: &'static dyn Interp) -> PartProgress {
        let s = self.clone();
        Self::of(move |p| interp.apply(s.get(p)))
    }
}
