// port of: Mindustry-160.8/core/src/mindustry/content/Planets.java

use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::rand::Rand;
use arc_ext_g3d::math::geom::mat3_d::Mat3D;

use crate::graphics::g3d::generic_mesh::GenericMesh;
use crate::graphics::g3d::hex_mesh::HexMesh;
use crate::graphics::g3d::hex_sky_mesh::HexSkyMesh;
use crate::graphics::g3d::mat_mesh::MatMesh;
use crate::graphics::g3d::multi_mesh::MultiMesh;
use crate::graphics::g3d::noise_mesh::NoiseMesh;
use crate::graphics::g3d::sun_mesh::SunMesh;
use arc_core::math::geom::vector::Vector;


use crate::content::blocks::Blocks;
use crate::game::team::Team;
use crate::maps::planet::asteroid_generator::AsteroidGenerator;
use crate::maps::planet::erekir_planet_generator::ErekirPlanetGenerator;
use crate::maps::planet::serpulo_planet_generator::SerpuloPlanetGenerator;
use crate::maps::planet::tantros_planet_generator::TantrosPlanetGenerator;
use crate::graphics::pal::Pal;
use crate::type_::planet::Planet;
use crate::world::block::BlockT;
use crate::world::meta::attribute::Attribute;
use crate::world::meta::env::Env;

pub struct Planets;

crate::content_statics! {
    Planets {
        sun sun_opt set_sun: &'static Planet,
        erekir erekir_opt set_erekir: &'static Planet,
        tantros tantros_opt set_tantros: &'static Planet,
        serpulo serpulo_opt set_serpulo: &'static Planet,
        gier gier_opt set_gier: &'static Planet,
        notva notva_opt set_notva: &'static Planet,
        verilus verilus_opt set_verilus: &'static Planet,
    }
}

