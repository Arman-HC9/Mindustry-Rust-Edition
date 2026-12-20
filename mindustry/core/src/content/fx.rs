// port of: Mindustry-160.8/core/src/mindustry/content/Fx.java


use std::rc::Rc;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::geom::path::Path;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vector::Vector;
use crate::entities::effect_class::EffectContainer;
use crate::type_::item::Item;
use crate::entities::effect_class::Effect;
use crate::graphics::drawf::Drawf;
use crate::graphics::layer::Layer;
use crate::graphics::pal::Pal;
use crate::vars::Vars;
use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::interp::Interp;
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::math::scaled::Scaled;
use arc_core::struct_::seq::Seq;
use arc_core::util::tmp::Tmp;

pub struct Fx;

/// the `sides` and `rotation` of the `ForceProjector` / `ForceFieldAbility` that triggers `shieldBreak` (Java passes the
/// block or the ability itself as the effect data)
pub struct ShieldBreakData {
    pub sides: i32,
    pub rotation: f32,
}

struct Statics {
    none: &'static Effect,
    block_crash: &'static Effect,
    trail_fade: &'static Effect,
    unit_spawn: &'static Effect,
    unit_cap_kill: &'static Effect,
    unit_env_kill: &'static Effect,
    unit_control: &'static Effect,
    unit_despawn: &'static Effect,
    unit_spirit: &'static Effect,
    item_transfer: &'static Effect,
    point_beam: &'static Effect,
    point_hit: &'static Effect,
    hit_scepter_secondary: &'static Effect,
    lightning: &'static Effect,
    core_build_shockwave: &'static Effect,
    core_build_block: &'static Effect,
    point_shockwave: &'static Effect,
    move_command: &'static Effect,
    attack_command: &'static Effect,
    command_send: &'static Effect,
    upgrade_core: &'static Effect,
    upgrade_core_bloom: &'static Effect,
    place_block: &'static Effect,
    core_launch_construct: &'static Effect,
    tap_block: &'static Effect,
    break_block: &'static Effect,
    payload_deposit: &'static Effect,
    select: &'static Effect,
    smoke: &'static Effect,
    fall_smoke: &'static Effect,
    unit_wreck: &'static Effect,
    rocket_smoke: &'static Effect,
    rocket_smoke_large: &'static Effect,
    magmasmoke: &'static Effect,
    spawn: &'static Effect,
    unit_assemble: &'static Effect,
    padlaunch: &'static Effect,
    break_prop: &'static Effect,
    unit_drop: &'static Effect,
    unit_land: &'static Effect,
    unit_dust: &'static Effect,
    unit_land_small: &'static Effect,
    unit_pickup: &'static Effect,
    crawl_dust: &'static Effect,
    land_shock: &'static Effect,
    pickup: &'static Effect,
    spark_explosion: &'static Effect,
    titan_explosion: &'static Effect,
    titan_explosion_large: &'static Effect,
    titan_explosion_small: &'static Effect,
    titan_explosion_frag: &'static Effect,
    titan_smoke: &'static Effect,
    titan_smoke_large: &'static Effect,
    titan_smoke_small: &'static Effect,
    core_explosion: &'static Effect,
    smoke_aoe_cloud: &'static Effect,
    missile_trail_smoke: &'static Effect,
    missile_trail_smoke_small: &'static Effect,
    neoplasm_splat: &'static Effect,
    scathe_explosion: &'static Effect,
    scathe_explosion_small: &'static Effect,
    scathe_light: &'static Effect,
    scathe_light_small: &'static Effect,
    titan_light_small: &'static Effect,
    scathe_slash: &'static Effect,
    dynamic_spikes: &'static Effect,
    green_bomb: &'static Effect,
    green_laser_charge: &'static Effect,
    green_laser_charge_small: &'static Effect,
    green_cloud: &'static Effect,
    heal_wave_dynamic: &'static Effect,
    heal_wave: &'static Effect,
    heal: &'static Effect,
    dynamic_wave: &'static Effect,
    shield_wave: &'static Effect,
    shield_apply: &'static Effect,
    disperse_trail: &'static Effect,
    hit_bullet_small: &'static Effect,
    hit_bullet_color: &'static Effect,
    hit_squares_color: &'static Effect,
    square_wave_effect: &'static Effect,
    hit_fuse: &'static Effect,
    hit_bullet_big: &'static Effect,
    hit_flame_small: &'static Effect,
    hit_flame_plasma: &'static Effect,
    hit_liquid: &'static Effect,
    hit_laser_blast: &'static Effect,
    hit_emp_spark: &'static Effect,
    hit_lancer: &'static Effect,
    hit_lancer_low: &'static Effect,
    hit_beam: &'static Effect,
    hit_flame_beam: &'static Effect,
    hit_meltdown: &'static Effect,
    hit_melt_heal: &'static Effect,
    inst_bomb: &'static Effect,
    inst_trail: &'static Effect,
    inst_shoot: &'static Effect,
    inst_hit: &'static Effect,
    hit_laser: &'static Effect,
    hit_laser_color: &'static Effect,
    despawn: &'static Effect,
    air_bubble: &'static Effect,
    flak_explosion: &'static Effect,
    plastic_explosion: &'static Effect,
    plastic_explosion_flak: &'static Effect,
    blast_explosion: &'static Effect,
    sap_explosion: &'static Effect,
    massive_explosion: &'static Effect,
    artillery_trail: &'static Effect,
    incend_trail: &'static Effect,
    missile_trail: &'static Effect,
    missile_trail_short: &'static Effect,
    bullet_spark_smoke_trail_small: &'static Effect,
    color_trail: &'static Effect,
    absorb: &'static Effect,
    force_shrink: &'static Effect,
    flak_explosion_big: &'static Effect,
    burning: &'static Effect,
    fire_remove: &'static Effect,
    fire: &'static Effect,
    fire_hit: &'static Effect,
    fire_smoke: &'static Effect,
    neoplasm_heal: &'static Effect,
    steam: &'static Effect,
    vent_steam: &'static Effect,
    drill_steam: &'static Effect,
    flux_vapor: &'static Effect,
    corrosion_vapor: &'static Effect,
    vapor: &'static Effect,
    vapor_small: &'static Effect,
    fireballsmoke: &'static Effect,
    ballfire: &'static Effect,
    freezing: &'static Effect,
    melting: &'static Effect,
    wet: &'static Effect,
    muddy: &'static Effect,
    sapped: &'static Effect,
    electrified: &'static Effect,
    spore_slowed: &'static Effect,
    oily: &'static Effect,
    overdriven: &'static Effect,
    overclocked: &'static Effect,
    drop_item: &'static Effect,
    shockwave: &'static Effect,
    shockwave_smaller: &'static Effect,
    big_shockwave: &'static Effect,
    spawn_shockwave: &'static Effect,
    pod_land_shockwave: &'static Effect,
    explosion: &'static Effect,
    dynamic_explosion: &'static Effect,
    reactor_explosion: &'static Effect,
    impact_reactor_explosion: &'static Effect,
    block_explosion_smoke: &'static Effect,
    steam_cool_smoke: &'static Effect,
    smoke_puff: &'static Effect,
    shoot_small: &'static Effect,
    shoot_small_color: &'static Effect,
    shoot_heal: &'static Effect,
    shoot_heal_yellow: &'static Effect,
    shoot_small_smoke: &'static Effect,
    shoot_big: &'static Effect,
    shoot_big2: &'static Effect,
    shoot_big_color: &'static Effect,
    shoot_scepter_secondary: &'static Effect,
    shoot_quell_pulse: &'static Effect,
    shoot_titan: &'static Effect,
    shoot_big_smoke: &'static Effect,
    shoot_big_smoke2: &'static Effect,
    shoot_smoke_disperse: &'static Effect,
    shoot_smoke_square: &'static Effect,
    shoot_smoke_square_sparse: &'static Effect,
    shoot_smoke_square_big: &'static Effect,
    shoot_smoke_titan: &'static Effect,
    shoot_smoke_smite: &'static Effect,
    shoot_smoke_missile: &'static Effect,
    shoot_smoke_missile_color: &'static Effect,
    regen_particle: &'static Effect,
    regen_suppress_particle: &'static Effect,
    regen_suppress_seek: &'static Effect,
    surge_cruci_smoke: &'static Effect,
    neoplasia_smoke: &'static Effect,
    heat_reactor_smoke: &'static Effect,
    circle_color_spark: &'static Effect,
    color_spark: &'static Effect,
    color_spark_big: &'static Effect,
    rand_life_spark: &'static Effect,
    shoot_payload_driver: &'static Effect,
    shoot_small_flame: &'static Effect,
    shoot_pyra_flame: &'static Effect,
    shoot_liquid: &'static Effect,
    casing1: &'static Effect,
    casing2: &'static Effect,
    casing3: &'static Effect,
    casing4: &'static Effect,
    casing2_double: &'static Effect,
    casing3_double: &'static Effect,
    rail_shoot: &'static Effect,
    rail_trail: &'static Effect,
    rail_hit: &'static Effect,
    lancer_laser_shoot: &'static Effect,
    lancer_laser_shoot_smoke: &'static Effect,
    lancer_laser_charge: &'static Effect,
    lancer_laser_charge_begin: &'static Effect,
    lightning_charge: &'static Effect,
    spark_shoot: &'static Effect,
    lightning_shoot: &'static Effect,
    thorium_shoot: &'static Effect,
    reactorsmoke: &'static Effect,
    redgeneratespark: &'static Effect,
    turbinegenerate: &'static Effect,
    generatespark: &'static Effect,
    fuelburn: &'static Effect,
    incinerate_slag: &'static Effect,
    core_burn: &'static Effect,
    plasticburn: &'static Effect,
    conveyor_poof: &'static Effect,
    pulverize: &'static Effect,
    pulverize_red: &'static Effect,
    pulverize_small: &'static Effect,
    pulverize_medium: &'static Effect,
    unit_mine: &'static Effect,
    producesmoke: &'static Effect,
    artillery_trail_smoke: &'static Effect,
    smoke_cloud: &'static Effect,
    smeltsmoke: &'static Effect,
    coal_smeltsmoke: &'static Effect,
    formsmoke: &'static Effect,
    blastsmoke: &'static Effect,
    lava: &'static Effect,
    dooropen: &'static Effect,
    doorclose: &'static Effect,
    dooropenlarge: &'static Effect,
    doorcloselarge: &'static Effect,
    generate: &'static Effect,
    mine_wall_small: &'static Effect,
    mine_small: &'static Effect,
    mine: &'static Effect,
    mine_big: &'static Effect,
    mine_huge: &'static Effect,
    mine_impact: &'static Effect,
    mine_impact_wave: &'static Effect,
    payload_receive: &'static Effect,
    teleport_activate: &'static Effect,
    teleport: &'static Effect,
    teleport_out: &'static Effect,
    ripple: &'static Effect,
    bubble: &'static Effect,
    launch_accelerator: &'static Effect,
    launch: &'static Effect,
    launch_pod: &'static Effect,
    heal_wave_mend: &'static Effect,
    overdrive_wave: &'static Effect,
    heal_block: &'static Effect,
    heal_block_full: &'static Effect,
    rotate_block: &'static Effect,
    light_block: &'static Effect,
    overdrive_block_full: &'static Effect,
    shield_break: &'static Effect,
    arc_shield_break: &'static Effect,
    core_land_dust: &'static Effect,
    pod_land_dust: &'static Effect,
    unit_shield_break: &'static Effect,
    chain_lightning: &'static Effect,
    chain_emp: &'static Effect,
    leg_destroy: &'static Effect,
    debug_line: &'static Effect,
    debug_rect: &'static Effect,
}

