// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawTurret.java

#[allow(unused_imports)]
use crate::gen_::Buildingc;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
#[allow(unused_imports)]
use crate::world::block::BlockT;
#[allow(unused_imports)]
use crate::world::draw::draw_block::DrawBlockT;
#[allow(unused_imports)]
use arc_core::core::Core;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;

use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawTurret`
#[derive(Clone)]
pub struct DrawTurret {
    pub draw_block: DrawBlock,
    pub parts: RefCell<Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>>,
    /// Prefix to use when loading base region.
    pub base_prefix: RefCell<String>,
    /// Overrides the liquid to draw in the liquid region.
    pub liquid_draw: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    pub turret_layer: Cell<f32>,
    pub shadow_layer: Cell<f32>,
    pub heat_layer: Cell<f32>,
    pub base: RefCell<TextureRegion>,
    pub liquid: RefCell<TextureRegion>,
    pub top: RefCell<TextureRegion>,
    pub heat: RefCell<TextureRegion>,
    pub preview: RefCell<TextureRegion>,
    pub outline: RefCell<TextureRegion>,
    /// `ammoParts` (an identity-hashed `ObjectMap` in Java, whose order is arbitrary: kept in insertion order)
    pub ammo_parts: RefCell<
        Vec<(
            &'static dyn crate::ctype::unlockable_content::UnlockableT,
            Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>,
        )>,
    >,
}

impl std::ops::Deref for DrawTurret {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawTurret, draw_block, DrawTurret::DVT);

impl DrawTurret {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawTurret",
        draw_plan: Self::draw_plan_impl,
        get_regions_to_outline: Self::regions_to_outline_impl,
        draw: Self::draw_impl,
        load: Self::load_impl,
        icons: Self::icons_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawTurret(String basePrefix)`.
    pub fn new_part_base_prefix(base_prefix: &str) -> DrawTurret {
        let this = DrawTurret {
            draw_block: DrawBlock::new_part(),
            parts: RefCell::new(Vec::new()),
            base_prefix: RefCell::new(String::from("")),
            liquid_draw: Cell::new(None),
            turret_layer: Cell::new(crate::graphics::layer::Layer::turret),
            shadow_layer: Cell::new(crate::graphics::layer::Layer::turret - 0.5),
            heat_layer: Cell::new(crate::graphics::layer::Layer::turretHeat),
            base: RefCell::new(Default::default()),
            liquid: RefCell::new(Default::default()),
            top: RefCell::new(Default::default()),
            heat: RefCell::new(Default::default()),
            preview: RefCell::new(Default::default()),
            outline: RefCell::new(Default::default()),
            ammo_parts: RefCell::new(Vec::new()),
        };
        *this.base_prefix.borrow_mut() = base_prefix.to_string();
        this
    }

    /// `DrawTurret(String basePrefix)`
    pub fn new_base_prefix(base_prefix: &str) -> &'static DrawTurret {
        leak(Self::new_part_base_prefix(base_prefix))
    }

    /// The fields and the constructor body of `DrawTurret()`.
    pub fn new_part() -> DrawTurret {
        DrawTurret {
            draw_block: DrawBlock::new_part(),
            parts: RefCell::new(Vec::new()),
            base_prefix: RefCell::new(String::from("")),
            liquid_draw: Cell::new(None),
            turret_layer: Cell::new(crate::graphics::layer::Layer::turret),
            shadow_layer: Cell::new(crate::graphics::layer::Layer::turret - 0.5),
            heat_layer: Cell::new(crate::graphics::layer::Layer::turretHeat),
            base: RefCell::new(Default::default()),
            liquid: RefCell::new(Default::default()),
            top: RefCell::new(Default::default()),
            heat: RefCell::new(Default::default()),
            preview: RefCell::new(Default::default()),
            outline: RefCell::new(Default::default()),
            ammo_parts: RefCell::new(Vec::new()),
        }
    }

    /// `DrawTurret()`
    pub fn new() -> &'static DrawTurret {
        leak(Self::new_part())
    }

    /// Format: [unlockableContent1, seq1, unlockableContent2, seq2...]
    /// `setAmmoParts(Object... objects)`
    pub fn set_ammo_parts(
        &self,
        objects: Vec<(
            &'static dyn crate::ctype::unlockable_content::UnlockableT,
            Vec<&'static dyn crate::entities::part::draw_part::DrawPartT>,
        )>,
    ) {
        let mut map = self.ammo_parts.borrow_mut();
        for (k, parts) in objects {
            // ObjectMap.put: replaces the value of an existing key
            if let Some(e) = map.iter_mut().find(|(c, _)| {
                std::ptr::addr_eq(
                    *c as *const dyn crate::ctype::unlockable_content::UnlockableT,
                    k as *const _,
                )
            }) {
                e.1 = parts;
            } else {
                map.push((k, parts));
            }
        }
    }
}

