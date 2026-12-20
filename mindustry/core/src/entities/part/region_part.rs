// port of: Mindustry-160.8/core/src/mindustry/entities/part/RegionPart.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::math::geom::vec2::Vec2;
#[allow(unused_imports)]
use crate::entities::part::draw_part::{DrawPartT, PartParams};
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::entities::part::draw_part::{leak, DrawPart, DrawPartVt};

/// `RegionPart`
#[derive(Clone)]
pub struct RegionPart {
    pub draw_part: DrawPart,
    /// Appended to unit/weapon/block name and drawn.
    pub suffix: RefCell<String>,
    /// Overrides suffix if set.
    pub name: RefCell<Option<String>>,
    pub heat: RefCell<TextureRegion>,
    pub light: RefCell<TextureRegion>,
    /// If true, parts are mirrored across the turret. Requires -1 and -2 regions.
    pub mirror: Cell<bool>,
    /// If true, an outline is drawn under the part.
    pub outline: Cell<bool>,
    /// If true, this part has an outline created 'in-place'. Currently vanilla only, do not use this!
    pub replace_outline: Cell<bool>,
    /// If true, the base + outline regions are drawn. Set to false for heat-only regions.
    pub draw_region: Cell<bool>,
    /// If true, the heat region produces light.
    pub heat_light: Cell<bool>,
    /// Whether to clamp progress to (0-1). If false, allows usage of interps that go past the range, but may have unwanted visual bugs depending on values.
    pub clamp_progress: Cell<bool>,
    /// Progress function for determining position/rotation.
    pub progress: RefCell<crate::entities::part::draw_part::PartProgress>,
    /// Progress function for scaling.
    pub grow_progress: RefCell<crate::entities::part::draw_part::PartProgress>,
    /// Progress function for heat alpha.
    pub heat_progress: RefCell<crate::entities::part::draw_part::PartProgress>,
    pub blending: Cell<arc_core::graphics::blending::Blending>,
    pub layer: Cell<f32>,
    pub layer_offset: Cell<f32>,
    pub heat_layer_offset: Cell<f32>,
    pub turret_heat_layer: Cell<f32>,
    pub outline_layer_offset: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub x_scl: Cell<f32>,
    pub y_scl: Cell<f32>,
    pub rotation: Cell<f32>,
    pub origin_x: Cell<f32>,
    pub origin_y: Cell<f32>,
    pub move_x: Cell<f32>,
    pub move_y: Cell<f32>,
    pub grow_x: Cell<f32>,
    pub grow_y: Cell<f32>,
    pub move_rot: Cell<f32>,
    pub heat_light_opacity: Cell<f32>,
    pub color: Cell<Option<Color>>,
    pub color_to: Cell<Option<Color>>,
    pub mix_color: Cell<Option<Color>>,
    pub mix_color_to: Cell<Option<Color>>,
    pub heat_color: Cell<Color>,
    pub children: RefCell<Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>>,
    pub moves: RefCell<Vec<crate::entities::part::draw_part::PartMove>>,
    pub regions: RefCell<Vec<TextureRegion>>,
    pub outlines: RefCell<Vec<TextureRegion>>,
    pub child_param: RefCell<crate::entities::part::draw_part::PartParams>,
}

impl std::ops::Deref for RegionPart {
    type Target = DrawPart;

    fn deref(&self) -> &DrawPart {
        &self.draw_part
    }
}

crate::impl_draw_part!(RegionPart, draw_part, RegionPart::PVT);

impl RegionPart {
    pub const PVT: DrawPartVt = DrawPartVt {
        class_name: "mindustry.entities.part.RegionPart",
        draw: Self::draw_impl,
        load: Self::load_impl,
        get_outlines: Self::get_outlines_impl,
    };