static STATICS: arc_core::rt::global::Global<Statics> = arc_core::rt::global::Global::lazy(|| {
    let none = Effect::new_clip(0.0, 0.0, |_e: &mut EffectContainer| {});
    let block_crash = Effect::new(90.0, |e: &mut EffectContainer| {
        let Some(block) = e.data::<&'static dyn crate::world::block::BlockT>().copied() else {
            return;
        };
        Draw::alpha(e.fin() + 0.5);
        let offset = Mathf::lerp(0.0, 180.0, e.fout());
        Draw::color_rgba(0.0, 0.0, 0.0, 0.44);
        Draw::rect_wh(
            &block.full_icon.borrow().clone().unwrap(),
            e.x - offset * 4.0,
            e.y,
            (block.size.get() as f32) * 8.0,
            (block.size.get() as f32) * 8.0,
        );
        Draw::color_c(&Color::white);
        Draw::rect_wh(
            &block.full_icon.borrow().clone().unwrap(),
            e.x + offset,
            e.y + offset * 5.0,
            (block.size.get() as f32) * 8.0,
            (block.size.get() as f32) * 8.0,
        );
    });
    let trail_fade = Effect::new(400.0, |e: &mut EffectContainer| {
        let Some(trail) = e.data::<std::cell::RefCell<crate::graphics::trail::Trail>>() else {
            return;
        };
        // lifetime is how many frames it takes to fade out the trail
        let length = trail.borrow().length;
        let (color, rotation) = (e.color, e.rotation);
        e.lifetime = (length as f32) * 1.4;
        let trail = e.data::<std::cell::RefCell<crate::graphics::trail::Trail>>().unwrap();
        if !crate::vars::Vars::state().is_paused() {
            trail.borrow_mut().shorten();
        }
        trail.borrow().draw_cap(&color, rotation);
        trail.borrow().draw(&color, rotation);
    });
    let unit_spawn = Effect::new(30.0, |e: &mut EffectContainer| {
        let Some(unit) = e.data::<&'static dyn crate::type_::unit_type::UnitTypeT>().copied() else {
            return;
        };
        let region = unit.full_icon.borrow().clone().unwrap();
        let scl = (1.0 + e.fout() * 2.0) * region.scl();
        Draw::alpha(e.fout());
        Draw::mixcol_a(&Color::white, e.fin());
        Draw::rect_rot(&region, e.x, e.y, 180.0);
        Draw::reset();
        Draw::alpha(e.fin());
        Draw::rect_rot_wh(
            &region,
            e.x,
            e.y,
            (region.width as f32) * scl,
            (region.height as f32) * scl,
            e.rotation - 90.0,
        );
    });
    let unit_cap_kill = Effect::new(80.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::scarlet);
        Draw::alpha(e.fout_interp(&arc_core::math::interp::pow4Out));
        let size = 10.0 + e.fout_interp(&arc_core::math::interp::pow10In) * 25.0;
        Draw::rect_wh(&crate::gen_::Icon::warning().as_texture_region_drawable().and_then(|t| t.get_region()).unwrap_or_default(), e.x, e.y, size, size);
    });
    let unit_env_kill = Effect::new(80.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::scarlet);
        Draw::alpha(e.fout_interp(&arc_core::math::interp::pow4Out));
        let size = 10.0 + e.fout_interp(&arc_core::math::interp::pow10In) * 25.0;
        Draw::rect_wh(&crate::gen_::Icon::cancel().as_texture_region_drawable().and_then(|t| t.get_region()).unwrap_or_default(), e.x, e.y, size, size);
    });
    let unit_control = Effect::new(30.0, |e: &mut EffectContainer| {
        let Some(select) = e.data::<Rc<dyn crate::gen_::Entityc>>().and_then(|u| u.rc_unitc()) else {
            return;
        };
        let block = select.as_block_unitc().is_some();
        Draw::mixcol_a(&Pal::accent, 1.0);
        Draw::alpha(e.fout());
        let region = if block {
            select.as_block_unitc().and_then(|b| b.tile()).and_then(|t| t.block().full_icon.borrow().clone())
        } else {
            select.type_().full_icon.borrow().clone()
        };
        if let Some(region) = region {
            Draw::rect_rot(&region, select.x(), select.y(), if block { 0.0 } else { select.rotation() - 90.0 });
        }
        Draw::alpha(1.0);
        Lines::stroke(e.fslope());
        Lines::square_rot(select.x(), select.y(), e.fout() * select.hit_size() * 2.0, 45.0);
        Lines::stroke(e.fslope() * 2.0);
        Lines::square_rot(select.x(), select.y(), e.fout() * select.hit_size() * 3.0, 45.0);
        Draw::reset();
    });
    let unit_despawn = Effect::new(100.0, |e: &mut EffectContainer| {
        let Some(select) = e.data::<Rc<dyn crate::gen_::Entityc>>().and_then(|u| u.rc_unitc()) else {
            return;
        };
        let scl = e.fout_interp(&arc_core::math::interp::pow2Out);
        let p = Draw::scl();
        Draw::set_scl(Draw::scl() * scl);
        Draw::mixcol_a(&Pal::accent, 1.0);
        if let Some(region) = select.type_().full_icon.borrow().clone() {
            Draw::rect_rot(&region, select.x(), select.y(), select.rotation() - 90.0);
        }
        Draw::reset();
        Draw::set_scl(p);
    });
    let unit_spirit = Effect::new(17.0, |e: &mut EffectContainer| {
        let Some(to) = e.data_position() else {
            return;
        };
        Draw::color_c(&Pal::accent);
        Tmp::v1().set_xy(e.x, e.y).interpolate(
            Tmp::v2().set(&to),
            e.fin(),
            &arc_core::math::interp::pow2In,
        );
        let mut x = Tmp::v1().x;
        let mut y = Tmp::v1().y;
        let size = 2.5 * e.fin();
        Fill::square_rot(x, y, 1.5 * size, 45.0);
        Tmp::v1().set_xy(e.x, e.y).interpolate(
            Tmp::v2().set(&to),
            e.fin(),
            &arc_core::math::interp::pow5In,
        );
        x = Tmp::v1().x;
        y = Tmp::v1().y;
        Fill::square_rot(x, y, size, 45.0);
    });
    let item_transfer = Effect::new(12.0, |e: &mut EffectContainer| {
        let Some(to) = e.data_position() else {
            return;
        };
        Tmp::v1()
            .set_xy(e.x, e.y)
            .interpolate(Tmp::v2().set(&to), e.fin(), &arc_core::math::interp::pow3)
            .add(
                Tmp::v2()
                    .sub_xy(e.x, e.y)
                    .nor()
                    .rotate90(1)
                    .scl(Mathf::random_seed_range_sym(e.id as i64, 1.0) * e.fslope() * 10.0),
            );
        let x = Tmp::v1().x;
        let y = Tmp::v1().y;
        let size = 1.0;
        Draw::color_c(&Pal::accent);
        Fill::circle(x, y, e.fslope() * 3.0 * size);
        Draw::color_c(&e.color);
        Fill::circle(x, y, e.fslope() * 1.5 * size);
    });
    let point_beam = Effect::new_clip(25.0, 300.0, |e: &mut EffectContainer| {
        let Some(pos) = e.data_position() else {
            return;
        };
        Draw::color_ca(&e.color, e.fout());
        Lines::stroke(1.5);
        Lines::line(e.x, e.y, pos.get_x(), pos.get_y());
        Drawf::light_line_stroke(e.x, e.y, pos.get_x(), pos.get_y(), 20.0, &e.color, 0.6 * e.fout());
    });
    let point_hit = Effect::new(8.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Lines::stroke(e.fout() + 0.2);
        Lines::circle(e.x, e.y, e.fin() * 6.0);
    });
    let hit_scepter_secondary = Effect::new(8.0, |e: &mut EffectContainer| {
        Fx::rand().set_seed(e.id as i64);
        for &i in Mathf::signs.iter() {
            Draw::color_lerp(&Pal::bulletYellow, &Pal::bulletYellowBack, e.fout() * 1.2);
            Drawf::tri(
                e.x,
                e.y,
                e.fout() * 0.2 + 2.0,
                5.0 + 30.0 * e.fout(),
                e.rotation + 155.0 * (i as f32),
            );
        }
        {
            let mut s = 0;
            while s < Fx::rand().random_int_range(1, 5) {
                {
                    let stroke = Fx::rand().random_range(0.5 * e.fin(), e.fin());
                    let angle = Fx::rand().random_range(e.rotation - 20.0, e.rotation + 20.0);
                    Tmp::v1().trns(angle, Fx::rand().random_range(2.0, 40.0) * e.fin());
                    Draw::alpha(e.fout() * Fx::rand().random_range(0.4, 2.0));
                    Draw::color_lerp(&Pal::surge, &Color::white, e.fin() * 0.8);
                    Lines::stroke(stroke * 1.5 * e.fin() + 0.2);
                    Lines::line_angle(
                        e.x + Tmp::v1().x,
                        e.y + Tmp::v1().y,
                        angle,
                        Fx::rand().random_range(3.0, 9.0) + 1.5 * e.fin(),
                    );
                }
                s += 1;
            }
        }
    });
    hit_scepter_secondary.layer(Layer::bullet - 1.0);
    let lightning = Effect::new_clip(10.0, 500.0, |e: &mut EffectContainer| {
        if !(e.data::<Seq<Vec2>>().is_some()) {
            return;
        }
        let lines = e.data::<Seq<Vec2>>().unwrap();
        Lines::stroke(3.0 * e.fout());
        Draw::color_lerp(&e.color, &Color::white, e.fin());
        for i in 0..lines.size() - 1 {
            let cur = lines.get(i);
            let next = lines.get(i + 1);
            Lines::line_cap(cur.x, cur.y, next.x, next.y, false);
        }
        for p in lines.iter() {
            Fill::circle(p.x, p.y, Lines::get_stroke() / 2.0);
        }
    });
    let core_build_shockwave = Effect::new_clip(120.0, 500.0, |e: &mut EffectContainer| {
        e.lifetime = e.rotation;
        Draw::color_c(&Pal::command);
        Lines::stroke(e.fout_interp(&arc_core::math::interp::pow5Out) * 4.0);
        Lines::circle(e.x, e.y, e.fin() * e.rotation * 2.0);
    });
    let core_build_block = Effect::new(80.0, |e: &mut EffectContainer| {
        // `e.data instanceof Block block`: the block is passed as `&'static dyn BlockT`
        let Some(block) = e.data::<&'static dyn crate::world::block::BlockT>().copied() else { return };

        Draw::mixcol_a(&Pal::accent, 1.0);
        Draw::alpha(e.fout());
        if let Some(r) = block.full_icon.borrow().as_ref() {
            Draw::rect_region(r, e.x, e.y);
        }
    });
    core_build_block.layer(Layer::turret - 5.0);
    let point_shockwave = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, e.finpow() * e.rotation);
        Angles::rand_len_vectors(
            (e.id + 1) as i64,
            8,
            1.0 + 23.0 * e.finpow(),
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), 1.0 + e.fout() * 3.0)
            },
        );
    });
    let move_command = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::command);
        Lines::stroke(e.fout() * 5.0);
        Lines::circle(e.x, e.y, 6.0 + e.fin() * 2.0);
    });
    move_command.layer(Layer::overlayUI);
    let attack_command = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::remove);
        Lines::stroke(e.fout() * 5.0);
        Lines::poly(e.x, e.y, 4, 7.0 + e.fin() * 2.0);
    });
    attack_command.layer(Layer::overlayUI);
    let command_send = Effect::new(28.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::command);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, 4.0 + e.finpow() * e.rotation);
    });
    let upgrade_core = Effect::new(120.0, |e: &mut EffectContainer| {
        let Some(block) = e.data::<&'static dyn crate::world::block::BlockT>().copied() else {
            return;
        };
        Draw::mixcol_a(Tmp::c1().set_color(&Color::white).lerp(&Pal::accent, e.fin()), 1.0);
        Draw::alpha(e.fout());
        Draw::rect_region(&block.full_icon.borrow().clone().unwrap(), e.x, e.y);
    });
    upgrade_core.layer(Layer::turret - 5.0);
    let upgrade_core_bloom = Effect::new(80.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::accent);
        Lines::stroke(4.0 * e.fout());
        Lines::square(e.x, e.y, (Vars::tilesize as f32) / 2.0 * e.rotation + 2.0);
    });
    let place_block = Effect::new(16.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::accent);
        Lines::stroke(3.0 - e.fin() * 2.0);
        Lines::square(
            e.x,
            e.y,
            (Vars::tilesize as f32) / 2.0 * e.rotation + e.fin() * 3.0,
        );
    });
    let core_launch_construct = Effect::new(35.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::accent);
        Lines::stroke(4.0 - e.fin() * 3.0);
        Lines::square(
            e.x,
            e.y,
            (Vars::tilesize as f32) / 2.0 * e.rotation * 1.2 + e.fin() * 5.0,
        );
        Angles::rand_len_vectors(
            e.id as i64,
            5 + ((e.rotation * 5.0) as i32),
            e.rotation * 3.0 + ((Vars::tilesize as f32) * e.rotation) * e.finpow() * 1.5,
            |x: f32, y: f32| {
                Lines::line_angle(
                    e.x + x,
                    e.y + y,
                    Mathf::angle(x, y),
                    1.0 + e.fout() * (4.0 + e.rotation),
                );
            },
        );
    });
    let tap_block = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::accent);
        Lines::stroke(3.0 - e.fin() * 2.0);
        Lines::circle(
            e.x,
            e.y,
            4.0 + ((Vars::tilesize as f32) / 1.5 * e.rotation) * e.fin(),
        );
    });
    let break_block = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::remove);
        Lines::stroke(3.0 - e.fin() * 2.0);
        Lines::square(
            e.x,
            e.y,
            (Vars::tilesize as f32) / 2.0 * e.rotation + e.fin() * 3.0,
        );
        Angles::rand_len_vectors(
            e.id as i64,
            3 + ((e.rotation * 3.0) as i32),
            e.rotation * 2.0 + ((Vars::tilesize as f32) * e.rotation) * e.finpow(),
            |x: f32, y: f32| {
                Fill::square(e.x + x, e.y + y, 1.0 + e.fout() * (3.0 + e.rotation));
            },
        );
    });
    let payload_deposit = Effect::new(30.0, |e: &mut EffectContainer| {
        let Some(data) = e.data::<crate::world::blocks::units::unit_assembler::YeetData>() else {
            return;
        };
        let mut v = Vec2::default();
        v.set_xy(e.x, e.y).lerp(&data.target, e.finpow());
        let (x, y) = (v.x, v.y);
        Draw::scl_f(e.fout_interp(&arc_core::math::interp::pow3Out) * 1.05);
        if let Some(block) = data.item.as_dyn().find_class::<crate::world::block::Block>() {
            Drawf::square_shadow(x, y, (block.size.get() * Vars::tilesize) as f32 * 1.85, 1.0);
        } else if let Some(unit) = data.item.as_dyn().find_class::<crate::type_::unit_type::UnitType>() {
            unit.draw_soft_shadow_at(e.x, e.y, e.rotation, 1.0);
        }
        Draw::mixcol_a(&Pal::accent, e.fin());
        let is_block = crate::ctype::content::ContentExt::get_content_type(data.item.as_dyn()) == crate::ctype::content_type::ContentType::block;
        Draw::rect_rot(&data.item.full_icon.borrow().clone().unwrap(), x, y, if is_block { 0.0 } else { e.rotation - 90.0 });
    });
    payload_deposit.layer(Layer::flyingUnitLow - 5.0);
    let select = Effect::new(23.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::accent);
        Lines::stroke(e.fout() * 3.0);
        Lines::circle(e.x, e.y, 3.0 + e.fin() * 14.0);
    });
    let smoke = Effect::new(100.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::gray, &Pal::darkishGray, e.fin());
        Fill::circle(e.x, e.y, (7.0 - e.fin() * 7.0) / 2.0);
    });
    let fall_smoke = Effect::new(110.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::gray, &Color::darkGray, e.rotation);
        Fill::circle(e.x, e.y, e.fout() * 3.5);
    });
    let unit_wreck = Effect::new(200.0, |e: &mut EffectContainer| {
        let Some(reg) = e.data::<TextureRegion>() else {
            return;
        };
        Draw::mixcol_a(&Pal::rubble, 1.0);
        let vel = e.fin_interp(&arc_core::math::interp::pow5Out)
            * 2.0
            * Mathf::random_seed_max(e.id as i64, 1.0);
        let total_rot = Mathf::random_seed_max((e.id + 1) as i64, 10.0);
        Tmp::v1().trns(Mathf::random_seed_max((e.id + 2) as i64, 360.0), vel);
        Draw::z(Mathf::lerp(Layer::flyingUnitLow, Layer::debris, e.fin()));
        Draw::alpha(e.fout_interp(&arc_core::math::interp::pow5Out));
        Draw::rect_rot(
            reg,
            e.x + Tmp::v1().x,
            e.y + Tmp::v1().y,
            e.rotation - 90.0 + total_rot * e.fin_interp(&arc_core::math::interp::pow5Out),
        );
    });
    let rocket_smoke = Effect::new(120.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::gray);
        Draw::alpha(Mathf::clamp01(
            e.fout() * 1.6 - arc_core::math::interp::pow3In.apply(e.rotation) * 1.2,
        ));
        Fill::circle(e.x, e.y, (1.0 + 6.0 * e.rotation) - e.fin() * 2.0);
    });
    let rocket_smoke_large = Effect::new(220.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::gray);
        Draw::alpha(Mathf::clamp01(
            e.fout() * 1.6 - arc_core::math::interp::pow3In.apply(e.rotation) * 1.2,
        ));
        Fill::circle(e.x, e.y, (1.0 + 6.0 * e.rotation * 1.3) - e.fin() * 2.0);
    });
    let magmasmoke = Effect::new(110.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::gray);
        Fill::circle(e.x, e.y, e.fslope() * 6.0);
    });
    let spawn = Effect::new(30.0, |e: &mut EffectContainer| {
        Lines::stroke(2.0 * e.fout());
        Draw::color_c(&Pal::accent);
        Lines::poly(e.x, e.y, 4, 5.0 + e.fin() * 12.0);
    });
    let unit_assemble = Effect::new(70.0, |e: &mut EffectContainer| {
        let Some(r#type) = e.data::<&'static dyn crate::type_::unit_type::UnitTypeT>().copied() else {
            return;
        };
        Draw::alpha(e.fout());
        Draw::mixcol_a(&Pal::accent, e.fout());
        Draw::rect_rot(
            &r#type.full_icon.borrow().clone().unwrap(),
            e.x,
            e.y,
            e.rotation,
        );
    });
    unit_assemble.layer(Layer::flyingUnit + 5.0);
    let padlaunch = Effect::new(10.0, |e: &mut EffectContainer| {
        Lines::stroke(4.0 * e.fout());
        Draw::color_c(&Pal::accent);
        Lines::poly(e.x, e.y, 4, 5.0 + e.fin() * 60.0);
    });
    let break_prop = Effect::new(23.0, |e: &mut EffectContainer| {
        let scl = arc_core::math::mathf::java_fmax(e.rotation, 1.0);
        Draw::color_c(Tmp::c1().set_color(&e.color).mul_f(1.1));
        Angles::rand_len_vectors(
            e.id as i64,
            6,
            19.0 * e.finpow() * scl,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 3.5 * scl + 0.3);
            },
        );
    });
    break_prop.layer(Layer::debris);
    let unit_drop = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::lightishGray);
        Angles::rand_len_vectors(
            e.id as i64,
            9,
            3.0 + 20.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 4.0 + 0.4);
            },
        );
    });
    unit_drop.layer(Layer::debris);
    let unit_land = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(Tmp::c1().set_color(&e.color).mul_f(1.1));
        Angles::rand_len_vectors(e.id as i64, 6, 17.0 * e.finpow(), |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, e.fout() * 4.0 + 0.3);
        });
    });
    unit_land.layer(Layer::debris);
    let unit_dust = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(Tmp::c1().set_color(&e.color).mul_f(1.3));
        Angles::rand_len_vectors_angle(
            e.id as i64,
            3,
            8.0 * e.finpow(),
            e.rotation,
            30.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 3.0 + 0.3);
            },
        );
    });
    unit_dust.layer(Layer::debris);
    let unit_land_small = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(Tmp::c1().set_color(&e.color).mul_f(1.1));
        Angles::rand_len_vectors(
            e.id as i64,
            (6.0 * e.rotation) as i32,
            12.0 * e.finpow() * e.rotation,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 3.0 + 0.1);
            },
        );
    });
    unit_land_small.layer(Layer::debris);
    let unit_pickup = Effect::new(18.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::lightishGray);
        Lines::stroke(e.fin() * 2.0);
        Lines::poly(e.x, e.y, 4, 13.0 * e.fout());
    });
    unit_pickup.layer(Layer::debris);
    let crawl_dust = Effect::new(35.0, |e: &mut EffectContainer| {
        Draw::color_c(Tmp::c1().set_color(&e.color).mul_f(1.6));
        Angles::rand_len_vectors(e.id as i64, 2, 10.0 * e.finpow(), |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, e.fslope() * 4.0 + 0.3);
        });
    });
    crawl_dust.layer(Layer::debris);
    let land_shock = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::lancerLaser);
        Lines::stroke(e.fout() * 3.0);
        Lines::poly(e.x, e.y, 12, 20.0 * e.fout());
    });
    land_shock.layer(Layer::debris);
    let pickup = Effect::new(18.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::lightishGray);
        Lines::stroke(e.fout() * 2.0);
        Lines::spikes(e.x, e.y, 1.0 + e.fin() * 6.0, e.fout() * 4.0, 6);
    });
    let spark_explosion = Effect::new_clip(30.0, 160.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 3.0);
        let circle_rad = 6.0 + e.finpow() * e.rotation;
        Lines::circle(e.x, e.y, circle_rad);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..16 {
            let angle = Fx::rand().random(360.0);
            let len_rand = Fx::rand().random_range(0.5, 1.0);
            Lines::line_angle_offset(
                e.x,
                e.y,
                angle,
                e.foutpow() * e.rotation * 0.8 * Fx::rand().random_range(1.0, 0.6) + 2.0,
                e.finpow() * e.rotation * 1.2 * len_rand + 6.0,
            );
        }
    });
    let titan_explosion = Effect::new_clip(30.0, 160.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 3.0);
        let circle_rad = 6.0 + e.finpow() * 60.0;
        Lines::circle(e.x, e.y, circle_rad);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..16 {
            let angle = Fx::rand().random(360.0);
            let len_rand = Fx::rand().random_range(0.5, 1.0);
            Lines::line_angle_offset(
                e.x,
                e.y,
                angle,
                e.foutpow() * 50.0 * Fx::rand().random_range(1.0, 0.6) + 2.0,
                e.finpow() * 70.0 * len_rand + 6.0,
            );
        }
    });
    let titan_explosion_large = Effect::new_clip(45.0, 220.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 3.0);
        let circle_rad = 6.0 + e.finpow() * 110.0;
        Lines::circle(e.x, e.y, circle_rad);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..21 {
            let angle = Fx::rand().random(360.0);
            let len_rand = Fx::rand().random_range(0.5, 1.0);
            Lines::line_angle_offset(
                e.x,
                e.y,
                angle,
                e.foutpow() * 50.0 * Fx::rand().random_range(1.0, 0.6) + 2.0,
                e.finpow() * 100.0 * len_rand + 6.0,
            );
        }
    });
    let titan_explosion_small = Effect::new_clip(22.0, 120.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 3.0);
        let circle_rad = 6.0 + e.finpow() * 45.0;
        Lines::circle(e.x, e.y, circle_rad);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..12 {
            let angle = Fx::rand().random(360.0);
            let len_rand = Fx::rand().random_range(0.5, 1.0);
            Lines::line_angle_offset(
                e.x,
                e.y,
                angle,
                e.foutpow() * 50.0 * Fx::rand().random_range(1.0, 0.6) + 2.0,
                e.finpow() * 50.0 * len_rand + 6.0,
            );
        }
    });
    let titan_explosion_frag = Effect::new_clip(20.0, 50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 2.0);
        let circle_rad = 6.0 + e.finpow() * 20.0;
        Lines::circle(e.x, e.y, circle_rad);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..8 {
            let angle = Fx::rand().random(360.0);
            let len_rand = Fx::rand().random_range(0.5, 1.0);
            Tmp::v1().trns(angle, circle_rad);
            for &s in Mathf::signs.iter() {
                Drawf::tri(
                    e.x + Tmp::v1().x,
                    e.y + Tmp::v1().y,
                    e.foutpow() * 15.0,
                    e.fout() * 20.0 * len_rand + 6.0,
                    angle + 90.0 + (s as f32) * 90.0,
                );
            }
        }
    });
    let titan_smoke = Effect::new_clip(300.0, 300.0, |b: &mut EffectContainer| {
        let intensity = 3.0;
        Draw::color_ca(&b.color, 0.7);
        for i in 0..4 {
            Fx::rand().set_seed((b.id * 2 + i) as i64);
            let len_scl = Fx::rand().random_range(0.5, 1.0);
            let fi = i;
            b.scaled(b.lifetime * len_scl, |e: &mut EffectContainer| {
                Angles::rand_len_vectors_fin(
                    (e.id + fi - 1) as i64,
                    e.fin_interp(&arc_core::math::interp::pow10Out),
                    (2.9 * intensity) as i32,
                    22.0 * intensity,
                    &mut |x: f32, y: f32, _in: f32, _out: f32| {
                        let fout = e.fout_interp(&arc_core::math::interp::pow5Out)
                            * Fx::rand().random_range(0.5, 1.0);
                        let rad = fout * ((2.0 + intensity) * 2.35);
                        Fill::circle(e.x + x, e.y + y, rad);
                        Drawf::light(e.x + x, e.y + y, rad * 2.5, &b.color, 0.5);
                    },
                );
            });
        }
    });
    let titan_smoke_large = Effect::new_clip(400.0, 400.0, |b: &mut EffectContainer| {
        let intensity = 4.0;
        Draw::color_ca(&b.color, 0.65);
        for i in 0..4 {
            Fx::rand().set_seed((b.id * 2 + i) as i64);
            let len_scl = Fx::rand().random_range(0.5, 1.0);
            let fi = i;
            b.scaled(b.lifetime * len_scl, |e: &mut EffectContainer| {
                Angles::rand_len_vectors_fin(
                    (e.id + fi - 1) as i64,
                    e.fin_interp(&arc_core::math::interp::pow10Out),
                    (2.9 * intensity) as i32,
                    26.0 * intensity,
                    &mut |x: f32, y: f32, _in: f32, _out: f32| {
                        let fout = e.fout_interp(&arc_core::math::interp::pow5Out)
                            * Fx::rand().random_range(0.5, 1.0);
                        let rad = fout * ((2.0 + intensity) * 2.35);
                        Fill::circle(e.x + x, e.y + y, rad);
                        Drawf::light(e.x + x, e.y + y, rad * 2.5, &b.color, 0.5);
                    },
                );
            });
        }
    });
    let titan_smoke_small = Effect::new_clip(200.0, 200.0, |b: &mut EffectContainer| {
        let intensity = 2.5;
        Draw::color_ca(&b.color, 0.7);
        for i in 0..4 {
            Fx::rand().set_seed((b.id * 2 + i) as i64);
            let len_scl = Fx::rand().random_range(0.5, 1.0);
            let fi = i;
            b.scaled(b.lifetime * len_scl, |e: &mut EffectContainer| {
                Angles::rand_len_vectors_fin(
                    (e.id + fi - 1) as i64,
                    e.fin_interp(&arc_core::math::interp::pow10Out),
                    (2.9 * intensity) as i32,
                    18.0 * intensity,
                    &mut |x: f32, y: f32, _in: f32, _out: f32| {
                        let fout = e.fout_interp(&arc_core::math::interp::pow5Out)
                            * Fx::rand().random_range(0.5, 1.0);
                        let rad = fout * ((2.0 + intensity) * 2.35);
                        Fill::circle(e.x + x, e.y + y, rad);
                        Drawf::light(e.x + x, e.y + y, rad * 2.5, &b.color, 0.5);
                    },
                );
            });
        }
    });
    let core_explosion = Effect::new_clip(55.0, 240.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 4.0);
        let circle_rad = 6.0 + e.finpow() * 120.0;
        Lines::circle(e.x, e.y, circle_rad);
        Lines::stroke(e.fout() * 2.5);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..30 {
            let angle = Fx::rand().random(360.0);
            let len_rand = Fx::rand().random_range(0.5, 1.0);
            Lines::line_angle_offset(
                e.x,
                e.y,
                angle,
                e.foutpow() * 50.0 * Fx::rand().random_range(1.0, 0.6) + 2.0,
                e.finpow() * 100.0 * len_rand + 6.0,
            );
        }
        Lines::stroke(e.fout() * 2.0);
        for _i in 0..30 {
            let angle = Fx::rand().random(360.0);
            let len_rand = Fx::rand().random_range(0.5, 1.0);
            let speed = Fx::rand().random_range(1.0, 0.6);
            let fin = e.finpow() / Fx::rand().random_range(0.3, 1.0);
            let fout = 1.0 - fin;
            if fin < 1.0 {
                Lines::stroke(fout * 2.0);
                Lines::line_angle_offset(
                    e.x,
                    e.y,
                    angle,
                    arc_core::math::interp::pow3Out.apply(fin) * 80.0 * speed + 2.0,
                    fin * 100.0 * len_rand + 6.0,
                );
            }
        }
    });
    let smoke_aoe_cloud = Effect::new_clip(60.0 * 3.0, 250.0, |e: &mut EffectContainer| {
        Draw::color_ca(&e.color, 0.65);
        Angles::rand_len_vectors(e.id as i64, 80, 90.0, |x: f32, y: f32| {
            Fill::circle(
                e.x + x,
                e.y + y,
                6.0 * Mathf::clamp01(e.fin() / 0.1) * Mathf::clamp01(e.fout() / 0.1),
            );
        });
    });
    let missile_trail_smoke = Effect::new_clip(180.0, 300.0, |b: &mut EffectContainer| {
        let intensity = 2.0;
        Draw::color_ca(&b.color, 0.7);
        for i in 0..4 {
            Fx::rand().set_seed((b.id * 2 + i) as i64);
            let len_scl = Fx::rand().random_range(0.5, 1.0);
            let fi = i;
            b.scaled(b.lifetime * len_scl, |e: &mut EffectContainer| {
                Angles::rand_len_vectors_fin(
                    (e.id + fi - 1) as i64,
                    e.fin_interp(&arc_core::math::interp::pow10Out),
                    (2.9 * intensity) as i32,
                    13.0 * intensity,
                    &mut |x: f32, y: f32, _in: f32, _out: f32| {
                        let fout = e.fout_interp(&arc_core::math::interp::pow5Out)
                            * Fx::rand().random_range(0.5, 1.0);
                        let rad = fout * ((2.0 + intensity) * 2.35);
                        Fill::circle(e.x + x, e.y + y, rad);
                        Drawf::light(e.x + x, e.y + y, rad * 2.5, &b.color, 0.5);
                    },
                );
            });
        }
    });
    missile_trail_smoke.layer(Layer::bullet - 1.0);
    let missile_trail_smoke_small = Effect::new_clip(120.0, 200.0, |b: &mut EffectContainer| {
        let intensity = 1.3;
        Draw::color_ca(&b.color, 0.7);
        for i in 0..3 {
            Fx::rand().set_seed((b.id * 2 + i) as i64);
            let len_scl = Fx::rand().random_range(0.5, 1.0);
            let fi = i;
            b.scaled(b.lifetime * len_scl, |e: &mut EffectContainer| {
                Angles::rand_len_vectors_fin(
                    (e.id + fi - 1) as i64,
                    e.fin_interp(&arc_core::math::interp::pow10Out),
                    (2.9 * intensity) as i32,
                    13.0 * intensity,
                    &mut |x: f32, y: f32, _in: f32, _out: f32| {
                        let fout = e.fout_interp(&arc_core::math::interp::pow5Out)
                            * Fx::rand().random_range(0.5, 1.0);
                        let rad = fout * ((2.0 + intensity) * 2.35);
                        Fill::circle(e.x + x, e.y + y, rad);
                        Drawf::light(e.x + x, e.y + y, rad * 2.5, &b.color, 0.5);
                    },
                );
            });
        }
    });
    missile_trail_smoke_small.layer(Layer::bullet - 1.0);
    let neoplasm_splat = Effect::new_clip(400.0, 300.0, |b: &mut EffectContainer| {
        let intensity = 3.0;
        Draw::color_c(&Pal::neoplasm1);
        for i in 0..4 {
            Fx::rand().set_seed((b.id * 2 + i) as i64);
            let len_scl = Fx::rand().random_range(0.5, 1.0);
            let fi = i;
            b.scaled(b.lifetime * len_scl, |e: &mut EffectContainer| {
                Angles::rand_len_vectors_fin(
                    (e.id + fi - 1) as i64,
                    e.fin_interp(&arc_core::math::interp::pow10Out),
                    (5.0 * intensity) as i32,
                    22.0 * intensity,
                    &mut |x: f32, y: f32, _in: f32, _out: f32| {
                        let fout = e.fout_interp(&arc_core::math::interp::pow5Out)
                            * Fx::rand().random_range(0.5, 1.0);
                        let rad = fout * ((2.0 + intensity) * 1.35);
                        Fill::circle(e.x + x, e.y + y, rad);
                        Drawf::light(e.x + x, e.y + y, rad * 2.5, &b.color, 0.5);
                    },
                );
            });
        }
    });
    neoplasm_splat.layer(Layer::bullet - 2.0);
    let scathe_explosion = Effect::new_clip(60.0, 160.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 5.0);
        let circle_rad = 6.0 + e.finpow() * 60.0;
        Lines::circle(e.x, e.y, circle_rad);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..16 {
            let angle = Fx::rand().random(360.0);
            let len_rand = Fx::rand().random_range(0.5, 1.0);
            Tmp::v1().trns(angle, circle_rad);
            for &s in Mathf::signs.iter() {
                Drawf::tri(
                    e.x + Tmp::v1().x,
                    e.y + Tmp::v1().y,
                    e.foutpow() * 40.0,
                    e.fout() * 30.0 * len_rand + 6.0,
                    angle + 90.0 + (s as f32) * 90.0,
                );
            }
        }
    });
    let scathe_explosion_small = Effect::new_clip(40.0, 160.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 4.0);
        let circle_rad = 6.0 + e.finpow() * 40.0;
        Lines::circle(e.x, e.y, circle_rad);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..16 {
            let angle = Fx::rand().random(360.0);
            let len_rand = Fx::rand().random_range(0.5, 1.0);
            Tmp::v1().trns(angle, circle_rad);
            for &s in Mathf::signs.iter() {
                Drawf::tri(
                    e.x + Tmp::v1().x,
                    e.y + Tmp::v1().y,
                    e.foutpow() * 30.0,
                    e.fout() * 25.0 * len_rand + 6.0,
                    angle + 90.0 + (s as f32) * 90.0,
                );
            }
        }
    });
    let scathe_light = Effect::new_clip(60.0, 160.0, |e: &mut EffectContainer| {
        let circle_rad = 6.0 + e.finpow() * 60.0;
        Draw::color_ca(&e.color, e.foutpow());
        Fill::circle(e.x, e.y, circle_rad);
    });
    scathe_light.layer(Layer::bullet + 2.0);
    let scathe_light_small = Effect::new_clip(60.0, 160.0, |e: &mut EffectContainer| {
        let circle_rad = 6.0 + e.finpow() * 40.0;
        Draw::color_ca(&e.color, e.foutpow());
        Fill::circle(e.x, e.y, circle_rad);
    });
    scathe_light_small.layer(Layer::bullet + 2.0);
    let titan_light_small = Effect::new_clip(40.0, 100.0, |e: &mut EffectContainer| {
        let circle_rad = 6.0 + e.finpow() * 20.0;
        Draw::color_ca(&e.color, e.foutpow());
        Fill::circle(e.x, e.y, circle_rad);
    });
    titan_light_small.layer(Layer::bullet + 2.0);
    let scathe_slash = Effect::new_clip(40.0, 160.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        for &s in Mathf::signs.iter() {
            Drawf::tri(
                e.x,
                e.y,
                e.fout() * 25.0,
                e.foutpow() * 66.0 + 6.0,
                e.rotation + (s as f32) * 90.0,
            );
        }
    });
    let dynamic_spikes = Effect::new_clip(40.0, 100.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 2.0);
        let circle_rad = 4.0 + e.finpow() * e.rotation;
        Lines::circle(e.x, e.y, circle_rad);
        for i in 0..4 {
            Drawf::tri(
                e.x,
                e.y,
                6.0,
                e.rotation * 1.5 * e.fout(),
                (i * 90) as f32,
            );
        }
        Draw::color();
        for i in 0..4 {
            Drawf::tri(
                e.x,
                e.y,
                3.0,
                e.rotation * 1.45 / 3.0 * e.fout(),
                (i * 90) as f32,
            );
        }
        Drawf::light(e.x, e.y, circle_rad * 1.6, &Pal::heal, e.fout());
    });
    let green_bomb = Effect::new_clip(40.0, 100.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Lines::stroke(e.fout() * 2.0);
        let circle_rad = 4.0 + e.finpow() * 65.0;
        Lines::circle(e.x, e.y, circle_rad);
        Draw::color_c(&Pal::heal);
        for i in 0..4 {
            Drawf::tri(e.x, e.y, 6.0, 100.0 * e.fout(), (i * 90) as f32);
        }
        Draw::color();
        for i in 0..4 {
            Drawf::tri(e.x, e.y, 3.0, 35.0 * e.fout(), (i * 90) as f32);
        }
        Drawf::light(e.x, e.y, circle_rad * 1.6, &Pal::heal, e.fout());
    });
    let green_laser_charge = Effect::new_clip(80.0, 100.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Lines::stroke(e.fin() * 2.0);
        Lines::circle(e.x, e.y, 4.0 + e.fout() * 100.0);
        Fill::circle(e.x, e.y, e.fin() * 20.0);
        Angles::rand_len_vectors(e.id as i64, 20, 40.0 * e.fout(), |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, e.fin() * 5.0);
            Drawf::light(e.x + x, e.y + y, e.fin() * 15.0, &Pal::heal, 0.7);
        });
        Draw::color();
        Fill::circle(e.x, e.y, e.fin() * 10.0);
        Drawf::light(e.x, e.y, e.fin() * 20.0, &Pal::heal, 0.7);
    });
    green_laser_charge.follow_parent(true);
    green_laser_charge.rot_with_parent(true);
    let green_laser_charge_small = Effect::new_clip(40.0, 100.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Lines::stroke(e.fin() * 2.0);
        Lines::circle(e.x, e.y, e.fout() * 50.0);
    });
    green_laser_charge_small.follow_parent(true);
    green_laser_charge_small.rot_with_parent(true);
    let green_cloud = Effect::new(80.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Angles::rand_len_vectors_fin(
            e.id as i64,
            e.fin(),
            7,
            9.0,
            &mut |x: f32, y: f32, _fin: f32, fout: f32| {
                Fill::circle(e.x + x, e.y + y, 5.0 * fout);
            },
        );
    });
    let heal_wave_dynamic = Effect::new(22.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, 4.0 + e.finpow() * e.rotation);
    });
    let heal_wave = Effect::new(22.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, 4.0 + e.finpow() * 60.0);
    });
    let heal = Effect::new(11.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, 2.0 + e.finpow() * 7.0);
    });
    let dynamic_wave = Effect::new(22.0, |e: &mut EffectContainer| {
        Draw::color_ca(&e.color, 0.7);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, 4.0 + e.finpow() * e.rotation);
    });
    let shield_wave = Effect::new(22.0, |e: &mut EffectContainer| {
        Draw::color_ca(&e.color, 0.7);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, 4.0 + e.finpow() * 60.0);
    });
    let shield_apply = Effect::new(11.0, |e: &mut EffectContainer| {
        Draw::color_ca(&e.color, 0.7);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, 2.0 + e.finpow() * 7.0);
    });
    let disperse_trail = Effect::new(13.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Lines::stroke(0.6 + e.fout() * 1.7);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..2 {
            let rot = e.rotation + Fx::rand().range(15.0) + 180.0;
            Fx::v().trns(rot, Fx::rand().random(e.fin() * 27.0));
            Lines::line_angle(
                e.x + Fx::v().x,
                e.y + Fx::v().y,
                rot,
                e.fout() * Fx::rand().random_range(2.0, 7.0) + 1.5,
            );
        }
    });
    let hit_bullet_small = Effect::new(14.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Pal::lightOrange, e.fin());
        e.scaled(7.0, |s: &mut EffectContainer| {
            Lines::stroke(0.5 + s.fout());
            Lines::circle(e.x, e.y, s.fin() * 5.0);
        });
        Lines::stroke(0.5 + e.fout());
        Angles::rand_len_vectors(e.id as i64, 5, e.fin() * 15.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 3.0 + 1.0);
        });
        Drawf::light(e.x, e.y, 20.0, &Pal::lightOrange, 0.6 * e.fout());
    });
    let hit_bullet_color = Effect::new(14.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        e.scaled(7.0, |s: &mut EffectContainer| {
            Lines::stroke(0.5 + s.fout());
            Lines::circle(e.x, e.y, s.fin() * 5.0);
        });
        Lines::stroke(0.5 + e.fout());
        Angles::rand_len_vectors(e.id as i64, 5, e.fin() * 15.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 3.0 + 1.0);
        });
        Drawf::light(e.x, e.y, 20.0, &e.color, 0.6 * e.fout());
    });
    let hit_squares_color = Effect::new(14.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        e.scaled(7.0, |s: &mut EffectContainer| {
            Lines::stroke(0.5 + s.fout());
            Lines::circle(e.x, e.y, s.fin() * 5.0);
        });
        Lines::stroke(0.5 + e.fout());
        Angles::rand_len_vectors(e.id as i64, 5, e.fin() * 17.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Fill::square_rot(e.x + x, e.y + y, e.fout() * 3.2, ang);
        });
        Drawf::light(e.x, e.y, 20.0, &e.color, 0.6 * e.fout());
    });
    let square_wave_effect = Effect::new_clip(14.0, 40.0, |e: &mut EffectContainer| {
        Fx::rand().set_seed(e.id as i64);
        Draw::color_lerp(
            &Color::white,
            &e.color,
            Fx::rand().random_range(0.8, 1.5) * e.fin(),
        );
        Lines::stroke(Fx::rand().random_range(0.4, 0.8) + e.fout() * 2.0);
        let rot = Fx::rand().random_range(45.0, 180.0) * e.fin();
        let rotation = if (Fx::rand().random_int_range(0, 1) as f32) > 0.5 {
            rot
        } else {
            -rot
        };
        Lines::square_rot(
            e.x,
            e.y,
            e.fin() * Fx::rand().random_range(4.0, 11.0) + 4.0,
            e.rotation + Fx::rand().random(360.0) + rotation,
        );
        Drawf::light(e.x, e.y, 23.0, &e.color, e.fout() * 0.7);
    });
    let hit_fuse = Effect::new(14.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Pal::surge, e.fin());
        e.scaled(7.0, |s: &mut EffectContainer| {
            Lines::stroke(0.5 + s.fout());
            Lines::circle(e.x, e.y, s.fin() * 7.0);
        });
        Lines::stroke(0.5 + e.fout());
        Angles::rand_len_vectors(e.id as i64, 6, e.fin() * 15.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 3.0 + 1.0);
        });
    });
    let hit_bullet_big = Effect::new(13.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Pal::lightOrange, e.fin());
        Lines::stroke(0.5 + e.fout() * 1.5);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            8,
            e.finpow() * 30.0,
            e.rotation,
            50.0,
            |x: f32, y: f32| {
                let ang = Mathf::angle(x, y);
                Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 4.0 + 1.5);
            },
        );
    });
    let hit_flame_small = Effect::new(14.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::lightFlame, &Pal::darkFlame, e.fin());
        Lines::stroke(0.5 + e.fout());
        Angles::rand_len_vectors_angle(
            e.id as i64,
            2,
            1.0 + e.fin() * 15.0,
            e.rotation,
            50.0,
            |x: f32, y: f32| {
                let ang = Mathf::angle(x, y);
                Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 3.0 + 1.0);
            },
        );
    });
    let hit_flame_plasma = Effect::new(14.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Pal::heal, e.fin());
        Lines::stroke(0.5 + e.fout());
        Angles::rand_len_vectors_angle(
            e.id as i64,
            2,
            1.0 + e.fin() * 15.0,
            e.rotation,
            50.0,
            |x: f32, y: f32| {
                let ang = Mathf::angle(x, y);
                Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 3.0 + 1.0);
            },
        );
    });
    let hit_liquid = Effect::new(16.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            5,
            1.0 + e.fin() * 15.0,
            e.rotation,
            60.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 2.0);
            },
        );
    });
    let hit_laser_blast = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 1.5);
        Angles::rand_len_vectors(e.id as i64, 8, e.finpow() * 17.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 4.0 + 1.0);
        });
    });
    let hit_emp_spark = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Lines::stroke(e.fout() * 1.6);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            18,
            e.finpow() * 27.0,
            e.rotation,
            360.0,
            |x: f32, y: f32| {
                let ang = Mathf::angle(x, y);
                Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 6.0 + 1.0);
            },
        );
    });
    let hit_lancer = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::white);
        Lines::stroke(e.fout() * 1.5);
        Angles::rand_len_vectors(e.id as i64, 8, e.finpow() * 17.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 4.0 + 1.0);
        });
    });
    let hit_lancer_low = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::white);
        Lines::stroke(e.fout() * 1.5);
        Angles::rand_len_vectors(e.id as i64, 4, e.finpow() * 17.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 4.0 + 1.0);
        });
    });
    let hit_beam = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 2.0);
        Angles::rand_len_vectors(e.id as i64, 6, e.finpow() * 18.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 4.0 + 1.0);
        });
    });
    let hit_flame_beam = Effect::new(19.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Angles::rand_len_vectors(e.id as i64, 7, e.finpow() * 11.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, e.fout() * 2.0 + 0.5);
        });
    });
    let hit_meltdown = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::meltdownHit);
        Lines::stroke(e.fout() * 2.0);
        Angles::rand_len_vectors(e.id as i64, 6, e.finpow() * 18.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 4.0 + 1.0);
        });
    });
    let hit_melt_heal = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Lines::stroke(e.fout() * 2.0);
        Angles::rand_len_vectors(e.id as i64, 6, e.finpow() * 18.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 4.0 + 1.0);
        });
    });
    let inst_bomb = Effect::new_clip(15.0, 100.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::bulletYellowBack);
        Lines::stroke(e.fout() * 4.0);
        Lines::circle(e.x, e.y, 4.0 + e.finpow() * 20.0);
        for i in 0..4 {
            Drawf::tri(e.x, e.y, 6.0, 80.0 * e.fout(), (i * 90 + 45) as f32);
        }
        Draw::color();
        for i in 0..4 {
            Drawf::tri(e.x, e.y, 3.0, 30.0 * e.fout(), (i * 90 + 45) as f32);
        }
        Drawf::light(e.x, e.y, 150.0, &Pal::bulletYellowBack, 0.9 * e.fout());
    });
    let inst_trail = Effect::new(30.0, |e: &mut EffectContainer| {
        for i in 0..2 {
            Draw::color_c(&if i == 0 {
                Pal::bulletYellowBack
            } else {
                Pal::bulletYellow
            });
            let m = if i == 0 { 1.0 } else { 0.5 };
            let rot = e.rotation + 180.0;
            let w = 15.0 * e.fout() * m;
            Drawf::tri(
                e.x,
                e.y,
                w,
                (30.0 + Mathf::random_seed_range_sym(e.id as i64, 15.0)) * m,
                rot,
            );
            Drawf::tri(e.x, e.y, w, 10.0 * m, rot + 180.0);
        }
        Drawf::light(e.x, e.y, 60.0, &Pal::bulletYellowBack, 0.6 * e.fout());
    });
    let inst_shoot = Effect::new(24.0, |e: &mut EffectContainer| {
        e.scaled(10.0, |b: &mut EffectContainer| {
            Draw::color_lerp(&Color::white, &Pal::bulletYellowBack, b.fin());
            Lines::stroke(b.fout() * 3.0 + 0.2);
            Lines::circle(b.x, b.y, b.fin() * 50.0);
        });
        Draw::color_c(&Pal::bulletYellowBack);
        for &i in Mathf::signs.iter() {
            Drawf::tri(
                e.x,
                e.y,
                13.0 * e.fout(),
                85.0,
                e.rotation + 90.0 * (i as f32),
            );
            Drawf::tri(
                e.x,
                e.y,
                13.0 * e.fout(),
                50.0,
                e.rotation + 20.0 * (i as f32),
            );
        }
        Drawf::light(e.x, e.y, 180.0, &Pal::bulletYellowBack, 0.9 * e.fout());
    });
    let inst_hit = Effect::new_clip(20.0, 200.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::bulletYellowBack);
        for i in 0..2 {
            Draw::color_c(&if i == 0 {
                Pal::bulletYellowBack
            } else {
                Pal::bulletYellow
            });
            let m = if i == 0 { 1.0 } else { 0.5 };
            for j in 0..5 {
                let rot = e.rotation + Mathf::random_seed_range_sym((e.id + j) as i64, 50.0);
                let w = 23.0 * e.fout() * m;
                Drawf::tri(
                    e.x,
                    e.y,
                    w,
                    (80.0 + Mathf::random_seed_range_sym((e.id + j) as i64, 40.0)) * m,
                    rot,
                );
                Drawf::tri(e.x, e.y, w, 20.0 * m, rot + 180.0);
            }
        }
        e.scaled(10.0, |c: &mut EffectContainer| {
            Draw::color_c(&Pal::bulletYellow);
            Lines::stroke(c.fout() * 2.0 + 0.2);
            Lines::circle(e.x, e.y, c.fin() * 30.0);
        });
        e.scaled(12.0, |c: &mut EffectContainer| {
            Draw::color_c(&Pal::bulletYellowBack);
            Angles::rand_len_vectors_angle(
                e.id as i64,
                25,
                5.0 + e.fin() * 80.0,
                e.rotation,
                60.0,
                |x: f32, y: f32| {
                    Fill::square_rot(e.x + x, e.y + y, c.fout() * 3.0, 45.0);
                },
            );
        });
    });
    let hit_laser = Effect::new(8.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Pal::heal, e.fin());
        Lines::stroke(0.5 + e.fout());
        Lines::circle(e.x, e.y, e.fin() * 5.0);
        Drawf::light(e.x, e.y, 23.0, &Pal::heal, e.fout() * 0.7);
    });
    let hit_laser_color = Effect::new(8.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Lines::stroke(0.5 + e.fout());
        Lines::circle(e.x, e.y, e.fin() * 5.0);
        Drawf::light(e.x, e.y, 23.0, &e.color, e.fout() * 0.7);
    });
    let despawn = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::lighterOrange, &Color::gray, e.fin());
        Lines::stroke(e.fout());
        Angles::rand_len_vectors_angle(
            e.id as i64,
            7,
            e.fin() * 7.0,
            e.rotation,
            40.0,
            |x: f32, y: f32| {
                let ang = Mathf::angle(x, y);
                Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 2.0 + 1.0);
            },
        );
    });
    let air_bubble = Effect::new(100.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 1, e.fin() * 12.0, |x: f32, y: f32| {
            let renderer = Vars::renderer();
            let bubbles = renderer.bubbles.borrow();
            let len = bubbles.len() as i32;
            Draw::rect_region(
                &bubbles[(((len as f32) * Mathf::curve_margin2(e.fin(), 0.11, 0.06)) as i32).min(len - 1) as usize],
                e.x + x,
                e.y + y,
            );
        });
    });
    air_bubble.layer(Layer::flyingUnitLow + 1.0);
    let flak_explosion = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::bulletYellow);
        e.scaled(6.0, |i: &mut EffectContainer| {
            Lines::stroke(3.0 * i.fout());
            Lines::circle(e.x, e.y, 3.0 + i.fin() * 10.0);
        });
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(
            e.id as i64,
            5,
            2.0 + 23.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 3.0 + 0.5);
            },
        );
        Draw::color_c(&Pal::lighterOrange);
        Lines::stroke(e.fout());
        Angles::rand_len_vectors(
            (e.id + 1) as i64,
            4,
            1.0 + 23.0 * e.finpow(),
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), 1.0 + e.fout() * 3.0);
            },
        );
        Drawf::light(e.x, e.y, 50.0, &Pal::lighterOrange, 0.8 * e.fout());
    });
    let plastic_explosion = Effect::new(24.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::plastaniumFront);
        e.scaled(7.0, |i: &mut EffectContainer| {
            Lines::stroke(3.0 * i.fout());
            Lines::circle(e.x, e.y, 3.0 + i.fin() * 24.0);
        });
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(
            e.id as i64,
            7,
            2.0 + 28.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 4.0 + 0.5);
            },
        );
        Draw::color_c(&Pal::plastaniumBack);
        Lines::stroke(e.fout());
        Angles::rand_len_vectors(
            (e.id + 1) as i64,
            4,
            1.0 + 25.0 * e.finpow(),
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), 1.0 + e.fout() * 3.0);
            },
        );
        Drawf::light(e.x, e.y, 50.0, &Pal::plastaniumBack, 0.8 * e.fout());
    });
    let plastic_explosion_flak = Effect::new(28.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::plastaniumFront);
        e.scaled(7.0, |i: &mut EffectContainer| {
            Lines::stroke(3.0 * i.fout());
            Lines::circle(e.x, e.y, 3.0 + i.fin() * 34.0);
        });
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(
            e.id as i64,
            7,
            2.0 + 30.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 4.0 + 0.5);
            },
        );
        Draw::color_c(&Pal::plastaniumBack);
        Lines::stroke(e.fout());
        Angles::rand_len_vectors(
            (e.id + 1) as i64,
            4,
            1.0 + 30.0 * e.finpow(),
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), 1.0 + e.fout() * 3.0);
            },
        );
    });
    let blast_explosion = Effect::new(22.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::missileYellow);
        e.scaled(6.0, |i: &mut EffectContainer| {
            Lines::stroke(3.0 * i.fout());
            Lines::circle(e.x, e.y, 3.0 + i.fin() * 15.0);
        });
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(
            e.id as i64,
            5,
            2.0 + 23.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 4.0 + 0.5);
            },
        );
        Draw::color_c(&Pal::missileYellowBack);
        Lines::stroke(e.fout());
        Angles::rand_len_vectors(
            (e.id + 1) as i64,
            4,
            1.0 + 23.0 * e.finpow(),
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), 1.0 + e.fout() * 3.0);
            },
        );
        Drawf::light(e.x, e.y, 45.0, &Pal::missileYellowBack, 0.8 * e.fout());
    });
    let sap_explosion = Effect::new(25.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::sapBullet);
        e.scaled(6.0, |i: &mut EffectContainer| {
            Lines::stroke(3.0 * i.fout());
            Lines::circle(e.x, e.y, 3.0 + i.fin() * 80.0);
        });
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(
            e.id as i64,
            9,
            2.0 + 70.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 4.0 + 0.5);
            },
        );
        Draw::color_c(&Pal::sapBulletBack);
        Lines::stroke(e.fout());
        Angles::rand_len_vectors(
            (e.id + 1) as i64,
            8,
            1.0 + 60.0 * e.finpow(),
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), 1.0 + e.fout() * 3.0);
            },
        );
        Drawf::light(e.x, e.y, 90.0, &Pal::sapBulletBack, 0.8 * e.fout());
    });
    let massive_explosion = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::missileYellow);
        e.scaled(7.0, |i: &mut EffectContainer| {
            Lines::stroke(3.0 * i.fout());
            Lines::circle(e.x, e.y, 4.0 + i.fin() * 30.0);
        });
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(
            e.id as i64,
            8,
            2.0 + 30.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 4.0 + 0.5);
            },
        );
        Draw::color_c(&Pal::missileYellowBack);
        Lines::stroke(e.fout());
        Angles::rand_len_vectors(
            (e.id + 1) as i64,
            6,
            1.0 + 29.0 * e.finpow(),
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), 1.0 + e.fout() * 4.0);
            },
        );
        Drawf::light(e.x, e.y, 50.0, &Pal::missileYellowBack, 0.8 * e.fout());
    });
    let artillery_trail = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Fill::circle(e.x, e.y, e.rotation * e.fout());
    });
    artillery_trail.layer(Layer::bullet - 0.01);
    let incend_trail = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::lightOrange);
        Fill::circle(e.x, e.y, e.rotation * e.fout());
    });
    let missile_trail = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Fill::circle(e.x, e.y, e.rotation * e.fout());
    });
    missile_trail.layer(Layer::bullet - 0.001);
    //below bullets
    let missile_trail_short = Effect::new(22.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Fill::circle(e.x, e.y, e.rotation * e.fout());
    });
    missile_trail_short.layer(Layer::bullet - 0.001);
    let bullet_spark_smoke_trail_small = Effect::new(28.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..3 {
            let len = Fx::rand().random_range(0.3, 0.8);
            let angle = Fx::rand().random(360.0);
            Tmp::v1().trns(angle, e.fin() * 10.0 * len);
            let alpha = 0.4 - (e.fin() - 0.5).abs() * 1.5;
            Draw::alpha(Fx::rand().random_range(alpha, alpha * 2.0));
            Fill::circle(e.x + Tmp::v1().x, e.y + Tmp::v1().y, 0.4 + e.fout() * 3.5);
        }
        {
            let mut s = 0;
            while s < Fx::rand().random_int_range(0, 2) {
                {
                    let len = Fx::rand().random_range(0.5, 1.2);
                    let angle = Fx::rand().random(360.0);
                    Tmp::v2().trns(angle, e.fin() * 10.0 * len);
                    Draw::color_lerp(&Pal::surge, &Color::white, e.fin());
                    Draw::alpha(e.fout() * 0.9);
                    Lines::stroke(1.5 * e.fout());
                    Lines::line_angle(
                        e.x + Tmp::v2().x,
                        e.y + Tmp::v2().y,
                        angle,
                        2.5 + 3.0 * e.fout(),
                    );
                }
                s += 1;
            }
        }
    });
    let color_trail = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Fill::circle(e.x, e.y, e.rotation * e.fout());
    });
    let absorb = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::accent);
        Lines::stroke(2.0 * e.fout());
        Lines::circle(e.x, e.y, 5.0 * e.fout());
    });
    let force_shrink = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_ca(&e.color, e.fout());
        if Vars::renderer().animate_shields.get() {
            Fill::poly(e.x, e.y, 6, e.rotation * e.fout());
        } else {
            Lines::stroke(1.5);
            Draw::alpha(0.09);
            Fill::poly(e.x, e.y, 6, e.rotation * e.fout());
            Draw::alpha(1.0);
            Lines::poly(e.x, e.y, 6, e.rotation * e.fout());
        }
    });
    force_shrink.layer(Layer::shields);
    let flak_explosion_big = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::bulletYellowBack);
        e.scaled(6.0, |i: &mut EffectContainer| {
            Lines::stroke(3.0 * i.fout());
            Lines::circle(e.x, e.y, 3.0 + i.fin() * 25.0);
        });
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(
            e.id as i64,
            6,
            2.0 + 23.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 4.0 + 0.5);
            },
        );
        Draw::color_c(&Pal::bulletYellow);
        Lines::stroke(e.fout());
        Angles::rand_len_vectors(
            (e.id + 1) as i64,
            4,
            1.0 + 23.0 * e.finpow(),
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), 1.0 + e.fout() * 3.0);
            },
        );
        Drawf::light(e.x, e.y, 60.0, &Pal::bulletYellowBack, 0.7 * e.fout());
    });
    let burning = Effect::new(35.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::lightFlame, &Pal::darkFlame, e.fin());
        Angles::rand_len_vectors(e.id as i64, 3, 2.0 + e.fin() * 7.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, 0.1 + e.fout() * 1.4);
        });
    });
    let fire_remove = Effect::new(70.0, |e: &mut EffectContainer| {
        let regions = crate::entities::comp::fire_comp::FireComp::regions().borrow();
        if regions[0].is_none() {
            return;
        }
        Draw::alpha(e.fout());
        let frames = crate::entities::comp::fire_comp::FireComp::frames;
        Draw::rect_region(
            regions[(((e.rotation + e.fin() * frames as f32) as i32) % frames) as usize].as_ref().unwrap(),
            e.x + Mathf::random_seed_range_sym((e.y as i32) as i64, 2.0),
            e.y + Mathf::random_seed_range_sym((e.x as i32) as i64, 2.0),
        );
        Drawf::light(
            e.x,
            e.y,
            50.0 + Mathf::absin_time(5.0, 5.0),
            &Pal::lightFlame,
            0.6 * e.fout(),
        );
    });
    let fire = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::lightFlame, &Pal::darkFlame, e.fin());
        Angles::rand_len_vectors(e.id as i64, 2, 2.0 + e.fin() * 9.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, 0.2 + e.fslope() * 1.5);
        });
        Draw::color();
        Drawf::light(e.x, e.y, 20.0 * e.fslope(), &Pal::lightFlame, 0.5);
    });
    let fire_hit = Effect::new(35.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::lightFlame, &Pal::darkFlame, e.fin());
        Angles::rand_len_vectors(e.id as i64, 3, 2.0 + e.fin() * 10.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, 0.2 + e.fout() * 1.6);
        });
        Draw::color();
    });
    let fire_smoke = Effect::new(35.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(e.id as i64, 1, 2.0 + e.fin() * 7.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, 0.2 + e.fslope() * 1.5);
        });
    });
    //TODO needs a lot of work
    let neoplasm_heal = Effect::new(120.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::neoplasm1, &Pal::neoplasm2, e.fin());
        Angles::rand_len_vectors(e.id as i64, 1, e.fin() * 3.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, 0.2 + e.fslope() * 2.0);
        });
    });
    neoplasm_heal.follow_parent(true);
    neoplasm_heal.rot_with_parent(true);
    neoplasm_heal.layer(Layer::bullet - 2.0);
    let steam = Effect::new(35.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::lightGray);
        Angles::rand_len_vectors(e.id as i64, 2, 2.0 + e.fin() * 7.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, 0.2 + e.fslope() * 1.5);
        });
    });
    let vent_steam = Effect::new(140.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Pal::vent2, e.fin());
        Draw::alpha(e.fslope() * 0.78);
        let length = 3.0 + e.finpow() * 10.0;
        Fx::rand().set_seed(e.id as i64);
        {
            let mut i = 0;
            while i < Fx::rand().random_int_range(3, 5) {
                {
                    Fx::v().trns(Fx::rand().random(360.0), Fx::rand().random(length));
                    Fill::circle(
                        e.x + Fx::v().x,
                        e.y + Fx::v().y,
                        Fx::rand().random_range(1.2, 3.5) + e.fslope() * 1.1,
                    );
                }
                i += 1;
            }
        }
    });
    vent_steam.layer(Layer::darkness - 1.0);
    let drill_steam = Effect::new(220.0, |e: &mut EffectContainer| {
        let length = 3.0 + e.finpow() * 20.0;
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..13 {
            Fx::v().trns(Fx::rand().random(360.0), Fx::rand().random(length));
            let sizer = Fx::rand().random_range(1.3, 3.7);
            e.scaled(
                e.lifetime * Fx::rand().random_range(0.5, 1.0),
                |b: &mut EffectContainer| {
                    Draw::color_ca(&Color::gray, b.fslope() * 0.93);
                    Fill::circle(e.x + Fx::v().x, e.y + Fx::v().y, sizer + b.fslope() * 1.2);
                },
            );
        }
    });
    drill_steam.start_delay(30.0);
    let flux_vapor = Effect::new(140.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Draw::alpha(e.fout() * 0.7);
        Angles::rand_len_vectors(
            e.id as i64,
            2,
            3.0 + e.finpow() * 10.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, 0.6 + e.fin() * 5.0);
            },
        );
    });
    flux_vapor.layer(Layer::bullet - 1.0);
    let corrosion_vapor = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Draw::alpha(arc_core::math::interp::pow2Out.apply(e.fslope()) * 0.5);
        Angles::rand_len_vectors(
            e.id as i64,
            2,
            8.0 + e.finpow() * 3.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, 3.0);
            },
        );
    });
    let vapor = Effect::new(110.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Draw::alpha(e.fout());
        Angles::rand_len_vectors(
            e.id as i64,
            3,
            2.0 + e.finpow() * 11.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, 0.6 + e.fin() * 5.0);
            },
        );
    });
    let vapor_small = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Draw::alpha(e.fout());
        Angles::rand_len_vectors(
            e.id as i64,
            4,
            2.0 + e.finpow() * 5.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, 1.0 + e.fin() * 4.0);
            },
        );
    });
    let fireballsmoke = Effect::new(25.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(e.id as i64, 1, 2.0 + e.fin() * 7.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, 0.2 + e.fout() * 1.5);
        });
    });
    let ballfire = Effect::new(25.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::lightFlame, &Pal::darkFlame, e.fin());
        Angles::rand_len_vectors(e.id as i64, 2, 2.0 + e.fin() * 7.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, 0.2 + e.fout() * 1.5);
        });
    });
    let freezing = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_c(&crate::content::liquids::Liquids::cryofluid().color.get());
        Angles::rand_len_vectors(e.id as i64, 2, 1.0 + e.fin() * 2.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, e.fout() * 1.2);
        });
    });
    let melting = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_lerp(
            &crate::content::liquids::Liquids::slag().color.get(),
            &Color::white,
            e.fout() / 5.0 + Mathf::random_seed_range_sym(e.id as i64, 0.12),
        );
        Angles::rand_len_vectors(e.id as i64, 2, 1.0 + e.fin() * 3.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, 0.2 + e.fout() * 1.2);
        });
    });
    let wet = Effect::new(80.0, |e: &mut EffectContainer| {
        Draw::color_c(&crate::content::liquids::Liquids::water().color.get());
        Draw::alpha(Mathf::clamp01(e.fin() * 2.0));
        Fill::circle(e.x, e.y, e.fout());
    });
    let muddy = Effect::new(80.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::muddy);
        Draw::alpha(Mathf::clamp01(e.fin() * 2.0));
        Fill::circle(e.x, e.y, e.fout());
    });
    let sapped = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::sap);
        Angles::rand_len_vectors(e.id as i64, 2, 1.0 + e.fin() * 2.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fslope() * 1.1, 45.0);
        });
    });
    let electrified = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Angles::rand_len_vectors(e.id as i64, 2, 1.0 + e.fin() * 2.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fslope() * 1.1, 45.0);
        });
    });
    let spore_slowed = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::spore);
        Fill::circle(e.x, e.y, e.fslope() * 1.1);
    });
    let oily = Effect::new(42.0, |e: &mut EffectContainer| {
        Draw::color_c(&crate::content::liquids::Liquids::oil().color.get());
        Angles::rand_len_vectors(e.id as i64, 2, 1.0 + e.fin() * 2.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, e.fout());
        });
    });
    let overdriven = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Angles::rand_len_vectors(e.id as i64, 2, 1.0 + e.fin() * 2.0, |x: f32, y: f32| {
            Fill::square(e.x + x, e.y + y, e.fout() * 2.3 + 0.5);
        });
    });
    let overclocked = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Fill::square_rot(e.x, e.y, e.fslope() * 2.0, 45.0);
    });
    let drop_item = Effect::new(20.0, |e: &mut EffectContainer| {
        let length = 20.0 * e.finpow();
        let size = 7.0 * e.fout();
        let Some(item) = e.data::<Item>() else {
            return;
        };
        Draw::rect_wh(
            &item.full_icon.borrow().clone().unwrap(),
            e.x + Angles::trnsx(e.rotation, length),
            e.y + Angles::trnsy(e.rotation, length),
            size,
            size,
        );
    });
    let shockwave = Effect::new_clip(10.0, 80.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Color::lightGray, e.fin());
        Lines::stroke(e.fout() * 2.0 + 0.2);
        Lines::circle(e.x, e.y, e.fin() * 28.0);
    });
    let shockwave_smaller = Effect::new_clip(9.0, 80.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Color::lightGray, e.fin());
        Lines::stroke(e.fout() * 2.0 + 0.2);
        Lines::circle(e.x, e.y, e.fin() * 22.0);
    });
    let big_shockwave = Effect::new_clip(10.0, 80.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Color::lightGray, e.fin());
        Lines::stroke(e.fout() * 3.0);
        Lines::circle(e.x, e.y, e.fin() * 50.0);
    });
    let spawn_shockwave = Effect::new_clip(20.0, 400.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Color::lightGray, e.fin());
        Lines::stroke(e.fout() * 3.0 + 0.5);
        Lines::circle(e.x, e.y, e.fin() * (e.rotation + 50.0));
    });
    let pod_land_shockwave = Effect::new_clip(12.0, 80.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::accent);
        Lines::stroke(e.fout() * 2.0 + 0.2);
        Lines::circle(e.x, e.y, e.fin() * 26.0);
    });
    let explosion = Effect::new(30.0, |e: &mut EffectContainer| {
        e.scaled(7.0, |i: &mut EffectContainer| {
            Lines::stroke(3.0 * i.fout());
            Lines::circle(e.x, e.y, 3.0 + i.fin() * 10.0);
        });
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(
            e.id as i64,
            6,
            2.0 + 19.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 3.0 + 0.5);
                Fill::circle(e.x + x / 2.0, e.y + y / 2.0, e.fout());
            },
        );
        Draw::color_3(
            &Pal::lighterOrange,
            &Pal::lightOrange,
            &Color::gray,
            e.fin(),
        );
        Lines::stroke(1.5 * e.fout());
        Angles::rand_len_vectors(
            (e.id + 1) as i64,
            8,
            1.0 + 23.0 * e.finpow(),
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), 1.0 + e.fout() * 3.0);
            },
        );
    });
    let dynamic_explosion = Effect::new_clip(30.0, 500.0, |b: &mut EffectContainer| {
        let intensity = b.rotation;
        let base_lifetime = 26.0 + intensity * 15.0;
        b.lifetime = 43.0 + intensity * 35.0;
        Draw::color_c(&Color::gray);
        Draw::alpha(0.9);
        for i in 0..4 {
            Fx::rand().set_seed((b.id * 2 + i) as i64);
            let len_scl = Fx::rand().random_range(0.4, 1.0);
            let fi = i;
            b.scaled(b.lifetime * len_scl, |e: &mut EffectContainer| {
                Angles::rand_len_vectors_fin(
                    (e.id + fi - 1) as i64,
                    e.fin_interp(&arc_core::math::interp::pow10Out),
                    (3.0 * intensity) as i32,
                    14.0 * intensity,
                    &mut |x: f32, y: f32, _in: f32, _out: f32| {
                        let fout = e.fout_interp(&arc_core::math::interp::pow5Out)
                            * Fx::rand().random_range(0.5, 1.0);
                        Fill::circle(e.x + x, e.y + y, fout * ((2.0 + intensity) * 1.8));
                    },
                );
            });
        }
        b.scaled(base_lifetime, |e: &mut EffectContainer| {
            e.scaled(5.0 + intensity * 2.5, |i: &mut EffectContainer| {
                Lines::stroke((3.1 + intensity / 5.0) * i.fout());
                Lines::circle(e.x, e.y, (3.0 + i.fin() * 14.0) * intensity);
                Drawf::light(
                    e.x,
                    e.y,
                    i.fin() * 14.0 * 2.0 * intensity,
                    &Color::white,
                    0.9 * e.fout(),
                );
            });
            Draw::color_3(
                &Pal::lighterOrange,
                &Pal::lightOrange,
                &Color::gray,
                e.fin(),
            );
            Lines::stroke((1.7 * e.fout()) * (1.0 + (intensity - 1.0) / 2.0));
            Draw::z(Layer::effect + 0.001);
            Angles::rand_len_vectors_fin(
                (e.id + 1) as i64,
                e.finpow() + 0.001,
                (9.0 * intensity) as i32,
                40.0 * intensity,
                &mut |x: f32, y: f32, _in: f32, out: f32| {
                    Lines::line_angle(
                        e.x + x,
                        e.y + y,
                        Mathf::angle(x, y),
                        1.0 + out * 4.0 * (3.0 + intensity),
                    );
                    Drawf::light(
                        e.x + x,
                        e.y + y,
                        (out * 4.0 * (3.0 + intensity)) * 3.5,
                        &Draw::get_color(),
                        0.8,
                    );
                },
            );
        });
    });
    let reactor_explosion = Effect::new_clip(30.0, 500.0, |b: &mut EffectContainer| {
        let intensity = 6.8;
        let base_lifetime = 25.0 + intensity * 11.0;
        b.lifetime = 50.0 + intensity * 65.0;
        Draw::color_c(&Pal::reactorPurple2);
        Draw::alpha(0.7);
        for i in 0..4 {
            Fx::rand().set_seed((b.id * 2 + i) as i64);
            let len_scl = Fx::rand().random_range(0.4, 1.0);
            let fi = i;
            b.scaled(b.lifetime * len_scl, |e: &mut EffectContainer| {
                Angles::rand_len_vectors_fin(
                    (e.id + fi - 1) as i64,
                    e.fin_interp(&arc_core::math::interp::pow10Out),
                    (2.9 * intensity) as i32,
                    22.0 * intensity,
                    &mut |x: f32, y: f32, _in: f32, _out: f32| {
                        let fout = e.fout_interp(&arc_core::math::interp::pow5Out)
                            * Fx::rand().random_range(0.5, 1.0);
                        let rad = fout * ((2.0 + intensity) * 2.35);
                        Fill::circle(e.x + x, e.y + y, rad);
                        Drawf::light(e.x + x, e.y + y, rad * 2.5, &Pal::reactorPurple, 0.5);
                    },
                );
            });
        }
        b.scaled(base_lifetime, |e: &mut EffectContainer| {
            Draw::color();
            e.scaled(5.0 + intensity * 2.0, |i: &mut EffectContainer| {
                Lines::stroke((3.1 + intensity / 5.0) * i.fout());
                Lines::circle(e.x, e.y, (3.0 + i.fin() * 14.0) * intensity);
                Drawf::light(
                    e.x,
                    e.y,
                    i.fin() * 14.0 * 2.0 * intensity,
                    &Color::white,
                    0.9 * e.fout(),
                );
            });
            Draw::color_lerp(&Pal::lighterOrange, &Pal::reactorPurple, e.fin());
            Lines::stroke(2.0 * e.fout());
            Draw::z(Layer::effect + 0.001);
            Angles::rand_len_vectors_fin(
                (e.id + 1) as i64,
                e.finpow() + 0.001,
                (8.0 * intensity) as i32,
                28.0 * intensity,
                &mut |x: f32, y: f32, _in: f32, out: f32| {
                    Lines::line_angle(
                        e.x + x,
                        e.y + y,
                        Mathf::angle(x, y),
                        1.0 + out * 4.0 * (4.0 + intensity),
                    );
                    Drawf::light(
                        e.x + x,
                        e.y + y,
                        (out * 4.0 * (3.0 + intensity)) * 3.5,
                        &Draw::get_color(),
                        0.8,
                    );
                },
            );
        });
    });
    let impact_reactor_explosion = Effect::new_clip(30.0, 500.0, |b: &mut EffectContainer| {
        let intensity = 8.0;
        let base_lifetime = 25.0 + intensity * 15.0;
        b.lifetime = 50.0 + intensity * 64.0;
        Draw::color_c(&Pal::lighterOrange);
        Draw::alpha(0.8);
        for i in 0..5 {
            Fx::rand().set_seed((b.id * 2 + i) as i64);
            let len_scl = Fx::rand().random_range(0.25, 1.0);
            let fi = i;
            b.scaled(b.lifetime * len_scl, |e: &mut EffectContainer| {
                Angles::rand_len_vectors_fin(
                    (e.id + fi - 1) as i64,
                    e.fin_interp(&arc_core::math::interp::pow10Out),
                    (2.8 * intensity) as i32,
                    25.0 * intensity,
                    &mut |x: f32, y: f32, _in: f32, _out: f32| {
                        let fout = e.fout_interp(&arc_core::math::interp::pow5Out)
                            * Fx::rand().random_range(0.5, 1.0);
                        let rad = fout * ((2.0 + intensity) * 2.35);
                        Fill::circle(e.x + x, e.y + y, rad);
                        Drawf::light(e.x + x, e.y + y, rad * 2.6, &Pal::lighterOrange, 0.7);
                    },
                );
            });
        }
        b.scaled(base_lifetime, |e: &mut EffectContainer| {
            Draw::color();
            e.scaled(5.0 + intensity * 2.0, |i: &mut EffectContainer| {
                Lines::stroke((3.1 + intensity / 5.0) * i.fout());
                Lines::circle(e.x, e.y, (3.0 + i.fin() * 14.0) * intensity);
                Drawf::light(
                    e.x,
                    e.y,
                    i.fin() * 14.0 * 2.0 * intensity,
                    &Color::white,
                    0.9 * e.fout(),
                );
            });
            Draw::color_lerp(&Color::white, &Pal::lighterOrange, e.fin());
            Lines::stroke(2.0 * e.fout());
            Draw::z(Layer::effect + 0.001);
            Angles::rand_len_vectors_fin(
                (e.id + 1) as i64,
                e.finpow() + 0.001,
                (8.0 * intensity) as i32,
                30.0 * intensity,
                &mut |x: f32, y: f32, _in: f32, out: f32| {
                    Lines::line_angle(
                        e.x + x,
                        e.y + y,
                        Mathf::angle(x, y),
                        1.0 + out * 4.0 * (4.0 + intensity),
                    );
                    Drawf::light(
                        e.x + x,
                        e.y + y,
                        (out * 4.0 * (3.0 + intensity)) * 3.5,
                        &Draw::get_color(),
                        0.8,
                    );
                },
            );
        });
    });
    let block_explosion_smoke = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::gray);
        Angles::rand_len_vectors(
            e.id as i64,
            6,
            4.0 + 30.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 3.0);
                Fill::circle(e.x + x / 2.0, e.y + y / 2.0, e.fout());
            },
        );
    });
    let steam_cool_smoke = Effect::new(35.0, |e: &mut EffectContainer| {
        Draw::color_lerp(
            &Pal::water,
            &Color::lightGray,
            e.fin_interp(&arc_core::math::interp::pow2Out),
        );
        Draw::alpha(e.fout_interp(&arc_core::math::interp::pow3Out));
        Angles::rand_len_vectors_angle(
            e.id as i64,
            4,
            e.finpow() * 7.0,
            e.rotation,
            30.0,
            |x: f32, y: f32| {
                Fill::circle(
                    e.x + x,
                    e.y + y,
                    arc_core::math::mathf::java_fmax(
                        e.fout(),
                        arc_core::math::mathf::java_fmin(1.0, e.fin() * 8.0),
                    ) * 2.8,
                );
            },
        );
    });
    let smoke_puff = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Angles::rand_len_vectors(
            e.id as i64,
            6,
            4.0 + 30.0 * e.finpow(),
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 3.0);
                Fill::circle(e.x + x / 2.0, e.y + y / 2.0, e.fout());
            },
        );
    });
    let shoot_small = Effect::new(8.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::lighterOrange, &Pal::lightOrange, e.fin());
        let w = 1.0 + 5.0 * e.fout();
        Drawf::tri(e.x, e.y, w, 15.0 * e.fout(), e.rotation);
        Drawf::tri(e.x, e.y, w, 3.0 * e.fout(), e.rotation + 180.0);
    });
    let shoot_small_color = Effect::new(8.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Color::gray, e.fin());
        let w = 1.0 + 5.0 * e.fout();
        Drawf::tri(e.x, e.y, w, 15.0 * e.fout(), e.rotation);
        Drawf::tri(e.x, e.y, w, 3.0 * e.fout(), e.rotation + 180.0);
    });
    let shoot_heal = Effect::new(8.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        let w = 1.0 + 5.0 * e.fout();
        Drawf::tri(e.x, e.y, w, 17.0 * e.fout(), e.rotation);
        Drawf::tri(e.x, e.y, w, 4.0 * e.fout(), e.rotation + 180.0);
    });
    let shoot_heal_yellow = Effect::new(8.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::lightTrail);
        let w = 1.0 + 5.0 * e.fout();
        Drawf::tri(e.x, e.y, w, 17.0 * e.fout(), e.rotation);
        Drawf::tri(e.x, e.y, w, 4.0 * e.fout(), e.rotation + 180.0);
    });
    let shoot_small_smoke = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_3(
            &Pal::lighterOrange,
            &Color::lightGray,
            &Color::gray,
            e.fin(),
        );
        Angles::rand_len_vectors_angle(
            e.id as i64,
            5,
            e.finpow() * 6.0,
            e.rotation,
            20.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 1.5);
            },
        );
    });
    let shoot_big = Effect::new(9.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::lighterOrange, &Pal::lightOrange, e.fin());
        let w = 1.2 + 7.0 * e.fout();
        Drawf::tri(e.x, e.y, w, 25.0 * e.fout(), e.rotation);
        Drawf::tri(e.x, e.y, w, 4.0 * e.fout(), e.rotation + 180.0);
    });
    let shoot_big2 = Effect::new(10.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::lightOrange, &Color::gray, e.fin());
        let w = 1.2 + 8.0 * e.fout();
        Drawf::tri(e.x, e.y, w, 29.0 * e.fout(), e.rotation);
        Drawf::tri(e.x, e.y, w, 5.0 * e.fout(), e.rotation + 180.0);
    });
    let shoot_big_color = Effect::new(11.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Color::gray, e.fin());
        let w = 1.2 + 9.0 * e.fout();
        Drawf::tri(e.x, e.y, w, 32.0 * e.fout(), e.rotation);
        Drawf::tri(e.x, e.y, w, 3.0 * e.fout(), e.rotation + 180.0);
    });
    let shoot_scepter_secondary = Effect::new(4.0, |e: &mut EffectContainer| {
        let w = 1.2 + 7.0 * e.fout();
        for &i in Mathf::signs.iter() {
            Draw::color_lerp(&Pal::bulletYellow, &Pal::bulletYellowBack, e.fout() * 1.5);
            Drawf::tri(
                e.x,
                e.y,
                w,
                10.0 + e.fout() * 2.0,
                e.rotation + (i as f32) * 90.0,
            );
        }
        Draw::color_lerp(&Pal::bulletYellow, &Pal::bulletYellowBack, e.fout() * 0.5);
        Drawf::tri(e.x, e.y, w, 15.0 * e.fout(), e.rotation);
        Drawf::tri(e.x, e.y, w, 3.0 * e.fout(), e.rotation + 180.0);
    });
    shoot_scepter_secondary.layer(Layer::effect + 1.0);
    let shoot_quell_pulse = Effect::new(40.0, |e: &mut EffectContainer| {
        Fx::rand().set_seed(e.id as i64);
        let rand_size = 0.1;
        let fout = e.fout() * Fx::rand().random_range(1.0 - rand_size, 1.0);
        let _fin = e.fin() * Fx::rand().random_range(1.0 - rand_size, 1.0);
        let core_radius = 30.0 * e.fout_interp(&arc_core::math::interp::smooth2);
        let core_color = Tmp::c1().set_color(&e.color).mul_f(0.8);
        let edge_color = e.color;
        e.scaled(10.0, |i: &mut EffectContainer| {
            Lines::stroke(4.0 * i.fout());
            Lines::circle(e.x, e.y, 2.0 + i.fin() * 40.0);
        });
        let count = 8;
        for i in 0..count {
            let t = ((i as f32) + 1.0) / (count as f32);
            let _radius = core_radius + 5.0;
            Draw::color_c(Tmp::c1().set_color(core_color).mul_f(1.0 + fout / 8.0));
            Draw::alpha(Mathf::pow(1.0 - t, 2.5) * fout * 0.5);
            Fill::circle(
                e.x,
                e.y,
                Mathf::lerp(core_radius * 0.6, core_radius * 1.7, t),
            );
        }
        Draw::color_c(Tmp::c1().set_color(&edge_color).mul_f(1.2));
        e.scaled(fout * 0.8, |i: &mut EffectContainer| {
            Lines::stroke(3.0 * i.fout());
            Lines::circle(e.x, e.y, core_radius * 0.6);
        });
        Draw::color_c(core_color);
        Draw::alpha(0.5 * e.fout_interp(&arc_core::math::interp::smooth) + 0.8);
        Lines::stroke(e.fout_interp(&arc_core::math::interp::pow2InInverse) * 3.0);
        let circle_rad = e.finpow() * 28.0;
        Lines::circle(e.x, e.y, circle_rad);
        Lines::stroke(e.fout_interp(&arc_core::math::interp::smooth) * 3.0);
        for _i in 0..9 {
            let angle = Fx::rand().random(360.0);
            let len_rand = Fx::rand().random_range(0.5, 1.2);
            Tmp::v1().trns(angle, circle_rad);
            for &s in Mathf::signs.iter() {
                Drawf::tri(
                    e.x + Tmp::v1().x,
                    e.y + Tmp::v1().y,
                    e.fout() * 10.0,
                    e.fout() * 10.0 * len_rand + 8.0,
                    angle + 90.0 + (s as f32) * 90.0,
                );
            }
        }
        Draw::color_c(&edge_color);
        Draw::alpha(e.fout_interp(&arc_core::math::interp::pow2InInverse) + 0.5);
        {
            let mut i = 0;
            while i < Fx::rand().random_int_range(8, 13) {
                {
                    let random_pos = Fx::rand().random_range(0.9, 1.1);
                    let angle = Fx::rand().random(360.0);
                    let len = Fx::rand().random_range(0.7, 1.3) * 10.0 + fout * 2.0;
                    let width = Fx::rand().random_range(1.0, 4.0) * 1.5 * fout + 1.0;
                    let dist = 8.0 + core_radius * Fx::rand().random_range(0.8, 1.4);
                    Tmp::v1().trns(angle, circle_rad);
                    for &s in Mathf::signs.iter() {
                        Drawf::tri(
                            e.x + Angles::trnsx(angle, dist) - Tmp::v1().x / 2.0,
                            e.y + Angles::trnsy(angle, dist) * random_pos
                                - Tmp::v1().y * random_pos / 2.0,
                            width,
                            len,
                            angle + 90.0 + (s as f32) * 90.0,
                        );
                    }
                }
                i += 1;
            }
        }
        Draw::reset();
    });
    let shoot_titan = Effect::new(10.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::lightOrange, &e.color, e.fin());
        let w = 1.3 + 10.0 * e.fout();
        Drawf::tri(e.x, e.y, w, 35.0 * e.fout(), e.rotation);
        Drawf::tri(e.x, e.y, w, 6.0 * e.fout(), e.rotation + 180.0);
    });
    let shoot_big_smoke = Effect::new(17.0, |e: &mut EffectContainer| {
        Draw::color_3(
            &Pal::lighterOrange,
            &Color::lightGray,
            &Color::gray,
            e.fin(),
        );
        Angles::rand_len_vectors_angle(
            e.id as i64,
            8,
            e.finpow() * 19.0,
            e.rotation,
            10.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 2.0 + 0.2);
            },
        );
    });
    let shoot_big_smoke2 = Effect::new(18.0, |e: &mut EffectContainer| {
        Draw::color_3(&Pal::lightOrange, &Color::lightGray, &Color::gray, e.fin());
        Angles::rand_len_vectors_angle(
            e.id as i64,
            9,
            e.finpow() * 23.0,
            e.rotation,
            20.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 2.4 + 0.2);
            },
        );
    });
    let shoot_smoke_disperse = Effect::new(25.0, |e: &mut EffectContainer| {
        Draw::color_3(&Pal::lightOrange, &Color::white, &Color::gray, e.fin());
        Angles::rand_len_vectors_angle(
            e.id as i64,
            9,
            e.finpow() * 29.0,
            e.rotation,
            18.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, e.fout() * 2.2 + 0.1);
            },
        );
    });
    let shoot_smoke_square = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..6 {
            let rot = e.rotation + Fx::rand().range(22.0);
            Fx::v().trns(rot, Fx::rand().random(e.finpow() * 21.0));
            Fill::poly_rot(
                e.x + Fx::v().x,
                e.y + Fx::v().y,
                4,
                e.fout() * 2.0 + 0.2,
                Fx::rand().random(360.0),
            );
        }
    });
    let shoot_smoke_square_sparse = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..2 {
            let rot = e.rotation + Fx::rand().range(30.0);
            Fx::v().trns(rot, Fx::rand().random(e.finpow() * 27.0));
            Fill::poly_rot(
                e.x + Fx::v().x,
                e.y + Fx::v().y,
                4,
                e.fout() * 3.8 + 0.2,
                Fx::rand().random(360.0),
            );
        }
    });
    let shoot_smoke_square_big = Effect::new(32.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..13 {
            let rot = e.rotation + Fx::rand().range(26.0);
            Fx::v().trns(rot, Fx::rand().random(e.finpow() * 30.0));
            Fill::poly_rot(
                e.x + Fx::v().x,
                e.y + Fx::v().y,
                4,
                e.fout() * 4.0 + 0.2,
                Fx::rand().random(360.0),
            );
        }
    });
    let shoot_smoke_titan = Effect::new(70.0, |e: &mut EffectContainer| {
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..13 {
            Fx::v().trns(
                e.rotation + Fx::rand().range(30.0),
                Fx::rand().random(e.finpow() * 40.0),
            );
            e.scaled(
                e.lifetime * Fx::rand().random_range(0.3, 1.0),
                |b: &mut EffectContainer| {
                    Draw::color_lerp(&e.color, &Pal::lightishGray, b.fin());
                    Fill::circle(e.x + Fx::v().x, e.y + Fx::v().y, b.fout() * 3.4 + 0.3);
                },
            );
        }
    });
    let shoot_smoke_smite = Effect::new(70.0, |e: &mut EffectContainer| {
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..13 {
            let a = e.rotation + Fx::rand().range(30.0);
            Fx::v().trns(a, Fx::rand().random(e.finpow() * 50.0));
            e.scaled(
                e.lifetime * Fx::rand().random_range(0.3, 1.0),
                |b: &mut EffectContainer| {
                    Draw::color_c(&e.color);
                    Lines::stroke(b.fout() * 3.0 + 0.5);
                    Lines::line_angle(e.x + Fx::v().x, e.y + Fx::v().y, a, b.fout() * 8.0 + 0.4);
                },
            );
        }
    });
    let shoot_smoke_missile = Effect::new_clip(130.0, 300.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::redLight);
        Draw::alpha(0.5);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..35 {
            Fx::v()
                .trns(
                    e.rotation + 180.0 + Fx::rand().range(21.0),
                    Fx::rand().random(e.finpow() * 90.0),
                )
                .add_xy(Fx::rand().range(3.0), Fx::rand().range(3.0));
            e.scaled(
                e.lifetime * Fx::rand().random_range(0.2, 1.0),
                |b: &mut EffectContainer| {
                    Fill::circle(e.x + Fx::v().x, e.y + Fx::v().y, b.fout() * 9.0 + 0.3);
                },
            );
        }
    });
    let shoot_smoke_missile_color = Effect::new_clip(130.0, 300.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Draw::alpha(0.5);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..35 {
            Fx::v()
                .trns(
                    e.rotation + 180.0 + Fx::rand().range(21.0),
                    Fx::rand().random(e.finpow() * 90.0),
                )
                .add_xy(Fx::rand().range(3.0), Fx::rand().range(3.0));
            e.scaled(
                e.lifetime * Fx::rand().random_range(0.2, 1.0),
                |b: &mut EffectContainer| {
                    Fill::circle(e.x + Fx::v().x, e.y + Fx::v().y, b.fout() * 9.0 + 0.3);
                },
            );
        }
    });
    let regen_particle = Effect::new(100.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::regen);
        Fill::square_rot(e.x, e.y, e.fslope() * 1.5 + 0.14, 45.0);
    });
    let regen_suppress_particle = Effect::new(35.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Color::white, e.fin());
        Lines::stroke(e.fout() * 1.4 + 0.5);
        Angles::rand_len_vectors(e.id as i64, 4, 17.0 * e.fin(), |x: f32, y: f32| {
            Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fslope() * 3.0 + 0.5);
        });
    });
    let regen_suppress_seek = Effect::new(140.0, |e: &mut EffectContainer| {
        e.lifetime = Mathf::random_seed_range(e.id as i64, 120.0, 200.0);
        let Some(to) = e.data_position() else {
            return;
        };
        Tmp::v2()
            .set(&to)
            .sub_xy(e.x, e.y)
            .nor()
            .rotate90(1)
            .scl(Mathf::random_seed_range_sym(e.id as i64, 1.0) * 50.0);
        Tmp::bz2().set3(
            *Tmp::v1().set_xy(e.x, e.y),
            *Tmp::v2().add_xy(e.x, e.y),
            *Tmp::v3().set(&to),
        );
        Tmp::bz2().value_at(Tmp::v4(), e.fout());
        Draw::color_c(&e.color);
        Fill::circle(Tmp::v4().x, Tmp::v4().y, e.fslope() * 2.0 + 0.1);
    });
    regen_suppress_seek.follow_parent(false);
    regen_suppress_seek.rot_with_parent(false);
    let surge_cruci_smoke = Effect::new(160.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::slagOrange);
        Draw::alpha(0.6);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..3 {
            let len = Fx::rand().random(6.0);
            let rot = Fx::rand().range(40.0) + e.rotation;
            e.scaled(
                e.lifetime * Fx::rand().random_range(0.3, 1.0),
                |b: &mut EffectContainer| {
                    Fx::v().trns(rot, len * b.finpow());
                    Fill::circle(e.x + Fx::v().x, e.y + Fx::v().y, 2.0 * b.fslope() + 0.2);
                },
            );
        }
    });
    let neoplasia_smoke = Effect::new(280.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::neoplasmMid);
        Draw::alpha(0.6);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..6 {
            let len = Fx::rand().random(10.0);
            let rot = Fx::rand().range(120.0) + e.rotation;
            e.scaled(
                e.lifetime * Fx::rand().random_range(0.3, 1.0),
                |b: &mut EffectContainer| {
                    Fx::v().trns(rot, len * b.finpow());
                    Fill::circle(e.x + Fx::v().x, e.y + Fx::v().y, 3.3 * b.fslope() + 0.2);
                },
            );
        }
    });
    let heat_reactor_smoke = Effect::new(180.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::gray);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..5 {
            let len = Fx::rand().random(6.0);
            let rot = Fx::rand().range(50.0) + e.rotation;
            e.scaled(
                e.lifetime * Fx::rand().random_range(0.3, 1.0),
                |b: &mut EffectContainer| {
                    Draw::alpha(0.9 * b.fout());
                    Fx::v().trns(rot, len * b.finpow());
                    Fill::circle(e.x + Fx::v().x, e.y + Fx::v().y, 2.4 * b.fin() + 0.6);
                },
            );
        }
    });
    let circle_color_spark = Effect::new(21.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Lines::stroke(e.fout() * 1.1 + 0.5);
        Angles::rand_len_vectors_min(e.id as i64, 9, 27.0 * e.fin(), 9.0, |x: f32, y: f32| {
            Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fslope() * 5.0 + 0.5);
        });
    });
    let color_spark = Effect::new(21.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Lines::stroke(e.fout() * 1.1 + 0.5);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            5,
            27.0 * e.fin(),
            e.rotation,
            9.0,
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fslope() * 5.0 + 0.5);
            },
        );
    });
    let color_spark_big = Effect::new(25.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Lines::stroke(e.fout() * 1.3 + 0.7);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            8,
            41.0 * e.fin(),
            e.rotation,
            10.0,
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fslope() * 6.0 + 0.5);
            },
        );
    });
    let rand_life_spark = Effect::new(24.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Lines::stroke(e.fout() * 1.5 + 0.5);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..15 {
            let ang = e.rotation + Fx::rand().range(9.0);
            let len = Fx::rand().random(90.0 * e.finpow());
            e.scaled(
                e.lifetime * Fx::rand().random_range(0.5, 1.0),
                |p: &mut EffectContainer| {
                    Fx::v().trns(ang, len);
                    Lines::line_angle(e.x + Fx::v().x, e.y + Fx::v().y, ang, p.fout() * 7.0 + 0.5);
                },
            );
        }
    });
    let shoot_payload_driver = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::accent);
        Lines::stroke(0.5 + 0.5 * e.fout());
        let spread = 9.0;
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..20 {
            let ang = e.rotation + Fx::rand().range(17.0);
            Fx::v().trns(ang, Fx::rand().random(e.fin() * 55.0));
            Lines::line_angle(
                e.x + Fx::v().x + Fx::rand().range(spread),
                e.y + Fx::v().y + Fx::rand().range(spread),
                ang,
                e.fout() * 5.0 * Fx::rand().random(1.0) + 1.0,
            );
        }
    });
    let shoot_small_flame = Effect::new_clip(32.0, 80.0, |e: &mut EffectContainer| {
        Draw::color_3(&Pal::lightFlame, &Pal::darkFlame, &Color::gray, e.fin());
        Angles::rand_len_vectors_angle(
            e.id as i64,
            12,
            e.finpow() * 60.0,
            e.rotation,
            10.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, 0.65 + e.fout() * 1.5);
            },
        );
    });
    shoot_small_flame.follow_parent(false);
    let shoot_pyra_flame = Effect::new_clip(33.0, 80.0, |e: &mut EffectContainer| {
        Draw::color_3(
            &Pal::lightPyraFlame,
            &Pal::darkPyraFlame,
            &Color::gray,
            e.fin(),
        );
        Angles::rand_len_vectors_angle(
            e.id as i64,
            13,
            e.finpow() * 70.0,
            e.rotation,
            10.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, 0.65 + e.fout() * 1.6);
            },
        );
    });
    shoot_pyra_flame.follow_parent(false);
    let shoot_liquid = Effect::new_clip(15.0, 80.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            2,
            e.finpow() * 15.0,
            e.rotation,
            11.0,
            |x: f32, y: f32| {
                Fill::circle(e.x + x, e.y + y, 0.5 + e.fout() * 2.5);
            },
        );
    });
    let casing1 = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_3(
            &Pal::lightOrange,
            &Color::lightGray,
            &Pal::lightishGray,
            e.fin(),
        );
        Draw::alpha(e.fout_margin(0.3));
        let rot = e.rotation.abs() + 90.0;
        let i = -Mathf::sign(e.rotation);
        let len = (2.0 + e.finpow() * 6.0) * (i as f32);
        let lr = rot + e.fin() * 30.0 * (i as f32);
        Fill::rect_rot(
            e.x + Angles::trnsx(lr, len)
                + Mathf::random_seed_range_sym((e.id + i + 7) as i64, 3.0 * e.fin()),
            e.y + Angles::trnsy(lr, len)
                + Mathf::random_seed_range_sym((e.id + i + 8) as i64, 3.0 * e.fin()),
            1.0,
            2.0,
            rot + e.fin() * 50.0 * (i as f32),
        );
    });
    casing1.layer(Layer::bullet);
    let casing2 = Effect::new(34.0, |e: &mut EffectContainer| {
        Draw::color_3(
            &Pal::lightOrange,
            &Color::lightGray,
            &Pal::lightishGray,
            e.fin(),
        );
        Draw::alpha(e.fout_margin(0.5));
        let rot = e.rotation.abs() + 90.0;
        let i = -Mathf::sign(e.rotation);
        let len = (2.0 + e.finpow() * 10.0) * (i as f32);
        let lr = rot + e.fin() * 20.0 * (i as f32);
        Draw::rect_rot_wh(
            &Core::atlas().find("casing"),
            e.x + Angles::trnsx(lr, len)
                + Mathf::random_seed_range_sym((e.id + i + 7) as i64, 3.0 * e.fin()),
            e.y + Angles::trnsy(lr, len)
                + Mathf::random_seed_range_sym((e.id + i + 8) as i64, 3.0 * e.fin()),
            2.0,
            3.0,
            rot + e.fin() * 50.0 * (i as f32),
        );
    });
    casing2.layer(Layer::bullet);
    let casing3 = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_3(
            &Pal::lightOrange,
            &Pal::lightishGray,
            &Pal::lightishGray,
            e.fin(),
        );
        Draw::alpha(e.fout_margin(0.5));
        let rot = e.rotation.abs() + 90.0;
        let i = -Mathf::sign(e.rotation);
        let len = (4.0 + e.finpow() * 9.0) * (i as f32);
        let lr = rot
            + Mathf::random_seed_range_sym((e.id + i + 6) as i64, 20.0 * e.fin()) * (i as f32);
        Draw::rect_rot_wh(
            &Core::atlas().find("casing"),
            e.x + Angles::trnsx(lr, len)
                + Mathf::random_seed_range_sym((e.id + i + 7) as i64, 3.0 * e.fin()),
            e.y + Angles::trnsy(lr, len)
                + Mathf::random_seed_range_sym((e.id + i + 8) as i64, 3.0 * e.fin()),
            2.5,
            4.0,
            rot + e.fin() * 50.0 * (i as f32),
        );
    });
    casing3.layer(Layer::bullet);
    let casing4 = Effect::new(45.0, |e: &mut EffectContainer| {
        Draw::color_3(
            &Pal::lightOrange,
            &Pal::lightishGray,
            &Pal::lightishGray,
            e.fin(),
        );
        Draw::alpha(e.fout_margin(0.5));
        let rot = e.rotation.abs() + 90.0;
        let i = -Mathf::sign(e.rotation);
        let len = (4.0 + e.finpow() * 9.0) * (i as f32);
        let lr = rot
            + Mathf::random_seed_range_sym((e.id + i + 6) as i64, 20.0 * e.fin()) * (i as f32);
        Draw::rect_rot_wh(
            &Core::atlas().find("casing"),
            e.x + Angles::trnsx(lr, len)
                + Mathf::random_seed_range_sym((e.id + i + 7) as i64, 3.0 * e.fin()),
            e.y + Angles::trnsy(lr, len)
                + Mathf::random_seed_range_sym((e.id + i + 8) as i64, 3.0 * e.fin()),
            3.0,
            6.0,
            rot + e.fin() * 50.0 * (i as f32),
        );
    });
    casing4.layer(Layer::bullet);
    let casing2_double = Effect::new(34.0, |e: &mut EffectContainer| {
        Draw::color_3(
            &Pal::lightOrange,
            &Color::lightGray,
            &Pal::lightishGray,
            e.fin(),
        );
        Draw::alpha(e.fout_margin(0.5));
        let rot = e.rotation.abs() + 90.0;
        for &i in Mathf::signs.iter() {
            let len = (2.0 + e.finpow() * 10.0) * (i as f32);
            let lr = rot + e.fin() * 20.0 * (i as f32);
            Draw::rect_rot_wh(
                &Core::atlas().find("casing"),
                e.x + Angles::trnsx(lr, len)
                    + Mathf::random_seed_range_sym((e.id + i + 7) as i64, 3.0 * e.fin()),
                e.y + Angles::trnsy(lr, len)
                    + Mathf::random_seed_range_sym((e.id + i + 8) as i64, 3.0 * e.fin()),
                2.0,
                3.0,
                rot + e.fin() * 50.0 * (i as f32),
            );
        }
    });
    casing2_double.layer(Layer::bullet);
    let casing3_double = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_3(
            &Pal::lightOrange,
            &Pal::lightishGray,
            &Pal::lightishGray,
            e.fin(),
        );
        Draw::alpha(e.fout_margin(0.5));
        let rot = e.rotation.abs() + 90.0;
        for &i in Mathf::signs.iter() {
            let len = (4.0 + e.finpow() * 9.0) * (i as f32);
            let lr = rot
                + Mathf::random_seed_range_sym((e.id + i + 6) as i64, 20.0 * e.fin())
                    * (i as f32);
            Draw::rect_rot_wh(
                &Core::atlas().find("casing"),
                e.x + Angles::trnsx(lr, len)
                    + Mathf::random_seed_range_sym((e.id + i + 7) as i64, 3.0 * e.fin()),
                e.y + Angles::trnsy(lr, len)
                    + Mathf::random_seed_range_sym((e.id + i + 8) as i64, 3.0 * e.fin()),
                2.5,
                4.0,
                rot + e.fin() * 50.0 * (i as f32),
            );
        }
    });
    casing3_double.layer(Layer::bullet);
    let rail_shoot = Effect::new(24.0, |e: &mut EffectContainer| {
        e.scaled(10.0, |b: &mut EffectContainer| {
            Draw::color_lerp(&Color::white, &Color::lightGray, b.fin());
            Lines::stroke(b.fout() * 3.0 + 0.2);
            Lines::circle(b.x, b.y, b.fin() * 50.0);
        });
        Draw::color_c(&Pal::orangeSpark);
        for &i in Mathf::signs.iter() {
            Drawf::tri(
                e.x,
                e.y,
                13.0 * e.fout(),
                85.0,
                e.rotation + 90.0 * (i as f32),
            );
        }
    });
    let rail_trail = Effect::new(16.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::orangeSpark);
        for &i in Mathf::signs.iter() {
            Drawf::tri(
                e.x,
                e.y,
                10.0 * e.fout(),
                24.0,
                e.rotation + 90.0 + 90.0 * (i as f32),
            );
        }
        Drawf::light(e.x, e.y, 60.0 * e.fout(), &Pal::orangeSpark, 0.5);
    });
    let rail_hit = Effect::new_clip(18.0, 200.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::orangeSpark);
        for &i in Mathf::signs.iter() {
            Drawf::tri(
                e.x,
                e.y,
                10.0 * e.fout(),
                60.0,
                e.rotation + 140.0 * (i as f32),
            );
        }
    });
    let lancer_laser_shoot = Effect::new(21.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::lancerLaser);
        for &i in Mathf::signs.iter() {
            Drawf::tri(
                e.x,
                e.y,
                4.0 * e.fout(),
                29.0,
                e.rotation + 90.0 * (i as f32),
            );
        }
    });
    let lancer_laser_shoot_smoke = Effect::new(26.0, |e: &mut EffectContainer| {
        Draw::color_c(&Color::white);
        let length = if !(e.data::<f32>().is_some()) {
            70.0
        } else {
            *e.data::<f32>().unwrap()
        };
        Angles::rand_len_vectors_angle(
            e.id as i64,
            7,
            length,
            e.rotation,
            0.0,
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fout() * 9.0);
            },
        );
    });
    let lancer_laser_charge = Effect::new(38.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::lancerLaser);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            14,
            1.0 + 20.0 * e.fout(),
            e.rotation,
            120.0,
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fslope() * 3.0 + 1.0);
            },
        );
    });
    let lancer_laser_charge_begin = Effect::new(60.0, |e: &mut EffectContainer| {
        let margin = 1.0 - Mathf::curve(e.fin(), 0.9);
        let fin = arc_core::math::mathf::java_fmin(margin, e.fin());
        Draw::color_c(&Pal::lancerLaser);
        Fill::circle(e.x, e.y, fin * 3.0);
        Draw::color();
        Fill::circle(e.x, e.y, fin * 2.0);
    });
    let lightning_charge = Effect::new(38.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::lancerLaser);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            2,
            1.0 + 20.0 * e.fout(),
            e.rotation,
            120.0,
            |x: f32, y: f32| {
                Drawf::tri(
                    e.x + x,
                    e.y + y,
                    e.fslope() * 3.0 + 1.0,
                    e.fslope() * 3.0 + 1.0,
                    Mathf::angle(x, y),
                );
            },
        );
    });
    let spark_shoot = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Lines::stroke(e.fout() * 1.2 + 0.6);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            7,
            25.0 * e.finpow(),
            e.rotation,
            3.0,
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fslope() * 5.0 + 0.5);
            },
        );
    });
    let lightning_shoot = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Pal::lancerLaser, e.fin());
        Lines::stroke(e.fout() * 1.2 + 0.5);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            7,
            25.0 * e.finpow(),
            e.rotation,
            50.0,
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fin() * 5.0 + 2.0);
            },
        );
    });
    let thorium_shoot = Effect::new(12.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Pal::thoriumPink, e.fin());
        Lines::stroke(e.fout() * 1.2 + 0.5);
        Angles::rand_len_vectors_angle(
            e.id as i64,
            7,
            25.0 * e.finpow(),
            e.rotation,
            50.0,
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fin() * 5.0 + 2.0);
            },
        );
    });
    let reactorsmoke = Effect::new(17.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 4, e.fin() * 8.0, |x: f32, y: f32| {
            let size = 1.0 + e.fout() * 5.0;
            Draw::color_lerp(&Color::lightGray, &Color::gray, e.fin());
            Fill::circle(e.x + x, e.y + y, size / 2.0);
        });
    });
    let redgeneratespark = Effect::new(90.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::redSpark);
        Draw::alpha(e.fslope());
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..2 {
            Fx::v()
                .trns(
                    Fx::rand().random(360.0),
                    Fx::rand().random(e.finpow() * 9.0),
                )
                .add_xy(e.x, e.y);
            Fill::circle(Fx::v().x, Fx::v().y, Fx::rand().random_range(1.4, 2.4));
        }
    });
    redgeneratespark.layer(Layer::bullet - 1.0);
    let turbinegenerate = Effect::new(100.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::vent);
        Draw::alpha(e.fslope() * 0.8);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..3 {
            Fx::v()
                .trns(
                    Fx::rand().random(360.0),
                    Fx::rand().random(e.finpow() * 14.0),
                )
                .add_xy(e.x, e.y);
            Fill::circle(Fx::v().x, Fx::v().y, Fx::rand().random_range(1.4, 3.4));
        }
    });
    turbinegenerate.layer(Layer::bullet - 1.0);
    let generatespark = Effect::new(18.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 5, e.fin() * 8.0, |x: f32, y: f32| {
            Draw::color_lerp(&Pal::orangeSpark, &Color::gray, e.fin());
            Fill::circle(e.x + x, e.y + y, e.fout() * 4.0 / 2.0);
        });
    });
    let fuelburn = Effect::new(23.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 5, e.fin() * 9.0, |x: f32, y: f32| {
            Draw::color_lerp(&Color::lightGray, &Color::gray, e.fin());
            Fill::circle(e.x + x, e.y + y, e.fout() * 2.0);
        });
    });
    let incinerate_slag = Effect::new(34.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 4, e.finpow() * 5.0, |x: f32, y: f32| {
            Draw::color_lerp(&Pal::slagOrange, &Color::gray, e.fin());
            Fill::circle(e.x + x, e.y + y, e.fout() * 1.7);
        });
    });
    let core_burn = Effect::new(23.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 5, e.fin() * 9.0, |x: f32, y: f32| {
            let len = e.fout() * 4.0;
            Draw::color_lerp(&Pal::accent, &Color::gray, e.fin());
            Fill::circle(e.x + x, e.y + y, len / 2.0);
        });
    });
    let plasticburn = Effect::new(40.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 5, 3.0 + e.fin() * 5.0, |x: f32, y: f32| {
            Draw::color_lerp(&Pal::plasticBurn, &Color::gray, e.fin());
            Fill::circle(e.x + x, e.y + y, e.fout());
        });
    });
    let conveyor_poof = Effect::new(35.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::plasticBurn, &Color::gray, e.fin());
        Angles::rand_len_vectors(e.id as i64, 4, 3.0 + e.fin() * 4.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, e.fout() * 1.11);
        });
    });
    let pulverize = Effect::new(40.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 5, 3.0 + e.fin() * 8.0, |x: f32, y: f32| {
            Draw::color_c(&Pal::stoneGray);
            Fill::square_rot(e.x + x, e.y + y, e.fout() * 2.0 + 0.5, 45.0);
        });
    });
    let pulverize_red = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Pal::redDust, &Pal::stoneGray, e.fin());
        Angles::rand_len_vectors(e.id as i64, 5, 3.0 + e.fin() * 8.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fout() * 2.0 + 0.5, 45.0);
        });
    });
    let pulverize_small = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::stoneGray);
        Angles::rand_len_vectors(e.id as i64, 3, e.fin() * 5.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fout() + 0.5, 45.0);
        });
    });
    let pulverize_medium = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::stoneGray);
        Angles::rand_len_vectors(e.id as i64, 5, 3.0 + e.fin() * 8.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fout() + 0.5, 45.0);
        });
    });
    let unit_mine = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Pal::stoneGray, e.finpowdown());
        Angles::rand_len_vectors(e.id as i64, 4, e.fin() * 6.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fout() * 1.3 + 0.4, 45.0);
        });
    });
    let producesmoke = Effect::new(12.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 8, 4.0 + e.fin() * 18.0, |x: f32, y: f32| {
            Draw::color_lerp(&Color::white, &Pal::accent, e.fin());
            Fill::square_rot(e.x + x, e.y + y, 1.0 + e.fout() * 3.0, 45.0);
        });
    });
    let artillery_trail_smoke = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Fx::rand().set_seed(e.id as i64);
        for _i in 0..13 {
            let fin = e.fin() / Fx::rand().random_range(0.5, 1.0);
            let fout = 1.0 - fin;
            let angle = Fx::rand().random(360.0);
            let len = Fx::rand().random_range(0.5, 1.0);
            if fin <= 1.0 {
                Tmp::v1().trns(angle, fin * 24.0 * len);
                Draw::alpha((0.5 - (fin - 0.5).abs()) * 2.0);
                Fill::circle(e.x + Tmp::v1().x, e.y + Tmp::v1().y, 0.5 + fout * 4.0);
            }
        }
    });
    let smoke_cloud = Effect::new(70.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors_fin(
            e.id as i64,
            e.fin(),
            30,
            30.0,
            &mut |x: f32, y: f32, fin: f32, fout: f32| {
                Draw::color_c(&Color::gray);
                Draw::alpha((0.5 - (fin - 0.5).abs()) * 2.0);
                Fill::circle(e.x + x, e.y + y, 0.5 + fout * 4.0);
            },
        );
    });
    let smeltsmoke = Effect::new(15.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 6, 4.0 + e.fin() * 5.0, |x: f32, y: f32| {
            Draw::color_lerp(&Color::white, &e.color, e.fin());
            Fill::square_rot(e.x + x, e.y + y, 0.5 + e.fout() * 2.0, 45.0);
        });
    });
    let coal_smeltsmoke = Effect::new(40.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors_fin(
            e.id as i64,
            0.2 + e.fin(),
            4,
            6.3,
            &mut |x: f32, y: f32, _fin: f32, out: f32| {
                Draw::color_lerp(&Color::darkGray, &Pal::coalBlack, e.finpowdown());
                Fill::circle(e.x + x, e.y + y, out * 2.0 + 0.35);
            },
        );
    });
    let formsmoke = Effect::new(40.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 6, 5.0 + e.fin() * 8.0, |x: f32, y: f32| {
            Draw::color_lerp(&Pal::plasticSmoke, &Color::lightGray, e.fin());
            Fill::square_rot(e.x + x, e.y + y, 0.2 + e.fout() * 2.0, 45.0);
        });
    });
    let blastsmoke = Effect::new(26.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 12, 1.0 + e.fin() * 23.0, |x: f32, y: f32| {
            let size = 2.0 + e.fout() * 6.0;
            Draw::color_lerp(&Color::lightGray, &Color::darkGray, e.fin());
            Fill::circle(e.x + x, e.y + y, size / 2.0);
        });
    });
    let lava = Effect::new(18.0, |e: &mut EffectContainer| {
        Angles::rand_len_vectors(e.id as i64, 3, 1.0 + e.fin() * 10.0, |x: f32, y: f32| {
            let size = e.fslope() * 4.0;
            Draw::color_lerp(&Color::orange, &Color::gray, e.fin());
            Fill::circle(e.x + x, e.y + y, size / 2.0);
        });
    });
    let dooropen = Effect::new(10.0, |e: &mut EffectContainer| {
        Lines::stroke(e.fout() * 1.6);
        Lines::square(
            e.x,
            e.y,
            e.rotation * (Vars::tilesize as f32) / 2.0 + e.fin() * 2.0,
        );
    });
    let doorclose = Effect::new(10.0, |e: &mut EffectContainer| {
        Lines::stroke(e.fout() * 1.6);
        Lines::square(
            e.x,
            e.y,
            e.rotation * (Vars::tilesize as f32) / 2.0 + e.fout() * 2.0,
        );
    });
    let dooropenlarge = Effect::new(10.0, |e: &mut EffectContainer| {
        Lines::stroke(e.fout() * 1.6);
        Lines::square(e.x, e.y, (Vars::tilesize as f32) + e.fin() * 2.0);
    });
    let doorcloselarge = Effect::new(10.0, |e: &mut EffectContainer| {
        Lines::stroke(e.fout() * 1.6);
        Lines::square(e.x, e.y, (Vars::tilesize as f32) + e.fout() * 2.0);
    });
    let generate = Effect::new(11.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::orange, &Color::yellow, e.fin());
        Lines::stroke(1.0);
        Lines::spikes(e.x, e.y, e.fin() * 5.0, 2.0, 8);
    });
    let mine_wall_small = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Color::darkGray, e.fin());
        Angles::rand_len_vectors(e.id as i64, 2, e.fin() * 6.0, |x: f32, y: f32| {
            Fill::circle(e.x + x, e.y + y, e.fout() + 0.5);
        });
    });
    let mine_small = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Color::lightGray, e.fin());
        Angles::rand_len_vectors(e.id as i64, 3, e.fin() * 5.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fout() + 0.5, 45.0);
        });
    });
    let mine = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Color::lightGray, e.fin());
        Angles::rand_len_vectors(e.id as i64, 6, 3.0 + e.fin() * 6.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fout() * 2.0, 45.0);
        });
    });
    let mine_big = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Color::lightGray, e.fin());
        Angles::rand_len_vectors(e.id as i64, 6, 4.0 + e.fin() * 8.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fout() * 2.0 + 0.2, 45.0);
        });
    });
    let mine_huge = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Color::lightGray, e.fin());
        Angles::rand_len_vectors(e.id as i64, 8, 5.0 + e.fin() * 10.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fout() * 2.0 + 0.5, 45.0);
        });
    });
    let mine_impact = Effect::new(90.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&e.color, &Color::lightGray, e.fin());
        Angles::rand_len_vectors(
            e.id as i64,
            12,
            5.0 + e.finpow() * 22.0,
            |x: f32, y: f32| {
                Fill::square_rot(e.x + x, e.y + y, e.fout() * 2.5 + 0.5, 45.0);
            },
        );
    });
    let mine_impact_wave = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 1.5);
        Angles::rand_len_vectors(
            e.id as i64,
            12,
            4.0 + e.finpow() * e.rotation,
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fout() * 5.0 + 1.0);
            },
        );
        e.scaled(30.0, |b: &mut EffectContainer| {
            Lines::stroke(5.0 * b.fout());
            Lines::circle(e.x, e.y, b.finpow() * 28.0);
        });
    });
    let payload_receive = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_lerp(&Color::white, &Pal::accent, e.fin());
        Angles::rand_len_vectors(e.id as i64, 12, 7.0 + e.fin() * 13.0, |x: f32, y: f32| {
            Fill::square_rot(e.x + x, e.y + y, e.fout() * 2.1 + 0.5, 45.0);
        });
    });
    let teleport_activate = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        e.scaled(8.0, |e2: &mut EffectContainer| {
            Lines::stroke(e2.fout() * 4.0);
            Lines::circle(e2.x, e2.y, 4.0 + e2.fin() * 27.0);
        });
        Lines::stroke(e.fout() * 2.0);
        Angles::rand_len_vectors(e.id as i64, 30, 4.0 + 40.0 * e.fin(), |x: f32, y: f32| {
            Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fin() * 4.0 + 1.0);
        });
    });
    let teleport = Effect::new(60.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fin() * 2.0);
        Lines::circle(e.x, e.y, 7.0 + e.fout() * 8.0);
        Angles::rand_len_vectors(
            e.id as i64,
            20,
            6.0 + 20.0 * e.fout(),
            |x: f32, y: f32| {
                Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fin() * 4.0 + 1.0);
            },
        );
    });
    let teleport_out = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, 7.0 + e.fin() * 8.0);
        Angles::rand_len_vectors(e.id as i64, 20, 4.0 + 20.0 * e.fin(), |x: f32, y: f32| {
            Lines::line_angle(e.x + x, e.y + y, Mathf::angle(x, y), e.fslope() * 4.0 + 1.0);
        });
    });
    let ripple = Effect::new(30.0, |e: &mut EffectContainer| {
        e.lifetime = 30.0 * e.rotation;
        Draw::color_c(Tmp::c1().set_color(&e.color).mul_f(1.5));
        Lines::stroke(e.fout() * 1.4);
        Lines::circle(e.x, e.y, (2.0 + e.fin() * 4.0) * e.rotation);
    });
    ripple.layer(Layer::debris);
    let bubble = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_c(Tmp::c1().set_color(&e.color).shift_value(0.1));
        Lines::stroke(e.fout() + 0.2);
        Angles::rand_len_vectors(e.id as i64, 2, e.rotation * 0.9, |x: f32, y: f32| {
            Lines::circle(e.x + x, e.y + y, 1.0 + e.fin() * 3.0);
        });
    });
    let launch_accelerator = Effect::new(22.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::accent);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, 4.0 + e.finpow() * 160.0);
    });
    let launch = Effect::new(28.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::command);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, 4.0 + e.finpow() * 120.0);
    });
    let launch_pod = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::engine);
        e.scaled(25.0, |f: &mut EffectContainer| {
            Lines::stroke(f.fout() * 2.0);
            Lines::circle(e.x, e.y, 4.0 + f.finpow() * 30.0);
        });
        Lines::stroke(e.fout() * 2.0);
        Angles::rand_len_vectors(e.id as i64, 24, e.finpow() * 50.0, |x: f32, y: f32| {
            let ang = Mathf::angle(x, y);
            Lines::line_angle(e.x + x, e.y + y, ang, e.fout() * 4.0 + 1.0);
        });
    });
    let heal_wave_mend = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout() * 2.0);
        Lines::circle(e.x, e.y, e.finpow() * e.rotation);
    });
    let overdrive_wave = Effect::new(50.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(e.fout());
        Lines::circle(e.x, e.y, e.finpow() * e.rotation);
    });
    let heal_block = Effect::new(20.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::heal);
        Lines::stroke(2.0 * e.fout() + 0.5);
        Lines::square(
            e.x,
            e.y,
            1.0 + (e.fin() * e.rotation * (Vars::tilesize as f32) / 2.0 - 1.0),
        );
    });
    let heal_block_full = Effect::new(20.0, |e: &mut EffectContainer| {
        let Some(block) = e.data::<&'static dyn crate::world::block::BlockT>().copied() else {
            return;
        };
        Draw::mixcol_a(&e.color, 1.0);
        Draw::alpha(e.fout());
        Draw::rect_region(&block.full_icon.borrow().clone().unwrap(), e.x, e.y);
    });
    let rotate_block = Effect::new(30.0, |e: &mut EffectContainer| {
        Draw::color_c(&Pal::accent);
        Draw::alpha(e.fout() * 1.0);
        Fill::square(e.x, e.y, e.rotation * (Vars::tilesize as f32) / 2.0);
    });
    let light_block = Effect::new(60.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Draw::alpha(e.fout() * 1.0);
        Fill::square(e.x, e.y, e.rotation * (Vars::tilesize as f32) / 2.0);
    });
    let overdrive_block_full = Effect::new(60.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Draw::alpha(e.fslope() * 0.4);
        Fill::square(e.x, e.y, e.rotation * (Vars::tilesize as f32));
    });
    let shield_break = Effect::new(40.0, |e: &mut EffectContainer| {
        Draw::color_c(&e.color);
        Lines::stroke(3.0 * e.fout());
        // `e.data instanceof ForceProjector f ? f.sides : e.data instanceof ForceFieldAbility a ? a.sides : 6`
        let (sides, rotation) = match e.data::<ShieldBreakData>() {
            Some(d) => (d.sides, d.rotation),
            None => (6, 6.0),
        };
        Lines::poly_rot(e.x, e.y, sides, e.rotation + e.fin(), rotation);
    });
    shield_break.follow_parent(true);
    let arc_shield_break = Effect::new(40.0, |e: &mut EffectContainer| {
        Lines::stroke_color(3.0 * e.fout(), &e.color);
        if let Some(u) = e.data::<Rc<dyn crate::gen_::Entityc>>().and_then(|u| u.rc_unitc()) {
            let abilities = u.abilities().clone();
            let ab = abilities.iter().find_map(|a| a.as_any().downcast_ref::<crate::entities::abilities::shield_arc_ability::ShieldArcAbility>());
            if let Some(ab) = ab {
                let rot = u.rotation();
                let mut pos = Vec2::default();
                pos.set_xy(ab.x.get(), ab.y.get()).rotate(rot - 90.0).add_xy(u.x(), u.y());
                Lines::arc_rot(pos.x, pos.y, ab.radius.get() + ab.width.get() / 2.0, ab.angle.get() / 360.0, rot + ab.angle_offset.get() - ab.angle.get() / 2.0);
                Lines::arc_rot(pos.x, pos.y, ab.radius.get() - ab.width.get() / 2.0, ab.angle.get() / 360.0, rot + ab.angle_offset.get() - ab.angle.get() / 2.0);
                for &i in Mathf::signs.iter() {
                    let a = rot + ab.angle_offset.get() - ab.angle.get() / 2.0 * (i as f32);
                    let px = pos.x + Angles::trnsx(a, ab.radius.get() + ab.width.get() / 2.0);
                    let py = pos.y + Angles::trnsy(a, ab.radius.get() + ab.width.get() / 2.0);
                    let px1 = pos.x + Angles::trnsx(a, ab.radius.get() - ab.width.get() / 2.0);
                    let py1 = pos.y + Angles::trnsy(a, ab.radius.get() - ab.width.get() / 2.0);
                    Lines::line(px, py, px1, py1);
                }
            }
        }
    });
    arc_shield_break.follow_parent(true);
    let core_land_dust = Effect::new(100.0, |e: &mut EffectContainer| {
        Draw::color_ca(&e.color, e.fout_margin(0.1));
        Fx::rand().set_seed(e.id as i64);
        Tmp::v1().trns(
            e.rotation,
            e.finpow() * 90.0 * Fx::rand().random_range(0.2, 1.0),
        );
        Fill::circle(
            e.x + Tmp::v1().x,
            e.y + Tmp::v1().y,
            8.0 * Fx::rand().random_range(0.6, 1.0) * e.fout_margin(0.2),
        );
    });
    core_land_dust.layer(Layer::groundUnit + 1.0);
    let pod_land_dust = Effect::new(70.0, |e: &mut EffectContainer| {
        Draw::color_ca(&e.color, e.fout_margin(0.1));
        Fx::rand().set_seed(e.id as i64);
        Tmp::v1().trns(
            e.rotation,
            e.finpow() * 35.0 * Fx::rand().random_range(0.2, 1.0),
        );
        Fill::circle(
            e.x + Tmp::v1().x,
            e.y + Tmp::v1().y,
            5.0 * Fx::rand().random_range(0.6, 1.0) * e.fout_margin(0.2),
        );
    });
    pod_land_dust.layer(Layer::groundUnit + 1.0);
    let unit_shield_break = Effect::new(35.0, |e: &mut EffectContainer| {
        let Some(unit) = e.data::<Rc<dyn crate::gen_::Entityc>>().and_then(|u| u.rc_unitc()) else {
            return;
        };
        let radius = unit.hit_size() * 1.3;
        e.scaled(16.0, |c: &mut EffectContainer| {
            Draw::color_ca(&e.color, 0.9);
            Lines::stroke(c.fout() * 2.0 + 0.1);
            Angles::rand_len_vectors(
                e.id as i64,
                (radius * 1.2) as i32,
                radius / 2.0 + c.finpow() * radius * 1.25,
                |x: f32, y: f32| {
                    Lines::line_angle(c.x + x, c.y + y, Mathf::angle(x, y), c.fout() * 5.0 + 1.0);
                },
            );
        });
        Draw::color_ca(&e.color, e.fout() * 0.9);
        Lines::stroke(e.fout());
        Lines::circle(e.x, e.y, radius);
    });
    let chain_lightning = Effect::new_clip(20.0, 300.0, |e: &mut EffectContainer| {
        let Some(p) = e.data_position() else {
            return;
        };
        let tx = p.get_x();
        let ty = p.get_y();
        let dst = Mathf::dst(e.x, e.y, tx, ty);
        Tmp::v1().set(&p).sub_xy(e.x, e.y).nor();
        let normx = Tmp::v1().x;
        let normy = Tmp::v1().y;
        let range = 6.0;
        let links = Mathf::ceil(dst / range);
        let spacing = dst / (links as f32);
        Lines::stroke(2.5 * e.fout());
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Lines::begin_line();
        Lines::line_point(e.x, e.y);
        Fx::rand().set_seed(e.id as i64);
        for i in 0..links {
            let nx: f32;
            let ny: f32;
            if i == links - 1 {
                nx = tx;
                ny = ty;
            } else {
                let len = ((i + 1) as f32) * spacing;
                Tmp::v1()
                    .set_to_random_direction_with(Fx::rand())
                    .scl(range / 2.0);
                nx = e.x + normx * len + Tmp::v1().x;
                ny = e.y + normy * len + Tmp::v1().y;
            }
            Lines::line_point(nx, ny);
        }
        Lines::end_line();
    });
    chain_lightning.follow_parent(false);
    chain_lightning.rot_with_parent(false);
    let chain_emp = Effect::new_clip(30.0, 300.0, |e: &mut EffectContainer| {
        let Some(p) = e.data_position() else {
            return;
        };
        let tx = p.get_x();
        let ty = p.get_y();
        let dst = Mathf::dst(e.x, e.y, tx, ty);
        Tmp::v1().set(&p).sub_xy(e.x, e.y).nor();
        let normx = Tmp::v1().x;
        let normy = Tmp::v1().y;
        let range = 6.0;
        let links = Mathf::ceil(dst / range);
        let spacing = dst / (links as f32);
        Lines::stroke(4.0 * e.fout());
        Draw::color_lerp(&Color::white, &e.color, e.fin());
        Lines::begin_line();
        Lines::line_point(e.x, e.y);
        Fx::rand().set_seed(e.id as i64);
        for i in 0..links {
            let nx: f32;
            let ny: f32;
            if i == links - 1 {
                nx = tx;
                ny = ty;
            } else {
                let len = ((i + 1) as f32) * spacing;
                Tmp::v1()
                    .set_to_random_direction_with(Fx::rand())
                    .scl(range / 2.0);
                nx = e.x + normx * len + Tmp::v1().x;
                ny = e.y + normy * len + Tmp::v1().y;
            }
            Lines::line_point(nx, ny);
        }
        Lines::end_line();
    });
    chain_emp.follow_parent(false);
    chain_emp.rot_with_parent(false);
    let leg_destroy = Effect::new_clip(90.0, 100.0, |e: &mut EffectContainer| {
        let Some(data) = e.data::<crate::entities::leg_destroy_data::LegDestroyData>().cloned() else {
            return;
        };
        Fx::rand().set_seed(e.id as i64);
        e.lifetime = Fx::rand().random_range(70.0, 130.0);
        Tmp::v1().trns(
            Fx::rand().random(360.0),
            Fx::rand().random((data.region.width as f32) / 8.0) * e.finpow(),
        );
        let ox = Tmp::v1().x;
        let oy = Tmp::v1().y;
        Draw::alpha(e.foutpowdown());
        Lines::stroke((data.region.height as f32) * Draw::scl());
        Lines::line_region(
            &data.region,
            data.a.x + ox,
            data.a.y + oy,
            data.b.x + ox,
            data.b.y + oy,
            false,
        );
    });
    leg_destroy.layer(Layer::groundUnit + 5.0);
    let debug_line = Effect::new_clip(90.0, 1000000000000.0, |e: &mut EffectContainer| {
        let Some(vec) = e.data::<Vec<Vec2>>() else {
            return;
        };
        Draw::color_c(&e.color);
        Lines::stroke(2.0);
        if (vec.len() as i32) == 2 {
            Lines::line(
                vec[0_usize].x,
                vec[0_usize].y,
                vec[1_usize].x,
                vec[1_usize].y,
            );
        } else {
            Lines::begin_line();
            for v in vec.iter() {
                Lines::line_point(v.x, v.y);
            }
            Lines::end_line();
        }
        Draw::reset();
    });
    let debug_rect = Effect::new_clip(90.0, 1000000000000.0, |e: &mut EffectContainer| {
        let Some(rect) = e.data::<Rect>() else {
            return;
        };
        Draw::color_c(&e.color);
        Lines::stroke(2.0);
        Lines::rect_r(rect);
        Draw::reset();
    });
    Statics {
        none,
        block_crash,
        trail_fade,
        unit_spawn,
        unit_cap_kill,
        unit_env_kill,
        unit_control,
        unit_despawn,
        unit_spirit,
        item_transfer,
        point_beam,
        point_hit,
        hit_scepter_secondary,
        lightning,
        core_build_shockwave,
        core_build_block,
        point_shockwave,
        move_command,
        attack_command,
        command_send,
        upgrade_core,
        upgrade_core_bloom,
        place_block,
        core_launch_construct,
        tap_block,
        break_block,
        payload_deposit,
        select,
        smoke,
        fall_smoke,
        unit_wreck,
        rocket_smoke,
        rocket_smoke_large,
        magmasmoke,
        spawn,
        unit_assemble,
        padlaunch,
        break_prop,
        unit_drop,
        unit_land,
        unit_dust,
        unit_land_small,
        unit_pickup,
        crawl_dust,
        land_shock,
        pickup,
        spark_explosion,
        titan_explosion,
        titan_explosion_large,
        titan_explosion_small,
        titan_explosion_frag,
        titan_smoke,
        titan_smoke_large,
        titan_smoke_small,
        core_explosion,
        smoke_aoe_cloud,
        missile_trail_smoke,
        missile_trail_smoke_small,
        neoplasm_splat,
        scathe_explosion,
        scathe_explosion_small,
        scathe_light,
        scathe_light_small,
        titan_light_small,
        scathe_slash,
        dynamic_spikes,
        green_bomb,
        green_laser_charge,
        green_laser_charge_small,
        green_cloud,
        heal_wave_dynamic,
        heal_wave,
        heal,
        dynamic_wave,
        shield_wave,
        shield_apply,
        disperse_trail,
        hit_bullet_small,
        hit_bullet_color,
        hit_squares_color,
        square_wave_effect,
        hit_fuse,
        hit_bullet_big,
        hit_flame_small,
        hit_flame_plasma,
        hit_liquid,
        hit_laser_blast,
        hit_emp_spark,
        hit_lancer,
        hit_lancer_low,
        hit_beam,
        hit_flame_beam,
        hit_meltdown,
        hit_melt_heal,
        inst_bomb,
        inst_trail,
        inst_shoot,
        inst_hit,
        hit_laser,
        hit_laser_color,
        despawn,
        air_bubble,
        flak_explosion,
        plastic_explosion,
        plastic_explosion_flak,
        blast_explosion,
        sap_explosion,
        massive_explosion,
        artillery_trail,
        incend_trail,
        missile_trail,
        missile_trail_short,
        bullet_spark_smoke_trail_small,
        color_trail,
        absorb,
        force_shrink,
        flak_explosion_big,
        burning,
        fire_remove,
        fire,
        fire_hit,
        fire_smoke,
        neoplasm_heal,
        steam,
        vent_steam,
        drill_steam,
        flux_vapor,
        corrosion_vapor,
        vapor,
        vapor_small,
        fireballsmoke,
        ballfire,
        freezing,
        melting,
        wet,
        muddy,
        sapped,
        electrified,
        spore_slowed,
        oily,
        overdriven,
        overclocked,
        drop_item,
        shockwave,
        shockwave_smaller,
        big_shockwave,
        spawn_shockwave,
        pod_land_shockwave,
        explosion,
        dynamic_explosion,
        reactor_explosion,
        impact_reactor_explosion,
        block_explosion_smoke,
        steam_cool_smoke,
        smoke_puff,
        shoot_small,
        shoot_small_color,
        shoot_heal,
        shoot_heal_yellow,
        shoot_small_smoke,
        shoot_big,
        shoot_big2,
        shoot_big_color,
        shoot_scepter_secondary,
        shoot_quell_pulse,
        shoot_titan,
        shoot_big_smoke,
        shoot_big_smoke2,
        shoot_smoke_disperse,
        shoot_smoke_square,
        shoot_smoke_square_sparse,
        shoot_smoke_square_big,
        shoot_smoke_titan,
        shoot_smoke_smite,
        shoot_smoke_missile,
        shoot_smoke_missile_color,
        regen_particle,
        regen_suppress_particle,
        regen_suppress_seek,
        surge_cruci_smoke,
        neoplasia_smoke,
        heat_reactor_smoke,
        circle_color_spark,
        color_spark,
        color_spark_big,
        rand_life_spark,
        shoot_payload_driver,
        shoot_small_flame,
        shoot_pyra_flame,
        shoot_liquid,
        casing1,
        casing2,
        casing3,
        casing4,
        casing2_double,
        casing3_double,
        rail_shoot,
        rail_trail,
        rail_hit,
        lancer_laser_shoot,
        lancer_laser_shoot_smoke,
        lancer_laser_charge,
        lancer_laser_charge_begin,
        lightning_charge,
        spark_shoot,
        lightning_shoot,
        thorium_shoot,
        reactorsmoke,
        redgeneratespark,
        turbinegenerate,
        generatespark,
        fuelburn,
        incinerate_slag,
        core_burn,
        plasticburn,
        conveyor_poof,
        pulverize,
        pulverize_red,
        pulverize_small,
        pulverize_medium,
        unit_mine,
        producesmoke,
        artillery_trail_smoke,
        smoke_cloud,
        smeltsmoke,
        coal_smeltsmoke,
        formsmoke,
        blastsmoke,
        lava,
        dooropen,
        doorclose,
        dooropenlarge,
        doorcloselarge,
        generate,
        mine_wall_small,
        mine_small,
        mine,
        mine_big,
        mine_huge,
        mine_impact,
        mine_impact_wave,
        payload_receive,
        teleport_activate,
        teleport,
        teleport_out,
        ripple,
        bubble,
        launch_accelerator,
        launch,
        launch_pod,
        heal_wave_mend,
        overdrive_wave,
        heal_block,
        heal_block_full,
        rotate_block,
        light_block,
        overdrive_block_full,
        shield_break,
        arc_shield_break,
        core_land_dust,
        pod_land_dust,
        unit_shield_break,
        chain_lightning,
        chain_emp,
        leg_destroy,
        debug_line,
        debug_rect,
    }
});