impl DrawTurret {
    #[allow(unused_variables)]
    fn regions_to_outline_impl(
        this: &dyn DrawBlockT,
        block: &dyn BlockT,
        out: &mut Vec<TextureRegion>,
    ) {
        let d = this
            .find_class::<DrawTurret>()
            .expect("ClassCastException: DrawTurret");
        for part in d.parts.borrow().iter() {
            part.get_outlines(out);
        }
        for (_, parts) in d.ammo_parts.borrow().iter() {
            for part in parts {
                part.get_outlines(out);
            }
        }
        let b = block.block();
        let region = b.region.borrow().clone();
        let already = region.found()
            && b.outlined_icon.get() > 0
            && {
                let g = b.get_generated_icons();
                (b.outlined_icon.get() as usize) < g.len() && same_region(&g[b.outlined_icon.get() as usize], &region)
            };
        if region.found() && !already {
            out.push(region);
        }
        b.reset_generated_icons();
    }

    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawTurret>()
            .expect("ClassCastException: DrawTurret");
        let tc: &'static dyn crate::ctype::content::ContentT = build.block().this();
        let turret = tc
            .find_class::<crate::world::blocks::defense::turrets::turret::Turret>()
            .expect("ClassCastException: not a Turret");
        let tb = Self::tb_of(build);
        let ro = *tb.recoil_offset.borrow();
        Draw::rect_region(&d.base.borrow(), build.x(), build.y());
        Draw::color();

        Draw::z(d.shadow_layer.get());
        Drawf::shadow_region_rotation(
            &d.preview.borrow(),
            build.x() + ro.x - turret.elevation.get(),
            build.y() + ro.y - turret.elevation.get(),
            build.drawrot(),
        );

        Draw::z(d.turret_layer.get());
        d.draw_turret(turret, build);
        d.draw_heat(turret, build);

        if !d.parts.borrow().is_empty() {
            if d.outline.borrow().found() {
                // draw outline under everything when parts are involved
                Draw::z(d.turret_layer.get() - 0.01);
                Draw::rect_rot(
                    &d.outline.borrow(),
                    build.x() + ro.x,
                    build.y() + ro.y,
                    build.drawrot(),
                );
                Draw::z(d.turret_layer.get());
            }
            Self::draw_parts(&d.parts.borrow(), build);
        }

        if !d.ammo_parts.borrow().is_empty() {
            if let Some(content) = (tb.tvt.get().get_ammo_content)(build) {
                let found = d
                    .ammo_parts
                    .borrow()
                    .iter()
                    .find(|(k, _)| crate::ctype::content::same(*k, content))
                    .map(|(_, p)| p.clone());
                if let Some(parts) = found {
                    Self::draw_parts(&parts, build);
                }
            }
        }
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawTurret>()
            .expect("ClassCastException: DrawTurret");
        let b = block.block();
        let c: &dyn crate::ctype::content::ContentT = block;
        if c.find_class::<crate::world::blocks::defense::turrets::turret::Turret>()
            .is_none()
        {
            panic!("ClassCastException: This drawer can only be used on turrets.");
        }
        let atlas = Core::atlas();
        let n = &b.name;
        *d.preview.borrow_mut() = atlas.find_or(&format!("{n}-preview"), &b.region.borrow());
        *d.outline.borrow_mut() = atlas.find(&format!("{n}-outline"));
        *d.liquid.borrow_mut() = atlas.find(&format!("{n}-liquid"));
        *d.top.borrow_mut() = atlas.find(&format!("{n}-top"));
        *d.heat.borrow_mut() = atlas.find(&format!("{n}-heat"));
        *d.base.borrow_mut() = atlas.find(&format!("{n}-base"));

        for part in d.parts.borrow().iter() {
            part.turret_shading.set(true);
            part.load(n);
        }
        for (_, parts) in d.ammo_parts.borrow().iter() {
            for part in parts {
                part.turret_shading.set(true);
                part.load(n);
            }
        }