    /// `draw(PartParams params)`
    pub fn draw_impl(this: &dyn DrawPartT, params: &PartParams) {
        let me = this.find_class::<RegionPart>().expect("RegionPart");
        let z = Draw::get_z();
        if me.layer.get() > 0.0 {
            Draw::z(me.layer.get());
        }
        // TODO 'under' should not be special cased like this...
        if me.under.get() && me.turret_shading.get() {
            Draw::z(z - 0.0001);
        }
        Draw::z(Draw::get_z() + me.layer_offset.get());

        let prev_z = Draw::get_z();
        let clamp = me.clamp_progress.get();
        let prog = me.progress.borrow().get_clamp_opt(params, clamp);
        let scl_prog = me.grow_progress.borrow().get_clamp_opt(params, clamp);
        let mut mx = me.move_x.get() * prog;
        let mut my = me.move_y.get() * prog;
        let mut mr = me.move_rot.get() * prog + me.rotation.get();
        let mut gx = me.grow_x.get() * scl_prog;
        let mut gy = me.grow_y.get() * scl_prog;

        {
            let moves = me.moves.borrow();
            for mv in moves.iter() {
                let p = mv.progress.get_clamp_opt(params, clamp);
                mx += mv.x * p;
                my += mv.y * p;
                mr += mv.rot * p;
                gx += mv.gx * p;
                gy += mv.gy * p;
            }
        }

        let len = if me.mirror.get() && params.side_override == -1 { 2 } else { 1 };
        let (pre_xscl, pre_yscl) = (Draw::xscl(), Draw::yscl());
        Draw::set_xscl(Draw::xscl() * (me.x_scl.get() + gx));
        Draw::set_yscl(Draw::yscl() * (me.y_scl.get() + gy));
        let (prev_mix_col, prev_col) = (Draw::get_mix_color_packed(), Draw::get_color_packed());

        let (origin_x, origin_y) = (me.origin_x.get(), me.origin_y.get());
        let regions = me.regions.borrow();
        let outlines = me.outlines.borrow();
        let heat = me.heat.borrow();
        let light = me.light.borrow();

        for s in 0..len {
            // use specific side if necessary
            let i = if params.side_override == -1 { s } else { params.side_override };

            // can be null
            let region = if me.draw_region.get() && !regions.is_empty() { Some(&regions[(i as usize).min(regions.len() - 1)]) } else { None };
            let sign = (if i == 0 { 1 } else { -1 } * params.side_multiplier) as f32;
            let mut v1 = Vec2::new((me.x.get() + mx) * sign, me.y.get() + my);
            v1.rotate_rad_exact((params.rotation - 90.0) * arc_core::math::mathf::degRad);

            Draw::set_xscl(Draw::xscl() * sign);

            if origin_x != 0.0 || origin_y != 0.0 {
                // correct for offset caused by origin shift
                let mut v2 = Vec2::new(-origin_x * Draw::xscl(), -origin_y * Draw::yscl());
                v2.rotate(params.rotation - 90.0).add_xy(origin_x * Draw::xscl(), origin_y * Draw::yscl());
                v1.sub_xy(v2.x, v2.y);
            }

            let rx = params.x + v1.x;
            let ry = params.y + v1.y;
            let rot = mr * sign + params.rotation - 90.0;

            if me.outline.get() && me.draw_region.get() {
                Draw::z(prev_z + me.outline_layer_offset.get());
                Self::rect(me, &outlines[(i as usize).min(regions.len() - 1)], rx, ry, rot);
                Draw::z(prev_z);
            }

            if me.draw_region.get() && region.is_some_and(|r| r.found()) {
                let region = region.unwrap();
                match (me.color.get(), me.color_to.get()) {
                    (Some(c), Some(to)) => Draw::color_lerp(&c, &to, prog),
                    (Some(c), None) => Draw::color_c(&c),
                    _ => {}
                }

                match (me.mix_color.get(), me.mix_color_to.get()) {
                    (Some(c), Some(to)) => Draw::mixcol_lerp(&c, &to, prog),
                    (Some(c), None) => Draw::mixcol_a(&c, c.a),
                    _ => {}
                }

                Draw::blend(me.blending.get());
                Self::rect(me, region, rx, ry, rot);
                Draw::blend_reset();
                if me.color.get().is_some() {
                    Draw::color();
                }
            }

            if heat.found() {
                let hprog = me.heat_progress.borrow().get_clamp_opt(params, clamp);
                let mut c1 = me.heat_color.get();
                c1.a = hprog * me.heat_color.get().a;
                Drawf::additive_alpha_rotation_layer_origin_x_origin_y(&heat, c1, 1.0, rx, ry, rot, if me.turret_shading.get() { me.turret_heat_layer.get() } else { Draw::get_z() + me.heat_layer_offset.get() }, origin_x, origin_y);
                if me.heat_light.get() {
                    Drawf::light_region_rot(rx, ry, if light.found() { &light } else { &heat }, rot, &c1, me.heat_light_opacity.get() * hprog);
                }
            }

            Draw::set_xscl(Draw::xscl() * sign);
        }

        Draw::color_packed(prev_col);
        Draw::mixcol_packed(prev_mix_col);

        Draw::z(z);

        // draw child, if applicable - only at the end
        // TODO lots of copy-paste here
        let children: Vec<_> = me.children.borrow().clone();
        if !children.is_empty() {
            for s in 0..len {
                let i = if params.side_override == -1 { s } else { params.side_override };
                let sign = (if i == 1 { -1 } else { 1 } * params.side_multiplier) as f32;
                let mut v1 = Vec2::new((me.x.get() + mx) * sign, me.y.get() + my);
                v1.rotate_rad_exact((params.rotation - 90.0) * arc_core::math::mathf::degRad);

                let mut cp = me.child_param.borrow().clone();
                cp.set(params.warmup, params.reload, params.smooth_reload, params.heat, params.recoil, params.charge, params.x + v1.x, params.y + v1.y, mr * sign + params.rotation);
                cp.side_multiplier = params.side_multiplier;
                cp.life = params.life;
                cp.side_override = i;
                for child in children.iter() {
                    child.draw(&cp);
                }
                *me.child_param.borrow_mut() = cp;
            }
        }

        Draw::scl_xy(pre_xscl, pre_yscl);
    }