#[allow(non_snake_case)]
impl Fx {
    arc_core::thread_temp!(pub(crate) fn rand() -> Rand = Rand::new());
    arc_core::thread_temp!(pub(crate) fn v() -> Vec2 = Vec2::new(0.0, 0.0));
    pub fn none() -> &'static Effect {
        STATICS.get().none
    }

    pub fn block_crash() -> &'static Effect {
        STATICS.get().block_crash
    }

    pub fn trail_fade() -> &'static Effect {
        STATICS.get().trail_fade
    }

    pub fn unit_spawn() -> &'static Effect {
        STATICS.get().unit_spawn
    }

    pub fn unit_cap_kill() -> &'static Effect {
        STATICS.get().unit_cap_kill
    }

    pub fn unit_env_kill() -> &'static Effect {
        STATICS.get().unit_env_kill
    }

    pub fn unit_control() -> &'static Effect {
        STATICS.get().unit_control
    }

    pub fn unit_despawn() -> &'static Effect {
        STATICS.get().unit_despawn
    }

    pub fn unit_spirit() -> &'static Effect {
        STATICS.get().unit_spirit
    }

    pub fn item_transfer() -> &'static Effect {
        STATICS.get().item_transfer
    }

    pub fn point_beam() -> &'static Effect {
        STATICS.get().point_beam
    }

    pub fn point_hit() -> &'static Effect {
        STATICS.get().point_hit
    }

    pub fn hit_scepter_secondary() -> &'static Effect {
        STATICS.get().hit_scepter_secondary
    }

    pub fn lightning() -> &'static Effect {
        STATICS.get().lightning
    }

    pub fn core_build_shockwave() -> &'static Effect {
        STATICS.get().core_build_shockwave
    }

    pub fn core_build_block() -> &'static Effect {
        STATICS.get().core_build_block
    }

    pub fn point_shockwave() -> &'static Effect {
        STATICS.get().point_shockwave
    }

    pub fn move_command() -> &'static Effect {
        STATICS.get().move_command
    }

    pub fn attack_command() -> &'static Effect {
        STATICS.get().attack_command
    }

    pub fn command_send() -> &'static Effect {
        STATICS.get().command_send
    }

    pub fn upgrade_core() -> &'static Effect {
        STATICS.get().upgrade_core
    }

    pub fn upgrade_core_bloom() -> &'static Effect {
        STATICS.get().upgrade_core_bloom
    }

    pub fn place_block() -> &'static Effect {
        STATICS.get().place_block
    }

    pub fn core_launch_construct() -> &'static Effect {
        STATICS.get().core_launch_construct
    }

    pub fn tap_block() -> &'static Effect {
        STATICS.get().tap_block
    }

    pub fn break_block() -> &'static Effect {
        STATICS.get().break_block
    }

    pub fn payload_deposit() -> &'static Effect {
        STATICS.get().payload_deposit
    }

    pub fn select() -> &'static Effect {
        STATICS.get().select
    }

    pub fn smoke() -> &'static Effect {
        STATICS.get().smoke
    }

    pub fn fall_smoke() -> &'static Effect {
        STATICS.get().fall_smoke
    }

    pub fn unit_wreck() -> &'static Effect {
        STATICS.get().unit_wreck
    }

    pub fn rocket_smoke() -> &'static Effect {
        STATICS.get().rocket_smoke
    }

    pub fn rocket_smoke_large() -> &'static Effect {
        STATICS.get().rocket_smoke_large
    }

    pub fn magmasmoke() -> &'static Effect {
        STATICS.get().magmasmoke
    }

    pub fn spawn() -> &'static Effect {
        STATICS.get().spawn
    }

    pub fn unit_assemble() -> &'static Effect {
        STATICS.get().unit_assemble
    }

    pub fn padlaunch() -> &'static Effect {
        STATICS.get().padlaunch
    }

    pub fn break_prop() -> &'static Effect {
        STATICS.get().break_prop
    }

    pub fn unit_drop() -> &'static Effect {
        STATICS.get().unit_drop
    }

    pub fn unit_land() -> &'static Effect {
        STATICS.get().unit_land
    }

    pub fn unit_dust() -> &'static Effect {
        STATICS.get().unit_dust
    }

    pub fn unit_land_small() -> &'static Effect {
        STATICS.get().unit_land_small
    }

    pub fn unit_pickup() -> &'static Effect {
        STATICS.get().unit_pickup
    }

    pub fn crawl_dust() -> &'static Effect {
        STATICS.get().crawl_dust
    }

    pub fn land_shock() -> &'static Effect {
        STATICS.get().land_shock
    }

    pub fn pickup() -> &'static Effect {
        STATICS.get().pickup
    }

    pub fn spark_explosion() -> &'static Effect {
        STATICS.get().spark_explosion
    }

    pub fn titan_explosion() -> &'static Effect {
        STATICS.get().titan_explosion
    }

    pub fn titan_explosion_large() -> &'static Effect {
        STATICS.get().titan_explosion_large
    }

    pub fn titan_explosion_small() -> &'static Effect {
        STATICS.get().titan_explosion_small
    }

    pub fn titan_explosion_frag() -> &'static Effect {
        STATICS.get().titan_explosion_frag
    }

    pub fn titan_smoke() -> &'static Effect {
        STATICS.get().titan_smoke
    }

    pub fn titan_smoke_large() -> &'static Effect {
        STATICS.get().titan_smoke_large
    }

    pub fn titan_smoke_small() -> &'static Effect {
        STATICS.get().titan_smoke_small
    }

    pub fn core_explosion() -> &'static Effect {
        STATICS.get().core_explosion
    }

    pub fn smoke_aoe_cloud() -> &'static Effect {
        STATICS.get().smoke_aoe_cloud
    }

    pub fn missile_trail_smoke() -> &'static Effect {
        STATICS.get().missile_trail_smoke
    }

    pub fn missile_trail_smoke_small() -> &'static Effect {
        STATICS.get().missile_trail_smoke_small
    }

    pub fn neoplasm_splat() -> &'static Effect {
        STATICS.get().neoplasm_splat
    }

    pub fn scathe_explosion() -> &'static Effect {
        STATICS.get().scathe_explosion
    }

    pub fn scathe_explosion_small() -> &'static Effect {
        STATICS.get().scathe_explosion_small
    }

    pub fn scathe_light() -> &'static Effect {
        STATICS.get().scathe_light
    }

    pub fn scathe_light_small() -> &'static Effect {
        STATICS.get().scathe_light_small
    }

    pub fn titan_light_small() -> &'static Effect {
        STATICS.get().titan_light_small
    }

    pub fn scathe_slash() -> &'static Effect {
        STATICS.get().scathe_slash
    }

    pub fn dynamic_spikes() -> &'static Effect {
        STATICS.get().dynamic_spikes
    }

    pub fn green_bomb() -> &'static Effect {
        STATICS.get().green_bomb
    }

    pub fn green_laser_charge() -> &'static Effect {
        STATICS.get().green_laser_charge
    }

    pub fn green_laser_charge_small() -> &'static Effect {
        STATICS.get().green_laser_charge_small
    }

    pub fn green_cloud() -> &'static Effect {
        STATICS.get().green_cloud
    }

    pub fn heal_wave_dynamic() -> &'static Effect {
        STATICS.get().heal_wave_dynamic
    }

    pub fn heal_wave() -> &'static Effect {
        STATICS.get().heal_wave
    }

    pub fn heal() -> &'static Effect {
        STATICS.get().heal
    }

    pub fn dynamic_wave() -> &'static Effect {
        STATICS.get().dynamic_wave
    }

    pub fn shield_wave() -> &'static Effect {
        STATICS.get().shield_wave
    }

    pub fn shield_apply() -> &'static Effect {
        STATICS.get().shield_apply
    }

    pub fn disperse_trail() -> &'static Effect {
        STATICS.get().disperse_trail
    }

    pub fn hit_bullet_small() -> &'static Effect {
        STATICS.get().hit_bullet_small
    }

    pub fn hit_bullet_color() -> &'static Effect {
        STATICS.get().hit_bullet_color
    }

    pub fn hit_squares_color() -> &'static Effect {
        STATICS.get().hit_squares_color
    }

    pub fn square_wave_effect() -> &'static Effect {
        STATICS.get().square_wave_effect
    }

    pub fn hit_fuse() -> &'static Effect {
        STATICS.get().hit_fuse
    }

    pub fn hit_bullet_big() -> &'static Effect {
        STATICS.get().hit_bullet_big
    }

    pub fn hit_flame_small() -> &'static Effect {
        STATICS.get().hit_flame_small
    }

    pub fn hit_flame_plasma() -> &'static Effect {
        STATICS.get().hit_flame_plasma
    }

    pub fn hit_liquid() -> &'static Effect {
        STATICS.get().hit_liquid
    }

    pub fn hit_laser_blast() -> &'static Effect {
        STATICS.get().hit_laser_blast
    }

    pub fn hit_emp_spark() -> &'static Effect {
        STATICS.get().hit_emp_spark
    }

    pub fn hit_lancer() -> &'static Effect {
        STATICS.get().hit_lancer
    }

    pub fn hit_lancer_low() -> &'static Effect {
        STATICS.get().hit_lancer_low
    }

    pub fn hit_beam() -> &'static Effect {
        STATICS.get().hit_beam
    }

    pub fn hit_flame_beam() -> &'static Effect {
        STATICS.get().hit_flame_beam
    }

    pub fn hit_meltdown() -> &'static Effect {
        STATICS.get().hit_meltdown
    }

    pub fn hit_melt_heal() -> &'static Effect {
        STATICS.get().hit_melt_heal
    }

    pub fn inst_bomb() -> &'static Effect {
        STATICS.get().inst_bomb
    }

    pub fn inst_trail() -> &'static Effect {
        STATICS.get().inst_trail
    }

    pub fn inst_shoot() -> &'static Effect {
        STATICS.get().inst_shoot
    }

    pub fn inst_hit() -> &'static Effect {
        STATICS.get().inst_hit
    }

    pub fn hit_laser() -> &'static Effect {
        STATICS.get().hit_laser
    }

    pub fn hit_laser_color() -> &'static Effect {
        STATICS.get().hit_laser_color
    }

    pub fn despawn() -> &'static Effect {
        STATICS.get().despawn
    }

    pub fn air_bubble() -> &'static Effect {
        STATICS.get().air_bubble
    }

    pub fn flak_explosion() -> &'static Effect {
        STATICS.get().flak_explosion
    }

    pub fn plastic_explosion() -> &'static Effect {
        STATICS.get().plastic_explosion
    }

    pub fn plastic_explosion_flak() -> &'static Effect {
        STATICS.get().plastic_explosion_flak
    }

    pub fn blast_explosion() -> &'static Effect {
        STATICS.get().blast_explosion
    }

    pub fn sap_explosion() -> &'static Effect {
        STATICS.get().sap_explosion
    }

    pub fn massive_explosion() -> &'static Effect {
        STATICS.get().massive_explosion
    }

    pub fn artillery_trail() -> &'static Effect {
        STATICS.get().artillery_trail
    }

    pub fn incend_trail() -> &'static Effect {
        STATICS.get().incend_trail
    }

    pub fn missile_trail() -> &'static Effect {
        STATICS.get().missile_trail
    }

    pub fn missile_trail_short() -> &'static Effect {
        STATICS.get().missile_trail_short
    }

    pub fn bullet_spark_smoke_trail_small() -> &'static Effect {
        STATICS.get().bullet_spark_smoke_trail_small
    }

    pub fn color_trail() -> &'static Effect {
        STATICS.get().color_trail
    }

    pub fn absorb() -> &'static Effect {
        STATICS.get().absorb
    }

    pub fn force_shrink() -> &'static Effect {
        STATICS.get().force_shrink
    }

    pub fn flak_explosion_big() -> &'static Effect {
        STATICS.get().flak_explosion_big
    }

    pub fn burning() -> &'static Effect {
        STATICS.get().burning
    }

    pub fn fire_remove() -> &'static Effect {
        STATICS.get().fire_remove
    }

    pub fn fire() -> &'static Effect {
        STATICS.get().fire
    }

    pub fn fire_hit() -> &'static Effect {
        STATICS.get().fire_hit
    }

    pub fn fire_smoke() -> &'static Effect {
        STATICS.get().fire_smoke
    }

    pub fn neoplasm_heal() -> &'static Effect {
        STATICS.get().neoplasm_heal
    }

    pub fn steam() -> &'static Effect {
        STATICS.get().steam
    }

    pub fn vent_steam() -> &'static Effect {
        STATICS.get().vent_steam
    }

    pub fn drill_steam() -> &'static Effect {
        STATICS.get().drill_steam
    }

    pub fn flux_vapor() -> &'static Effect {
        STATICS.get().flux_vapor
    }

    pub fn corrosion_vapor() -> &'static Effect {
        STATICS.get().corrosion_vapor
    }

    pub fn vapor() -> &'static Effect {
        STATICS.get().vapor
    }

    pub fn vapor_small() -> &'static Effect {
        STATICS.get().vapor_small
    }

    pub fn fireballsmoke() -> &'static Effect {
        STATICS.get().fireballsmoke
    }

    pub fn ballfire() -> &'static Effect {
        STATICS.get().ballfire
    }

    pub fn freezing() -> &'static Effect {
        STATICS.get().freezing
    }

    pub fn melting() -> &'static Effect {
        STATICS.get().melting
    }

    pub fn wet() -> &'static Effect {
        STATICS.get().wet
    }

    pub fn muddy() -> &'static Effect {
        STATICS.get().muddy
    }

    pub fn sapped() -> &'static Effect {
        STATICS.get().sapped
    }

    pub fn electrified() -> &'static Effect {
        STATICS.get().electrified
    }

    pub fn spore_slowed() -> &'static Effect {
        STATICS.get().spore_slowed
    }

    pub fn oily() -> &'static Effect {
        STATICS.get().oily
    }

    pub fn overdriven() -> &'static Effect {
        STATICS.get().overdriven
    }

    pub fn overclocked() -> &'static Effect {
        STATICS.get().overclocked
    }

    pub fn drop_item() -> &'static Effect {
        STATICS.get().drop_item
    }

    pub fn shockwave() -> &'static Effect {
        STATICS.get().shockwave
    }

    pub fn shockwave_smaller() -> &'static Effect {
        STATICS.get().shockwave_smaller
    }

    pub fn big_shockwave() -> &'static Effect {
        STATICS.get().big_shockwave
    }

    pub fn spawn_shockwave() -> &'static Effect {
        STATICS.get().spawn_shockwave
    }

    pub fn pod_land_shockwave() -> &'static Effect {
        STATICS.get().pod_land_shockwave
    }

    pub fn explosion() -> &'static Effect {
        STATICS.get().explosion
    }

    pub fn dynamic_explosion() -> &'static Effect {
        STATICS.get().dynamic_explosion
    }

    pub fn reactor_explosion() -> &'static Effect {
        STATICS.get().reactor_explosion
    }

    pub fn impact_reactor_explosion() -> &'static Effect {
        STATICS.get().impact_reactor_explosion
    }

    pub fn block_explosion_smoke() -> &'static Effect {
        STATICS.get().block_explosion_smoke
    }

    pub fn steam_cool_smoke() -> &'static Effect {
        STATICS.get().steam_cool_smoke
    }

    pub fn smoke_puff() -> &'static Effect {
        STATICS.get().smoke_puff
    }

    pub fn shoot_small() -> &'static Effect {
        STATICS.get().shoot_small
    }

    pub fn shoot_small_color() -> &'static Effect {
        STATICS.get().shoot_small_color
    }

    pub fn shoot_heal() -> &'static Effect {
        STATICS.get().shoot_heal
    }

    pub fn shoot_heal_yellow() -> &'static Effect {
        STATICS.get().shoot_heal_yellow
    }

    pub fn shoot_small_smoke() -> &'static Effect {
        STATICS.get().shoot_small_smoke
    }

    pub fn shoot_big() -> &'static Effect {
        STATICS.get().shoot_big
    }

    pub fn shoot_big2() -> &'static Effect {
        STATICS.get().shoot_big2
    }

    pub fn shoot_big_color() -> &'static Effect {
        STATICS.get().shoot_big_color
    }

    pub fn shoot_scepter_secondary() -> &'static Effect {
        STATICS.get().shoot_scepter_secondary
    }

    pub fn shoot_quell_pulse() -> &'static Effect {
        STATICS.get().shoot_quell_pulse
    }

    pub fn shoot_titan() -> &'static Effect {
        STATICS.get().shoot_titan
    }

    pub fn shoot_big_smoke() -> &'static Effect {
        STATICS.get().shoot_big_smoke
    }

    pub fn shoot_big_smoke2() -> &'static Effect {
        STATICS.get().shoot_big_smoke2
    }

    pub fn shoot_smoke_disperse() -> &'static Effect {
        STATICS.get().shoot_smoke_disperse
    }

    pub fn shoot_smoke_square() -> &'static Effect {
        STATICS.get().shoot_smoke_square
    }

    pub fn shoot_smoke_square_sparse() -> &'static Effect {
        STATICS.get().shoot_smoke_square_sparse
    }

    pub fn shoot_smoke_square_big() -> &'static Effect {
        STATICS.get().shoot_smoke_square_big
    }

    pub fn shoot_smoke_titan() -> &'static Effect {
        STATICS.get().shoot_smoke_titan
    }

    pub fn shoot_smoke_smite() -> &'static Effect {
        STATICS.get().shoot_smoke_smite
    }

    pub fn shoot_smoke_missile() -> &'static Effect {
        STATICS.get().shoot_smoke_missile
    }

    pub fn shoot_smoke_missile_color() -> &'static Effect {
        STATICS.get().shoot_smoke_missile_color
    }

    pub fn regen_particle() -> &'static Effect {
        STATICS.get().regen_particle
    }

    pub fn regen_suppress_particle() -> &'static Effect {
        STATICS.get().regen_suppress_particle
    }

    pub fn regen_suppress_seek() -> &'static Effect {
        STATICS.get().regen_suppress_seek
    }

    pub fn surge_cruci_smoke() -> &'static Effect {
        STATICS.get().surge_cruci_smoke
    }

    pub fn neoplasia_smoke() -> &'static Effect {
        STATICS.get().neoplasia_smoke
    }

    pub fn heat_reactor_smoke() -> &'static Effect {
        STATICS.get().heat_reactor_smoke
    }

    pub fn circle_color_spark() -> &'static Effect {
        STATICS.get().circle_color_spark
    }

    pub fn color_spark() -> &'static Effect {
        STATICS.get().color_spark
    }

    pub fn color_spark_big() -> &'static Effect {
        STATICS.get().color_spark_big
    }

    pub fn rand_life_spark() -> &'static Effect {
        STATICS.get().rand_life_spark
    }

    pub fn shoot_payload_driver() -> &'static Effect {
        STATICS.get().shoot_payload_driver
    }

    pub fn shoot_small_flame() -> &'static Effect {
        STATICS.get().shoot_small_flame
    }

    pub fn shoot_pyra_flame() -> &'static Effect {
        STATICS.get().shoot_pyra_flame
    }

    pub fn shoot_liquid() -> &'static Effect {
        STATICS.get().shoot_liquid
    }

    pub fn casing1() -> &'static Effect {
        STATICS.get().casing1
    }

    pub fn casing2() -> &'static Effect {
        STATICS.get().casing2
    }

    pub fn casing3() -> &'static Effect {
        STATICS.get().casing3
    }

    pub fn casing4() -> &'static Effect {
        STATICS.get().casing4
    }

    pub fn casing2_double() -> &'static Effect {
        STATICS.get().casing2_double
    }

    pub fn casing3_double() -> &'static Effect {
        STATICS.get().casing3_double
    }

    pub fn rail_shoot() -> &'static Effect {
        STATICS.get().rail_shoot
    }

    pub fn rail_trail() -> &'static Effect {
        STATICS.get().rail_trail
    }

    pub fn rail_hit() -> &'static Effect {
        STATICS.get().rail_hit
    }

    pub fn lancer_laser_shoot() -> &'static Effect {
        STATICS.get().lancer_laser_shoot
    }

    pub fn lancer_laser_shoot_smoke() -> &'static Effect {
        STATICS.get().lancer_laser_shoot_smoke
    }

    pub fn lancer_laser_charge() -> &'static Effect {
        STATICS.get().lancer_laser_charge
    }

    pub fn lancer_laser_charge_begin() -> &'static Effect {
        STATICS.get().lancer_laser_charge_begin
    }

    pub fn lightning_charge() -> &'static Effect {
        STATICS.get().lightning_charge
    }

    pub fn spark_shoot() -> &'static Effect {
        STATICS.get().spark_shoot
    }

    pub fn lightning_shoot() -> &'static Effect {
        STATICS.get().lightning_shoot
    }

    pub fn thorium_shoot() -> &'static Effect {
        STATICS.get().thorium_shoot
    }

    pub fn reactorsmoke() -> &'static Effect {
        STATICS.get().reactorsmoke
    }

    pub fn redgeneratespark() -> &'static Effect {
        STATICS.get().redgeneratespark
    }

    pub fn turbinegenerate() -> &'static Effect {
        STATICS.get().turbinegenerate
    }

    pub fn generatespark() -> &'static Effect {
        STATICS.get().generatespark
    }

    pub fn fuelburn() -> &'static Effect {
        STATICS.get().fuelburn
    }

    pub fn incinerate_slag() -> &'static Effect {
        STATICS.get().incinerate_slag
    }

    pub fn core_burn() -> &'static Effect {
        STATICS.get().core_burn
    }

    pub fn plasticburn() -> &'static Effect {
        STATICS.get().plasticburn
    }

    pub fn conveyor_poof() -> &'static Effect {
        STATICS.get().conveyor_poof
    }

    pub fn pulverize() -> &'static Effect {
        STATICS.get().pulverize
    }

    pub fn pulverize_red() -> &'static Effect {
        STATICS.get().pulverize_red
    }

    pub fn pulverize_small() -> &'static Effect {
        STATICS.get().pulverize_small
    }

    pub fn pulverize_medium() -> &'static Effect {
        STATICS.get().pulverize_medium
    }

    pub fn unit_mine() -> &'static Effect {
        STATICS.get().unit_mine
    }

    pub fn producesmoke() -> &'static Effect {
        STATICS.get().producesmoke
    }

    pub fn artillery_trail_smoke() -> &'static Effect {
        STATICS.get().artillery_trail_smoke
    }

    pub fn smoke_cloud() -> &'static Effect {
        STATICS.get().smoke_cloud
    }

    pub fn smeltsmoke() -> &'static Effect {
        STATICS.get().smeltsmoke
    }

    pub fn coal_smeltsmoke() -> &'static Effect {
        STATICS.get().coal_smeltsmoke
    }

    pub fn formsmoke() -> &'static Effect {
        STATICS.get().formsmoke
    }

    pub fn blastsmoke() -> &'static Effect {
        STATICS.get().blastsmoke
    }

    pub fn lava() -> &'static Effect {
        STATICS.get().lava
    }

    pub fn dooropen() -> &'static Effect {
        STATICS.get().dooropen
    }

    pub fn doorclose() -> &'static Effect {
        STATICS.get().doorclose
    }

    pub fn dooropenlarge() -> &'static Effect {
        STATICS.get().dooropenlarge
    }

    pub fn doorcloselarge() -> &'static Effect {
        STATICS.get().doorcloselarge
    }

    pub fn generate() -> &'static Effect {
        STATICS.get().generate
    }

    pub fn mine_wall_small() -> &'static Effect {
        STATICS.get().mine_wall_small
    }

    pub fn mine_small() -> &'static Effect {
        STATICS.get().mine_small
    }

    pub fn mine() -> &'static Effect {
        STATICS.get().mine
    }

    pub fn mine_big() -> &'static Effect {
        STATICS.get().mine_big
    }

    pub fn mine_huge() -> &'static Effect {
        STATICS.get().mine_huge
    }

    pub fn mine_impact() -> &'static Effect {
        STATICS.get().mine_impact
    }

    pub fn mine_impact_wave() -> &'static Effect {
        STATICS.get().mine_impact_wave
    }

    pub fn payload_receive() -> &'static Effect {
        STATICS.get().payload_receive
    }

    pub fn teleport_activate() -> &'static Effect {
        STATICS.get().teleport_activate
    }

    pub fn teleport() -> &'static Effect {
        STATICS.get().teleport
    }

    pub fn teleport_out() -> &'static Effect {
        STATICS.get().teleport_out
    }

    pub fn ripple() -> &'static Effect {
        STATICS.get().ripple
    }

    pub fn bubble() -> &'static Effect {
        STATICS.get().bubble
    }

    pub fn launch_accelerator() -> &'static Effect {
        STATICS.get().launch_accelerator
    }

    pub fn launch() -> &'static Effect {
        STATICS.get().launch
    }

    pub fn launch_pod() -> &'static Effect {
        STATICS.get().launch_pod
    }

    pub fn heal_wave_mend() -> &'static Effect {
        STATICS.get().heal_wave_mend
    }

    pub fn overdrive_wave() -> &'static Effect {
        STATICS.get().overdrive_wave
    }

    pub fn heal_block() -> &'static Effect {
        STATICS.get().heal_block
    }

    pub fn heal_block_full() -> &'static Effect {
        STATICS.get().heal_block_full
    }

    pub fn rotate_block() -> &'static Effect {
        STATICS.get().rotate_block
    }

    pub fn light_block() -> &'static Effect {
        STATICS.get().light_block
    }

    pub fn overdrive_block_full() -> &'static Effect {
        STATICS.get().overdrive_block_full
    }

    pub fn shield_break() -> &'static Effect {
        STATICS.get().shield_break
    }

    pub fn arc_shield_break() -> &'static Effect {
        STATICS.get().arc_shield_break
    }

    pub fn core_land_dust() -> &'static Effect {
        STATICS.get().core_land_dust
    }

    pub fn pod_land_dust() -> &'static Effect {
        STATICS.get().pod_land_dust
    }

    pub fn unit_shield_break() -> &'static Effect {
        STATICS.get().unit_shield_break
    }

    pub fn chain_lightning() -> &'static Effect {
        STATICS.get().chain_lightning
    }

    pub fn chain_emp() -> &'static Effect {
        STATICS.get().chain_emp
    }

    pub fn leg_destroy() -> &'static Effect {
        STATICS.get().leg_destroy
    }

    pub fn debug_line() -> &'static Effect {
        STATICS.get().debug_line
    }

    pub fn debug_rect() -> &'static Effect {
        STATICS.get().debug_rect
    }

    /// The field names, in declaration order (reflection on the Java class).
    pub const NAMES: &'static [&'static str] = &[
        "none",
        "blockCrash",
        "trailFade",
        "unitSpawn",
        "unitCapKill",
        "unitEnvKill",
        "unitControl",
        "unitDespawn",
        "unitSpirit",
        "itemTransfer",
        "pointBeam",
        "pointHit",
        "hitScepterSecondary",
        "lightning",
        "coreBuildShockwave",
        "coreBuildBlock",
        "pointShockwave",
        "moveCommand",
        "attackCommand",
        "commandSend",
        "upgradeCore",
        "upgradeCoreBloom",
        "placeBlock",
        "coreLaunchConstruct",
        "tapBlock",
        "breakBlock",
        "payloadDeposit",
        "select",
        "smoke",
        "fallSmoke",
        "unitWreck",
        "rocketSmoke",
        "rocketSmokeLarge",
        "magmasmoke",
        "spawn",
        "unitAssemble",
        "padlaunch",
        "breakProp",
        "unitDrop",
        "unitLand",
        "unitDust",
        "unitLandSmall",
        "unitPickup",
        "crawlDust",
        "landShock",
        "pickup",
        "sparkExplosion",
        "titanExplosion",
        "titanExplosionLarge",
        "titanExplosionSmall",
        "titanExplosionFrag",
        "titanSmoke",
        "titanSmokeLarge",
        "titanSmokeSmall",
        "coreExplosion",
        "smokeAoeCloud",
        "missileTrailSmoke",
        "missileTrailSmokeSmall",
        "neoplasmSplat",
        "scatheExplosion",
        "scatheExplosionSmall",
        "scatheLight",
        "scatheLightSmall",
        "titanLightSmall",
        "scatheSlash",
        "dynamicSpikes",
        "greenBomb",
        "greenLaserCharge",
        "greenLaserChargeSmall",
        "greenCloud",
        "healWaveDynamic",
        "healWave",
        "heal",
        "dynamicWave",
        "shieldWave",
        "shieldApply",
        "disperseTrail",
        "hitBulletSmall",
        "hitBulletColor",
        "hitSquaresColor",
        "squareWaveEffect",
        "hitFuse",
        "hitBulletBig",
        "hitFlameSmall",
        "hitFlamePlasma",
        "hitLiquid",
        "hitLaserBlast",
        "hitEmpSpark",
        "hitLancer",
        "hitLancerLow",
        "hitBeam",
        "hitFlameBeam",
        "hitMeltdown",
        "hitMeltHeal",
        "instBomb",
        "instTrail",
        "instShoot",
        "instHit",
        "hitLaser",
        "hitLaserColor",
        "despawn",
        "airBubble",
        "flakExplosion",
        "plasticExplosion",
        "plasticExplosionFlak",
        "blastExplosion",
        "sapExplosion",
        "massiveExplosion",
        "artilleryTrail",
        "incendTrail",
        "missileTrail",
        "missileTrailShort",
        "bulletSparkSmokeTrailSmall",
        "colorTrail",
        "absorb",
        "forceShrink",
        "flakExplosionBig",
        "burning",
        "fireRemove",
        "fire",
        "fireHit",
        "fireSmoke",
        "neoplasmHeal",
        "steam",
        "ventSteam",
        "drillSteam",
        "fluxVapor",
        "corrosionVapor",
        "vapor",
        "vaporSmall",
        "fireballsmoke",
        "ballfire",
        "freezing",
        "melting",
        "wet",
        "muddy",
        "sapped",
        "electrified",
        "sporeSlowed",
        "oily",
        "overdriven",
        "overclocked",
        "dropItem",
        "shockwave",
        "shockwaveSmaller",
        "bigShockwave",
        "spawnShockwave",
        "podLandShockwave",
        "explosion",
        "dynamicExplosion",
        "reactorExplosion",
        "impactReactorExplosion",
        "blockExplosionSmoke",
        "steamCoolSmoke",
        "smokePuff",
        "shootSmall",
        "shootSmallColor",
        "shootHeal",
        "shootHealYellow",
        "shootSmallSmoke",
        "shootBig",
        "shootBig2",
        "shootBigColor",
        "shootScepterSecondary",
        "shootQuellPulse",
        "shootTitan",
        "shootBigSmoke",
        "shootBigSmoke2",
        "shootSmokeDisperse",
        "shootSmokeSquare",
        "shootSmokeSquareSparse",
        "shootSmokeSquareBig",
        "shootSmokeTitan",
        "shootSmokeSmite",
        "shootSmokeMissile",
        "shootSmokeMissileColor",
        "regenParticle",
        "regenSuppressParticle",
        "regenSuppressSeek",
        "surgeCruciSmoke",
        "neoplasiaSmoke",
        "heatReactorSmoke",
        "circleColorSpark",
        "colorSpark",
        "colorSparkBig",
        "randLifeSpark",
        "shootPayloadDriver",
        "shootSmallFlame",
        "shootPyraFlame",
        "shootLiquid",
        "casing1",
        "casing2",
        "casing3",
        "casing4",
        "casing2Double",
        "casing3Double",
        "railShoot",
        "railTrail",
        "railHit",
        "lancerLaserShoot",
        "lancerLaserShootSmoke",
        "lancerLaserCharge",
        "lancerLaserChargeBegin",
        "lightningCharge",
        "sparkShoot",
        "lightningShoot",
        "thoriumShoot",
        "reactorsmoke",
        "redgeneratespark",
        "turbinegenerate",
        "generatespark",
        "fuelburn",
        "incinerateSlag",
        "coreBurn",
        "plasticburn",
        "conveyorPoof",
        "pulverize",
        "pulverizeRed",
        "pulverizeSmall",
        "pulverizeMedium",
        "unitMine",
        "producesmoke",
        "artilleryTrailSmoke",
        "smokeCloud",
        "smeltsmoke",
        "coalSmeltsmoke",
        "formsmoke",
        "blastsmoke",
        "lava",
        "dooropen",
        "doorclose",
        "dooropenlarge",
        "doorcloselarge",
        "generate",
        "mineWallSmall",
        "mineSmall",
        "mine",
        "mineBig",
        "mineHuge",
        "mineImpact",
        "mineImpactWave",
        "payloadReceive",
        "teleportActivate",
        "teleport",
        "teleportOut",
        "ripple",
        "bubble",
        "launchAccelerator",
        "launch",
        "launchPod",
        "healWaveMend",
        "overdriveWave",
        "healBlock",
        "healBlockFull",
        "rotateBlock",
        "lightBlock",
        "overdriveBlockFull",
        "shieldBreak",
        "arcShieldBreak",
        "coreLandDust",
        "podLandDust",
        "unitShieldBreak",
        "chainLightning",
        "chainEmp",
        "legDestroy",
        "debugLine",
        "debugRect",
    ];

    /// The value of the static field `name` (reflection).
    pub fn by_name(name: &str) -> Option<&'static Effect> {
        let s = STATICS.get();
        Some(match name {
            "none" => s.none,
            "blockCrash" => s.block_crash,
            "trailFade" => s.trail_fade,
            "unitSpawn" => s.unit_spawn,
            "unitCapKill" => s.unit_cap_kill,
            "unitEnvKill" => s.unit_env_kill,
            "unitControl" => s.unit_control,
            "unitDespawn" => s.unit_despawn,
            "unitSpirit" => s.unit_spirit,
            "itemTransfer" => s.item_transfer,
            "pointBeam" => s.point_beam,
            "pointHit" => s.point_hit,
            "hitScepterSecondary" => s.hit_scepter_secondary,
            "lightning" => s.lightning,
            "coreBuildShockwave" => s.core_build_shockwave,
            "coreBuildBlock" => s.core_build_block,
            "pointShockwave" => s.point_shockwave,
            "moveCommand" => s.move_command,
            "attackCommand" => s.attack_command,
            "commandSend" => s.command_send,
            "upgradeCore" => s.upgrade_core,
            "upgradeCoreBloom" => s.upgrade_core_bloom,
            "placeBlock" => s.place_block,
            "coreLaunchConstruct" => s.core_launch_construct,
            "tapBlock" => s.tap_block,
            "breakBlock" => s.break_block,
            "payloadDeposit" => s.payload_deposit,
            "select" => s.select,
            "smoke" => s.smoke,
            "fallSmoke" => s.fall_smoke,
            "unitWreck" => s.unit_wreck,
            "rocketSmoke" => s.rocket_smoke,
            "rocketSmokeLarge" => s.rocket_smoke_large,
            "magmasmoke" => s.magmasmoke,
            "spawn" => s.spawn,
            "unitAssemble" => s.unit_assemble,
            "padlaunch" => s.padlaunch,
            "breakProp" => s.break_prop,
            "unitDrop" => s.unit_drop,
            "unitLand" => s.unit_land,
            "unitDust" => s.unit_dust,
            "unitLandSmall" => s.unit_land_small,
            "unitPickup" => s.unit_pickup,
            "crawlDust" => s.crawl_dust,
            "landShock" => s.land_shock,
            "pickup" => s.pickup,
            "sparkExplosion" => s.spark_explosion,
            "titanExplosion" => s.titan_explosion,
            "titanExplosionLarge" => s.titan_explosion_large,
            "titanExplosionSmall" => s.titan_explosion_small,
            "titanExplosionFrag" => s.titan_explosion_frag,
            "titanSmoke" => s.titan_smoke,
            "titanSmokeLarge" => s.titan_smoke_large,
            "titanSmokeSmall" => s.titan_smoke_small,
            "coreExplosion" => s.core_explosion,
            "smokeAoeCloud" => s.smoke_aoe_cloud,
            "missileTrailSmoke" => s.missile_trail_smoke,
            "missileTrailSmokeSmall" => s.missile_trail_smoke_small,
            "neoplasmSplat" => s.neoplasm_splat,
            "scatheExplosion" => s.scathe_explosion,
            "scatheExplosionSmall" => s.scathe_explosion_small,
            "scatheLight" => s.scathe_light,
            "scatheLightSmall" => s.scathe_light_small,
            "titanLightSmall" => s.titan_light_small,
            "scatheSlash" => s.scathe_slash,
            "dynamicSpikes" => s.dynamic_spikes,
            "greenBomb" => s.green_bomb,
            "greenLaserCharge" => s.green_laser_charge,
            "greenLaserChargeSmall" => s.green_laser_charge_small,
            "greenCloud" => s.green_cloud,
            "healWaveDynamic" => s.heal_wave_dynamic,
            "healWave" => s.heal_wave,
            "heal" => s.heal,
            "dynamicWave" => s.dynamic_wave,
            "shieldWave" => s.shield_wave,
            "shieldApply" => s.shield_apply,
            "disperseTrail" => s.disperse_trail,
            "hitBulletSmall" => s.hit_bullet_small,
            "hitBulletColor" => s.hit_bullet_color,
            "hitSquaresColor" => s.hit_squares_color,
            "squareWaveEffect" => s.square_wave_effect,
            "hitFuse" => s.hit_fuse,
            "hitBulletBig" => s.hit_bullet_big,
            "hitFlameSmall" => s.hit_flame_small,
            "hitFlamePlasma" => s.hit_flame_plasma,
            "hitLiquid" => s.hit_liquid,
            "hitLaserBlast" => s.hit_laser_blast,
            "hitEmpSpark" => s.hit_emp_spark,
            "hitLancer" => s.hit_lancer,
            "hitLancerLow" => s.hit_lancer_low,
            "hitBeam" => s.hit_beam,
            "hitFlameBeam" => s.hit_flame_beam,
            "hitMeltdown" => s.hit_meltdown,
            "hitMeltHeal" => s.hit_melt_heal,
            "instBomb" => s.inst_bomb,
            "instTrail" => s.inst_trail,
            "instShoot" => s.inst_shoot,
            "instHit" => s.inst_hit,
            "hitLaser" => s.hit_laser,
            "hitLaserColor" => s.hit_laser_color,
            "despawn" => s.despawn,
            "airBubble" => s.air_bubble,
            "flakExplosion" => s.flak_explosion,
            "plasticExplosion" => s.plastic_explosion,
            "plasticExplosionFlak" => s.plastic_explosion_flak,
            "blastExplosion" => s.blast_explosion,
            "sapExplosion" => s.sap_explosion,
            "massiveExplosion" => s.massive_explosion,
            "artilleryTrail" => s.artillery_trail,
            "incendTrail" => s.incend_trail,
            "missileTrail" => s.missile_trail,
            "missileTrailShort" => s.missile_trail_short,
            "bulletSparkSmokeTrailSmall" => s.bullet_spark_smoke_trail_small,
            "colorTrail" => s.color_trail,
            "absorb" => s.absorb,
            "forceShrink" => s.force_shrink,
            "flakExplosionBig" => s.flak_explosion_big,
            "burning" => s.burning,
            "fireRemove" => s.fire_remove,
            "fire" => s.fire,
            "fireHit" => s.fire_hit,
            "fireSmoke" => s.fire_smoke,
            "neoplasmHeal" => s.neoplasm_heal,
            "steam" => s.steam,
            "ventSteam" => s.vent_steam,
            "drillSteam" => s.drill_steam,
            "fluxVapor" => s.flux_vapor,
            "corrosionVapor" => s.corrosion_vapor,
            "vapor" => s.vapor,
            "vaporSmall" => s.vapor_small,
            "fireballsmoke" => s.fireballsmoke,
            "ballfire" => s.ballfire,
            "freezing" => s.freezing,
            "melting" => s.melting,
            "wet" => s.wet,
            "muddy" => s.muddy,
            "sapped" => s.sapped,
            "electrified" => s.electrified,
            "sporeSlowed" => s.spore_slowed,
            "oily" => s.oily,
            "overdriven" => s.overdriven,
            "overclocked" => s.overclocked,
            "dropItem" => s.drop_item,
            "shockwave" => s.shockwave,
            "shockwaveSmaller" => s.shockwave_smaller,
            "bigShockwave" => s.big_shockwave,
            "spawnShockwave" => s.spawn_shockwave,
            "podLandShockwave" => s.pod_land_shockwave,
            "explosion" => s.explosion,
            "dynamicExplosion" => s.dynamic_explosion,
            "reactorExplosion" => s.reactor_explosion,
            "impactReactorExplosion" => s.impact_reactor_explosion,
            "blockExplosionSmoke" => s.block_explosion_smoke,
            "steamCoolSmoke" => s.steam_cool_smoke,
            "smokePuff" => s.smoke_puff,
            "shootSmall" => s.shoot_small,
            "shootSmallColor" => s.shoot_small_color,
            "shootHeal" => s.shoot_heal,
            "shootHealYellow" => s.shoot_heal_yellow,
            "shootSmallSmoke" => s.shoot_small_smoke,
            "shootBig" => s.shoot_big,
            "shootBig2" => s.shoot_big2,
            "shootBigColor" => s.shoot_big_color,
            "shootScepterSecondary" => s.shoot_scepter_secondary,
            "shootQuellPulse" => s.shoot_quell_pulse,
            "shootTitan" => s.shoot_titan,
            "shootBigSmoke" => s.shoot_big_smoke,
            "shootBigSmoke2" => s.shoot_big_smoke2,
            "shootSmokeDisperse" => s.shoot_smoke_disperse,
            "shootSmokeSquare" => s.shoot_smoke_square,
            "shootSmokeSquareSparse" => s.shoot_smoke_square_sparse,
            "shootSmokeSquareBig" => s.shoot_smoke_square_big,
            "shootSmokeTitan" => s.shoot_smoke_titan,
            "shootSmokeSmite" => s.shoot_smoke_smite,
            "shootSmokeMissile" => s.shoot_smoke_missile,
            "shootSmokeMissileColor" => s.shoot_smoke_missile_color,
            "regenParticle" => s.regen_particle,
            "regenSuppressParticle" => s.regen_suppress_particle,
            "regenSuppressSeek" => s.regen_suppress_seek,
            "surgeCruciSmoke" => s.surge_cruci_smoke,
            "neoplasiaSmoke" => s.neoplasia_smoke,
            "heatReactorSmoke" => s.heat_reactor_smoke,
            "circleColorSpark" => s.circle_color_spark,
            "colorSpark" => s.color_spark,
            "colorSparkBig" => s.color_spark_big,
            "randLifeSpark" => s.rand_life_spark,
            "shootPayloadDriver" => s.shoot_payload_driver,
            "shootSmallFlame" => s.shoot_small_flame,
            "shootPyraFlame" => s.shoot_pyra_flame,
            "shootLiquid" => s.shoot_liquid,
            "casing1" => s.casing1,
            "casing2" => s.casing2,
            "casing3" => s.casing3,
            "casing4" => s.casing4,
            "casing2Double" => s.casing2_double,
            "casing3Double" => s.casing3_double,
            "railShoot" => s.rail_shoot,
            "railTrail" => s.rail_trail,
            "railHit" => s.rail_hit,
            "lancerLaserShoot" => s.lancer_laser_shoot,
            "lancerLaserShootSmoke" => s.lancer_laser_shoot_smoke,
            "lancerLaserCharge" => s.lancer_laser_charge,
            "lancerLaserChargeBegin" => s.lancer_laser_charge_begin,
            "lightningCharge" => s.lightning_charge,
            "sparkShoot" => s.spark_shoot,
            "lightningShoot" => s.lightning_shoot,
            "thoriumShoot" => s.thorium_shoot,
            "reactorsmoke" => s.reactorsmoke,
            "redgeneratespark" => s.redgeneratespark,
            "turbinegenerate" => s.turbinegenerate,
            "generatespark" => s.generatespark,
            "fuelburn" => s.fuelburn,
            "incinerateSlag" => s.incinerate_slag,
            "coreBurn" => s.core_burn,
            "plasticburn" => s.plasticburn,
            "conveyorPoof" => s.conveyor_poof,
            "pulverize" => s.pulverize,
            "pulverizeRed" => s.pulverize_red,
            "pulverizeSmall" => s.pulverize_small,
            "pulverizeMedium" => s.pulverize_medium,
            "unitMine" => s.unit_mine,
            "producesmoke" => s.producesmoke,
            "artilleryTrailSmoke" => s.artillery_trail_smoke,
            "smokeCloud" => s.smoke_cloud,
            "smeltsmoke" => s.smeltsmoke,
            "coalSmeltsmoke" => s.coal_smeltsmoke,
            "formsmoke" => s.formsmoke,
            "blastsmoke" => s.blastsmoke,
            "lava" => s.lava,
            "dooropen" => s.dooropen,
            "doorclose" => s.doorclose,
            "dooropenlarge" => s.dooropenlarge,
            "doorcloselarge" => s.doorcloselarge,
            "generate" => s.generate,
            "mineWallSmall" => s.mine_wall_small,
            "mineSmall" => s.mine_small,
            "mine" => s.mine,
            "mineBig" => s.mine_big,
            "mineHuge" => s.mine_huge,
            "mineImpact" => s.mine_impact,
            "mineImpactWave" => s.mine_impact_wave,
            "payloadReceive" => s.payload_receive,
            "teleportActivate" => s.teleport_activate,
            "teleport" => s.teleport,
            "teleportOut" => s.teleport_out,
            "ripple" => s.ripple,
            "bubble" => s.bubble,
            "launchAccelerator" => s.launch_accelerator,
            "launch" => s.launch,
            "launchPod" => s.launch_pod,
            "healWaveMend" => s.heal_wave_mend,
            "overdriveWave" => s.overdrive_wave,
            "healBlock" => s.heal_block,
            "healBlockFull" => s.heal_block_full,
            "rotateBlock" => s.rotate_block,
            "lightBlock" => s.light_block,
            "overdriveBlockFull" => s.overdrive_block_full,
            "shieldBreak" => s.shield_break,
            "arcShieldBreak" => s.arc_shield_break,
            "coreLandDust" => s.core_land_dust,
            "podLandDust" => s.pod_land_dust,
            "unitShieldBreak" => s.unit_shield_break,
            "chainLightning" => s.chain_lightning,
            "chainEmp" => s.chain_emp,
            "legDestroy" => s.leg_destroy,
            "debugLine" => s.debug_line,
            "debugRect" => s.debug_rect,
            _ => return None,
        })
    }
}