        // TODO test this for mods, e.g. exotic
        if !d.base.borrow().found() {
            let mod_name = b.minfo.borrow().mod_.as_ref().map(|m| m.name.clone());
            if let Some(m) = mod_name {
                *d.base.borrow_mut() = atlas.find(&format!(
                    "{}-{}block-{}",
                    m,
                    d.base_prefix.borrow(),
                    b.size.get()
                ));
            }
        }
        if !d.base.borrow().found() {
            *d.base.borrow_mut() =
                atlas.find(&format!("{}block-{}", d.base_prefix.borrow(), b.size.get()));
        }
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawTurret>()
            .expect("ClassCastException: DrawTurret");
        if d.top.borrow().found() {
            vec![
                d.base.borrow().clone(),
                d.preview.borrow().clone(),
                d.top.borrow().clone(),
            ]
        } else {
            vec![d.base.borrow().clone(), d.preview.borrow().clone()]
        }
    }

    fn tb_of(
        build: &dyn Buildingc,
    ) -> &crate::world::blocks::defense::turrets::turret::TurretBuild {
        crate::world::blocks::defense::turrets::turret::TurretBuild::of(build)
    }

    /// `drawTurret(Turret block, TurretBuild build)`
    pub fn draw_turret(
        &self,
        block: &crate::world::blocks::defense::turrets::turret::Turret,
        build: &dyn Buildingc,
    ) {
        let tb = Self::tb_of(build);
        let ro = *tb.recoil_offset.borrow();
        if block.region.borrow().found() {
            Draw::rect_rot(
                &block.region.borrow(),
                build.x() + ro.x,
                build.y() + ro.y,
                build.drawrot(),
            );
        }

        if self.liquid.borrow().found() {
            let liquids = build.liquids();
            let liquids = liquids.as_ref().expect("NullPointerException: liquids");
            let to_draw: &'static dyn crate::type_::liquid::LiquidT =
                self.liquid_draw.get().unwrap_or_else(|| liquids.current());
            let mut c = to_draw.color.get();
            c.a = 1.0;
            Drawf::liquid_rotation(
                &self.liquid.borrow(),
                build.x() + ro.x,
                build.y() + ro.y,
                liquids.get(to_draw) / block.liquid_capacity.get(),
                c,
                build.drawrot(),
            );
        }

        if self.top.borrow().found() {
            Draw::rect_rot(
                &self.top.borrow(),
                build.x() + ro.x,
                build.y() + ro.y,
                build.drawrot(),
            );
        }
    }

    /// `drawHeat(Turret block, TurretBuild build)`
    pub fn draw_heat(
        &self,
        block: &crate::world::blocks::defense::turrets::turret::Turret,
        build: &dyn Buildingc,
    ) {
        let tb = Self::tb_of(build);
        if tb.heat.get() <= 0.00001 || !self.heat.borrow().found() {
            return;
        }
        let ro = *tb.recoil_offset.borrow();
        let mut c = block.heat_color.get();
        c.a = tb.heat.get();
        Drawf::additive_rotation_layer(
            &self.heat.borrow(),
            c,
            build.x() + ro.x,
            build.y() + ro.y,
            build.drawrot(),
            self.heat_layer.get(),
        );
    }

    fn draw_parts(
        parts: &[&'static dyn crate::entities::part::draw_part::DrawPartT],
        build: &dyn Buildingc,
    ) {
        let tb = Self::tb_of(build);
        let progress = crate::world::blocks::defense::turrets::turret::TurretBuild::progress(build);
        let ro = *tb.recoil_offset.borrow();
        let curs = tb.cur_recoils.borrow();
        crate::entities::part::draw_part::DrawPart::with_params(|params| {
            params.set(
                build.warmup(),
                1.0 - progress,
                1.0 - progress,
                tb.heat.get(),
                tb.cur_recoil.get(),
                tb.charge.get(),
                build.x() + ro.x,
                build.y() + ro.y,
                tb.base_rotation().get(),
            );
            for part in parts {
                let ri = part.recoil_index.get();
                params.set_recoil(if ri >= 0 && curs.is_some() {
                    curs.as_ref().unwrap()[ri as usize]
                } else {
                    tb.cur_recoil.get()
                });
                part.draw(params);
            }
        });
    }
}

fn same_region(a: &TextureRegion, b: &TextureRegion) -> bool {
    a.texture
        .as_ref()
        .zip(b.texture.as_ref())
        .is_some_and(|(x, y)| std::rc::Rc::ptr_eq(x, y))
        && a.u == b.u
        && a.v == b.v
        && a.u2 == b.u2
        && a.v2 == b.v2
}

impl DrawTurret {
    #[allow(unused_variables)]
    fn draw_plan_impl(this: &dyn DrawBlockT, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let d = this.find_class::<DrawTurret>().expect("ClassCastException: DrawTurret");
        let rot = if block.block().rotate.get() { plan.rotation.get() as f32 * 90.0 - 90.0 } else { 0.0 };
        Draw::rect_region(&d.base.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&d.preview.borrow(), plan.drawx(), plan.drawy(), rot);
        if d.top.borrow().found() {
            Draw::rect_rot(&d.top.borrow(), plan.drawx(), plan.drawy(), rot);
        }
    }
}