    /// `rect(TextureRegion region, float x, float y, float rotation)`
    fn rect(me: &RegionPart, region: &TextureRegion, x: f32, y: f32, rotation: f32) {
        let w = region.width as f32 * region.scl() * Draw::xscl();
        let h = region.height as f32 * region.scl() * Draw::yscl();
        Draw::rect_origin(region, x, y, w, h, w / 2.0 + me.origin_x.get() * Draw::xscl(), h / 2.0 + me.origin_y.get() * Draw::yscl(), rotation);
    }

    /// `load(String name)`
    pub fn load_impl(this: &dyn DrawPartT, name: &str) {
        use arc_core::core::Core;
        let me = this.find_class::<RegionPart>().expect("RegionPart");
        let real_name = match me.name.borrow().as_ref() {
            None => format!("{}{}", name, me.suffix.borrow()),
            Some(n) => n.clone(),
        };
        let atlas = Core::atlas();

        if me.draw_region.get() {
            if me.mirror.get() && me.turret_shading.get() {
                *me.regions.borrow_mut() = vec![atlas.find(&format!("{real_name}-r")), atlas.find(&format!("{real_name}-l"))];
                *me.outlines.borrow_mut() = vec![atlas.find(&format!("{real_name}-r-outline")), atlas.find(&format!("{real_name}-l-outline"))];
            } else {
                *me.regions.borrow_mut() = vec![atlas.find(&real_name)];
                *me.outlines.borrow_mut() = vec![atlas.find(&format!("{real_name}-outline"))];
            }
        }

        *me.heat.borrow_mut() = atlas.find(&format!("{real_name}-heat"));
        *me.light.borrow_mut() = atlas.find(&format!("{real_name}-light"));
        for child in me.children.borrow().iter() {
            child.turret_shading.set(me.turret_shading.get());
            child.load(name);
        }
    }