impl Planets {
    pub fn load() {
        let sun = Planet::new("sun", None, 4.0);
        sun.bloom.set(true);
        sun.accessible.set(false);
        *sun.mesh_loader.borrow_mut() = Some(Rc::new(|p| {
            Rc::new(SunMesh::new(
                p,
                4,
                5.0,
                0.3,
                1.7,
                1.2,
                1.0,
                1.1,
                vec![Color::value_of("ff7a38"), Color::value_of("ff9638"), Color::value_of("ffc64c"), Color::value_of("ffc64c"), Color::value_of("ffe371"), Color::value_of("f4ee8e")],
            )) as Rc<dyn GenericMesh>
        }));
        Self::set_sun(sun);

        let erekir = Planet::new_grid("erekir", Some(sun), 1.0, 2);
        erekir.generator.set(Some(ErekirPlanetGenerator::new()));
        *erekir.mesh_loader.borrow_mut() = Some(Rc::new(|p| Rc::new(HexMesh::new(p, 5)) as Rc<dyn GenericMesh>));
        *erekir.cloud_mesh_loader.borrow_mut() = Some(Rc::new(|p| {
            let mut c1 = Color::value_of("eba768");
            c1.a = 0.75;
            let mut c2 = Color::value_of("eea293");
            c2.a = 0.75;
            Some(Rc::new(MultiMesh::new(vec![
                Rc::new(HexSkyMesh::new(p, 2, 0.15, 0.14, 5, c1, 2, 0.42, 1.0, 0.43)) as Rc<dyn GenericMesh>,
                Rc::new(HexSkyMesh::new(p, 3, 0.6, 0.15, 5, c2, 2, 0.42, 1.2, 0.45)) as Rc<dyn GenericMesh>,
            ])) as Rc<dyn GenericMesh>)
        }));
        erekir.always_unlocked.set(true);
        erekir.land_cloud_color.set(Color::value_of("ed6542"));
        erekir.atmosphere_color.set(Color::value_of("f07218"));
        erekir.default_env.set(Env::scorching | Env::terrestrial);
        erekir.start_sector.set(10);
        erekir.atmosphere_rad_in.set(0.02);
        erekir.atmosphere_rad_out.set(0.3);
        erekir.tidal_lock.set(true);
        erekir.orbit_spacing.set(2.0);
        erekir.total_radius.set(erekir.total_radius.get() + 2.6);
        erekir.light_src_to.set(0.5);
        erekir.light_dst_from.set(0.2);
        erekir.clear_sector_on_lose.set(true);
        erekir.default_core.set(Some(Blocks::core_bastion()));
        erekir.icon_color.set(Color::value_of("ff9266"));
        erekir.enemy_build_speed_multiplier.set(0.4);
        erekir.allow_launch_to_numbered.set(false);
        erekir.update_lighting.set(false);

        erekir.default_attributes.borrow_mut().set(Attribute::heat(), 0.8);

        *erekir.rule_setter.borrow_mut() = std::rc::Rc::new(|r| {
            r.wave_team = Team::malis();
            r.place_range_check = false;
            r.hide_spawns = false;
            r.fog = true;
            r.static_fog = true;
            r.lighting = false;
            r.core_destroy_clear = true;
            r.only_deposit_core = true;
        });
        {
            let mut d = erekir.campaign_rule_defaults.borrow_mut();
            d.fog = true;
            d.hide_spawns = false;
            d.rts_ai = true;
        }

        erekir.unlocked_on_land.borrow_mut().push(Blocks::core_bastion());
        Self::set_erekir(erekir);

        // TODO names
        Self::set_gier(Self::make_asteroid("gier", erekir, Blocks::ferric_stone_wall(), Blocks::carbon_wall(), -5, 0.4, 7, 1.0, |g_| {
            g_.min.set(25);
            g_.max.set(35);
            g_.carbon_chance.set(0.6);
            g_.ice_chance.set(0.0);
            g_.beryl_chance.set(0.1);
        }));

        Self::set_notva(Self::make_asteroid("notva", sun, Blocks::ferric_stone_wall(), Blocks::beryllic_stone_wall(), -4, 0.55, 9, 1.3, |g_| {
            g_.beryl_chance.set(0.8);
            g_.ice_chance.set(0.0);
            g_.carbon_chance.set(0.01);
            g_.max.set(g_.max.get() + 2);
        }));

        let tantros = Planet::new_grid("tantros", Some(sun), 1.0, 2);
        tantros.generator.set(Some(TantrosPlanetGenerator::new()));
        *tantros.mesh_loader.borrow_mut() = Some(Rc::new(|p| Rc::new(HexMesh::new(p, 4)) as Rc<dyn GenericMesh>));
        tantros.accessible.set(false);
        tantros.visible.set(false);
        tantros.atmosphere_color.set(Color::value_of("3db899"));
        tantros.icon_color.set(Color::value_of("597be3"));
        tantros.start_sector.set(10);
        tantros.atmosphere_rad_in.set(-0.01);
        tantros.atmosphere_rad_out.set(0.3);
        tantros.default_env.set(Env::underwater | Env::terrestrial);
        *tantros.rule_setter.borrow_mut() = std::rc::Rc::new(|_r| {});
        Self::set_tantros(tantros);

        let serpulo = Planet::new_grid("serpulo", Some(sun), 1.0, 3);
        serpulo.load_planet_data.set(true);
        serpulo.generator.set(Some(SerpuloPlanetGenerator::new()));
        *serpulo.mesh_loader.borrow_mut() = Some(Rc::new(|p| Rc::new(HexMesh::new(p, 6)) as Rc<dyn GenericMesh>));
        *serpulo.cloud_mesh_loader.borrow_mut() = Some(Rc::new(|p| {
            let mut c1 = Color::default();
            c1.set_color(&Pal::spore);
            c1.mul_f(0.9);
            c1.a = 0.75;
            let mut c2 = Color::white;
            c2.lerp(&Pal::spore, 0.55);
            c2.a = 0.75;
            Some(Rc::new(MultiMesh::new(vec![
                Rc::new(HexSkyMesh::new(p, 11, 0.15, 0.13, 5, c1, 2, 0.45, 0.9, 0.38)) as Rc<dyn GenericMesh>,
                Rc::new(HexSkyMesh::new(p, 1, 0.6, 0.16, 5, c2, 2, 0.45, 1.0, 0.41)) as Rc<dyn GenericMesh>,
            ])) as Rc<dyn GenericMesh>)
        }));

        serpulo.enemy_factory_activation_delay.set(60.0 * 60.0 * 2.0);
        serpulo.launch_capacity_multiplier.set(0.5);
        serpulo.sector_seed.set(2);
        serpulo.allow_waves.set(true);
        serpulo.allow_legacy_launch_pads.set(true);
        serpulo.allow_sector_invasion.set(true);
        serpulo.allow_launch_schematics.set(true);
        serpulo.enemy_core_spawn_replace.set(true);
        serpulo.allow_launch_loadout.set(true);
        *serpulo.rule_setter.borrow_mut() = std::rc::Rc::new(|r| {
            r.wave_team = Team::crux();
            r.place_range_check = false;
            r.hide_spawns = true;
            r.derelict_repair = true;
            r.core_destroy_clear = true;
        });
        serpulo.show_rts_ai_rule.set(true);
        serpulo.icon_color.set(Color::value_of("7d4dff"));
        serpulo.atmosphere_color.set(Color::value_of("3c1b8f"));
        serpulo.atmosphere_rad_in.set(0.02);
        serpulo.atmosphere_rad_out.set(0.3);
        serpulo.start_sector.set(170);
        serpulo.always_unlocked.set(true);
        serpulo.allow_self_sector_launch.set(true);
        serpulo.land_cloud_color.set(*Pal::spore.cpy().set_a(0.5));

        *serpulo.sector_capture_replacements.borrow_mut() =
            vec![(Blocks::metal_tiles12(), Blocks::metal_tiles11()), (Blocks::metal_tiles6(), Blocks::metal_tiles10())];
        Self::set_serpulo(serpulo);

        Self::set_verilus(Self::make_asteroid("verilus", sun, Blocks::stone_wall(), Blocks::ice_wall(), -1, 0.5, 12, 2.0, |g_| {
            g_.beryl_chance.set(0.0);
            g_.ice_chance.set(0.6);
            g_.carbon_chance.set(0.1);
            g_.ferric_chance.set(0.0);
        }));
    }