    /// `getOutlines(Seq<TextureRegion> out)`
    pub fn get_outlines_impl(this: &dyn DrawPartT, out: &mut Vec<TextureRegion>) {
        let me = this.find_class::<RegionPart>().expect("RegionPart");
        if me.outline.get() && me.draw_region.get() {
            out.extend(me.regions.borrow().iter().cloned());
        }
        for child in me.children.borrow().iter() {
            child.get_outlines(out);
        }
    }

    /// The fields and the constructor body of `RegionPart(String region)`.
    pub fn new_part_region(region: &str) -> RegionPart {
        let this = RegionPart {
            draw_part: DrawPart::new_part(),
            suffix: RefCell::new(String::from("")),
            name: RefCell::new(None),
            heat: RefCell::new(Default::default()),
            light: RefCell::new(Default::default()),
            mirror: Cell::new(false),
            outline: Cell::new(true),
            replace_outline: Cell::new(false),
            draw_region: Cell::new(true),
            heat_light: Cell::new(false),
            clamp_progress: Cell::new(true),
            progress: RefCell::new(crate::entities::part::draw_part::PartProgress::warmup()),
            grow_progress: RefCell::new(crate::entities::part::draw_part::PartProgress::warmup()),
            heat_progress: RefCell::new(crate::entities::part::draw_part::PartProgress::heat()),
            blending: Cell::new(arc_core::graphics::blending::Blending::normal),
            layer: Cell::new(-1.0),
            layer_offset: Cell::new(0.0),
            heat_layer_offset: Cell::new(1.0),
            turret_heat_layer: Cell::new(crate::graphics::layer::Layer::turretHeat),
            outline_layer_offset: Cell::new(-0.001),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            x_scl: Cell::new(1.0),
            y_scl: Cell::new(1.0),
            rotation: Cell::new(0.0),
            origin_x: Cell::new(0.0),
            origin_y: Cell::new(0.0),
            move_x: Cell::new(0.0),
            move_y: Cell::new(0.0),
            grow_x: Cell::new(0.0),
            grow_y: Cell::new(0.0),
            move_rot: Cell::new(0.0),
            heat_light_opacity: Cell::new(0.3),
            color: Cell::new(None),
            color_to: Cell::new(None),
            mix_color: Cell::new(None),
            mix_color_to: Cell::new(None),
            heat_color: Cell::new(crate::graphics::pal::Pal::turretHeat),
            children: RefCell::new(Vec::new()),
            moves: RefCell::new(Vec::new()),
            regions: RefCell::new(Vec::new()),
            outlines: RefCell::new(Vec::new()),
            child_param: RefCell::new(Default::default()),
        };
        *this.suffix.borrow_mut() = region.to_string();
        this
    }

    /// `RegionPart(String region)`
    pub fn new_region(region: &str) -> &'static RegionPart {
        leak(Self::new_part_region(region))
    }

    /// The fields and the constructor body of `RegionPart(String region, Blending blending, Color color)`.
    pub fn new_part_region_blending_color(region: &str, blending: arc_core::graphics::blending::Blending, color: Color) -> RegionPart {
        let this = RegionPart {
            draw_part: DrawPart::new_part(),
            suffix: RefCell::new(String::from("")),
            name: RefCell::new(None),
            heat: RefCell::new(Default::default()),
            light: RefCell::new(Default::default()),
            mirror: Cell::new(false),
            outline: Cell::new(true),
            replace_outline: Cell::new(false),
            draw_region: Cell::new(true),
            heat_light: Cell::new(false),
            clamp_progress: Cell::new(true),
            progress: RefCell::new(crate::entities::part::draw_part::PartProgress::warmup()),
            grow_progress: RefCell::new(crate::entities::part::draw_part::PartProgress::warmup()),
            heat_progress: RefCell::new(crate::entities::part::draw_part::PartProgress::heat()),
            blending: Cell::new(arc_core::graphics::blending::Blending::normal),
            layer: Cell::new(-1.0),
            layer_offset: Cell::new(0.0),
            heat_layer_offset: Cell::new(1.0),
            turret_heat_layer: Cell::new(crate::graphics::layer::Layer::turretHeat),
            outline_layer_offset: Cell::new(-0.001),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            x_scl: Cell::new(1.0),
            y_scl: Cell::new(1.0),
            rotation: Cell::new(0.0),
            origin_x: Cell::new(0.0),
            origin_y: Cell::new(0.0),
            move_x: Cell::new(0.0),
            move_y: Cell::new(0.0),
            grow_x: Cell::new(0.0),
            grow_y: Cell::new(0.0),
            move_rot: Cell::new(0.0),
            heat_light_opacity: Cell::new(0.3),
            color: Cell::new(None),
            color_to: Cell::new(None),
            mix_color: Cell::new(None),
            mix_color_to: Cell::new(None),
            heat_color: Cell::new(crate::graphics::pal::Pal::turretHeat),
            children: RefCell::new(Vec::new()),
            moves: RefCell::new(Vec::new()),
            regions: RefCell::new(Vec::new()),
            outlines: RefCell::new(Vec::new()),
            child_param: RefCell::new(Default::default()),
        };
        *this.suffix.borrow_mut() = region.to_string();
        this.blending.set(blending);
        this.color.set(Some(color));
        this.outline.set(false);
        this
    }

    /// `RegionPart(String region, Blending blending, Color color)`
    pub fn new_region_blending_color(region: &str, blending: arc_core::graphics::blending::Blending, color: Color) -> &'static RegionPart {
        leak(Self::new_part_region_blending_color(region, blending, color))
    }

    /// The fields and the constructor body of `RegionPart()`.
    pub fn new_part() -> RegionPart {
        RegionPart {
            draw_part: DrawPart::new_part(),
            suffix: RefCell::new(String::from("")),
            name: RefCell::new(None),
            heat: RefCell::new(Default::default()),
            light: RefCell::new(Default::default()),
            mirror: Cell::new(false),
            outline: Cell::new(true),
            replace_outline: Cell::new(false),
            draw_region: Cell::new(true),
            heat_light: Cell::new(false),
            clamp_progress: Cell::new(true),
            progress: RefCell::new(crate::entities::part::draw_part::PartProgress::warmup()),
            grow_progress: RefCell::new(crate::entities::part::draw_part::PartProgress::warmup()),
            heat_progress: RefCell::new(crate::entities::part::draw_part::PartProgress::heat()),
            blending: Cell::new(arc_core::graphics::blending::Blending::normal),
            layer: Cell::new(-1.0),
            layer_offset: Cell::new(0.0),
            heat_layer_offset: Cell::new(1.0),
            turret_heat_layer: Cell::new(crate::graphics::layer::Layer::turretHeat),
            outline_layer_offset: Cell::new(-0.001),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            x_scl: Cell::new(1.0),
            y_scl: Cell::new(1.0),
            rotation: Cell::new(0.0),
            origin_x: Cell::new(0.0),
            origin_y: Cell::new(0.0),
            move_x: Cell::new(0.0),
            move_y: Cell::new(0.0),
            grow_x: Cell::new(0.0),
            grow_y: Cell::new(0.0),
            move_rot: Cell::new(0.0),
            heat_light_opacity: Cell::new(0.3),
            color: Cell::new(None),
            color_to: Cell::new(None),
            mix_color: Cell::new(None),
            mix_color_to: Cell::new(None),
            heat_color: Cell::new(crate::graphics::pal::Pal::turretHeat),
            children: RefCell::new(Vec::new()),
            moves: RefCell::new(Vec::new()),
            regions: RefCell::new(Vec::new()),
            outlines: RefCell::new(Vec::new()),
            child_param: RefCell::new(Default::default()),
        }
    }

    /// `RegionPart()`
    pub fn new() -> &'static RegionPart {
        leak(Self::new_part())
    }
}