    #[allow(clippy::too_many_arguments)]
    fn make_asteroid(
        name: &str,
        parent: &'static Planet,
        base: &'static dyn BlockT,
        tint: &'static dyn BlockT,
        seed: i32,
        tint_thresh: f32,
        pieces: i32,
        scale: f32,
        cgen: impl FnOnce(&AsteroidGenerator),
    ) -> &'static Planet {
        let p = Planet::new(name, Some(parent), 0.12);
        p.has_atmosphere.set(false);
        p.update_lighting.set(false);
        p.add_empty_sector();
        p.cam_radius.set(0.68 * scale);
        p.min_zoom.set(0.6);
        p.draw_orbit.set(false);
        p.accessible.set(false);
        p.clip_radius.set(2.0);
        p.default_env.set(Env::space);
        *p.icon.borrow_mut() = "commandRally".to_string();
        let g_ = AsteroidGenerator::new();
        cgen(g_);
        p.generator.set(Some(g_));
        *p.mesh_loader.borrow_mut() = Some(Rc::new(move |p| {
            p.icon_color.set(tint.map_color.get());
            let mut tinted = tint.map_color.get();
            tinted.a = 1.0 - tint.map_color.get().a;
            let mut meshes: Vec<Rc<dyn GenericMesh>> = Vec::new();
            let color = base.map_color.get();
            let mut rand = Rand::with_seed(p.id.get() as i64 + 2);

            meshes.push(Rc::new(NoiseMesh::new_two_color(p, seed, 2, p.radius.get(), 2, 0.55, 0.45, 14.0, color, tinted, 3, 0.6, 0.38, tint_thresh)));

            for j in 0..pieces {
                let m = NoiseMesh::new_two_color(p, seed + j + 1, 1, 0.022 + rand.random(0.039) * scale, 2, 0.6, 0.38, 20.0, color, tinted, 3, 0.6, 0.38, tint_thresh);
                let mut v = arc_core::math::geom::vec3::Vec3::default();
                v.set_to_random_direction_with(&mut rand);
                let l = rand.random_range(0.44, 1.4) * scale;
                v.set_length(l);
                let mut mat = Mat3D::new();
                mat.set_to_translation(&v);
                meshes.push(Rc::new(MatMesh::new(Rc::new(m), mat)));
            }

            Rc::new(MultiMesh::new(meshes)) as Rc<dyn GenericMesh>
        }));
        p
    }
}
