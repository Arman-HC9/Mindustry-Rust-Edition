// port of: Mindustry-160.8/core/src/mindustry/game/Waves.java

use arc_core::math::mathf::{java_fmax, Mathf};
use arc_core::math::rand::Rand;
use arc_core::rt::java::f2i;
use arc_core::struct_::seq::Seq;
use arc_core::util::structs::Structs;

use crate::content::items::Items;
use crate::content::status_effects::StatusEffects;
use crate::content::unit_types::UnitTypes;
use crate::game::spawn_group::SpawnGroup;
use crate::type_::item_stack::ItemStack;
use crate::type_::unit_type::UnitTypeT;

type Species = [&'static dyn UnitTypeT; 5];

#[derive(Default)]
pub struct Waves {
    spawns: Option<Seq<SpawnGroup>>,
    /// Stands for the fresh `new Seq<>()` Java returns while `UnitTypes` is not loaded.
    empty: Seq<SpawnGroup>,
}

impl Waves {
    pub const waveVersion: i32 = 7;

    pub fn new() -> Self {
        Self { spawns: None, empty: Seq::new() }
    }

    /// `get()`
    pub fn get(&mut self) -> &mut Seq<SpawnGroup> {
        if self.spawns.is_none() && UnitTypes::dagger_opt().is_some() {
            self.spawns = Some(Seq::with(vec![
            {
                let mut g = SpawnGroup::new(UnitTypes::dagger());
                g.end = 10;
                g.unit_scaling = 2.0;
                g.max = 30;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::crawler());
                g.begin = 4;
                g.end = 13;
                g.unit_amount = 2;
                g.unit_scaling = 1.5;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::flare());
                g.begin = 12;
                g.end = 16;
                g.unit_scaling = 1.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::dagger());
                g.begin = 11;
                g.unit_scaling = 1.7;
                g.spacing = 2;
                g.max = 4;
                g.shield_scaling = 25.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::pulsar());
                g.begin = 13;
                g.spacing = 3;
                g.unit_scaling = 0.5;
                g.max = 25;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::mace());
                g.begin = 7;
                g.spacing = 3;
                g.unit_scaling = 2.0;
                g.end = 30;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::dagger());
                g.begin = 12;
                g.unit_scaling = 1.0;
                g.unit_amount = 4;
                g.spacing = 2;
                g.shield_scaling = 20.0;
                g.max = 14;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::mace());
                g.begin = 28;
                g.spacing = 3;
                g.unit_scaling = 1.0;
                g.end = 40;
                g.shield_scaling = 20.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::spiroct());
                g.begin = 45;
                g.spacing = 3;
                g.unit_scaling = 1.0;
                g.max = 10;
                g.shield_scaling = 30.0;
                g.shields = 100.0;
                g.effect = Some(StatusEffects::overdrive());
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::pulsar());
                g.begin = 120;
                g.spacing = 2;
                g.unit_scaling = 3.0;
                g.unit_amount = 5;
                g.effect = Some(StatusEffects::overdrive());
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::flare());
                g.begin = 16;
                g.unit_scaling = 1.0;
                g.spacing = 2;
                g.shield_scaling = 20.0;
                g.max = 20;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::quasar());
                g.begin = 82;
                g.spacing = 3;
                g.unit_amount = 4;
                g.unit_scaling = 3.0;
                g.shield_scaling = 30.0;
                g.effect = Some(StatusEffects::overdrive());
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::pulsar());
                g.begin = 41;
                g.spacing = 5;
                g.unit_amount = 1;
                g.unit_scaling = 3.0;
                g.shields = 640.0;
                g.max = 25;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::fortress());
                g.begin = 40;
                g.spacing = 5;
                g.unit_amount = 2;
                g.unit_scaling = 2.0;
                g.max = 20;
                g.shield_scaling = 30.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::nova());
                g.begin = 35;
                g.spacing = 3;
                g.unit_amount = 4;
                g.effect = Some(StatusEffects::overdrive());
                g.items = Some(ItemStack::new(Items::blast_compound(), 60));
                g.end = 60;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::dagger());
                g.begin = 42;
                g.spacing = 3;
                g.unit_amount = 4;
                g.effect = Some(StatusEffects::overdrive());
                g.items = Some(ItemStack::new(Items::pyratite(), 100));
                g.end = 130;
                g.max = 30;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::horizon());
                g.begin = 40;
                g.unit_amount = 2;
                g.spacing = 2;
                g.unit_scaling = 2.0;
                g.shield_scaling = 20.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::flare());
                g.begin = 50;
                g.unit_amount = 4;
                g.unit_scaling = 3.0;
                g.spacing = 5;
                g.shields = 100.0;
                g.shield_scaling = 10.0;
                g.effect = Some(StatusEffects::overdrive());
                g.max = 20;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::zenith());
                g.begin = 50;
                g.unit_amount = 2;
                g.unit_scaling = 3.0;
                g.spacing = 5;
                g.max = 16;
                g.shield_scaling = 30.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::nova());
                g.begin = 53;
                g.unit_amount = 2;
                g.unit_scaling = 3.0;
                g.spacing = 4;
                g.shield_scaling = 30.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::atrax());
                g.begin = 31;
                g.unit_amount = 4;
                g.unit_scaling = 1.0;
                g.spacing = 3;
                g.shield_scaling = 10.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::scepter());
                g.begin = 41;
                g.unit_amount = 1;
                g.unit_scaling = 1.0;
                g.spacing = 30;
                g.shield_scaling = 30.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::reign());
                g.begin = 81;
                g.unit_amount = 1;
                g.unit_scaling = 1.0;
                g.spacing = 40;
                g.shield_scaling = 30.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::antumbra());
                g.begin = 120;
                g.unit_amount = 1;
                g.unit_scaling = 1.0;
                g.spacing = 40;
                g.shield_scaling = 30.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::vela());
                g.begin = 100;
                g.unit_amount = 1;
                g.unit_scaling = 1.0;
                g.spacing = 30;
                g.shield_scaling = 30.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::corvus());
                g.begin = 145;
                g.unit_amount = 1;
                g.unit_scaling = 1.0;
                g.spacing = 35;
                g.shield_scaling = 30.0;
                g.shields = 100.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::horizon());
                g.begin = 90;
                g.unit_amount = 2;
                g.unit_scaling = 3.0;
                g.spacing = 4;
                g.shields = 40.0;
                g.shield_scaling = 30.0;
                g
            },
            {
                let mut g = SpawnGroup::new(UnitTypes::toxopid());
                g.begin = 210;
                g.unit_amount = 1;
                g.unit_scaling = 1.0;
                g.spacing = 35;
                g.shields = 1000.0;
                g.shield_scaling = 35.0;
                g
            },
            ]));
        }
        match self.spawns.as_mut() {
            Some(s) => s,
            None => {
                self.empty = Seq::new();
                &mut self.empty
            }
        }
    }

    /// `generate(float difficulty)`
    pub fn generate(difficulty: f32) -> Seq<SpawnGroup> {
        // apply power curve to make starting sectors easier
        Self::generate_rand(Mathf::pow(difficulty, 1.12), &mut Rand::new(), false)
    }

    /// `generate(float difficulty, Rand rand, boolean attack)`
    pub fn generate_rand(difficulty: f32, rand: &mut Rand, attack: bool) -> Seq<SpawnGroup> {
        Self::generate_air(difficulty, rand, attack, false)
    }

    /// `generate(float difficulty, Rand rand, boolean attack, boolean airOnly)`
    pub fn generate_air(difficulty: f32, rand: &mut Rand, attack: bool, air_only: bool) -> Seq<SpawnGroup> {
        Self::generate_naval(difficulty, rand, attack, air_only, false)
    }

    /// `generate(float difficulty, Rand rand, boolean attack, boolean airOnly, boolean naval)`
    pub fn generate_naval(difficulty: f32, rand: &mut Rand, attack: bool, air_only: bool, naval: bool) -> Seq<SpawnGroup> {
        let quad_a = {
            let a = rand.chance(0.5);
            let b = rand.chance(0.1);
            (a, b)
        };
        let mut species: Vec<Species> = vec![
            [UnitTypes::dagger(), UnitTypes::mace(), UnitTypes::fortress(), UnitTypes::scepter(), UnitTypes::reign()],
            [UnitTypes::nova(), UnitTypes::pulsar(), UnitTypes::quasar(), UnitTypes::vela(), UnitTypes::corvus()],
            [UnitTypes::crawler(), UnitTypes::atrax(), UnitTypes::spiroct(), UnitTypes::arkyid(), UnitTypes::toxopid()],
            [UnitTypes::risso(), UnitTypes::minke(), UnitTypes::bryde(), UnitTypes::sei(), UnitTypes::omura()],
            [UnitTypes::retusa(), UnitTypes::oxynoe(), UnitTypes::cyerce(), UnitTypes::aegires(), UnitTypes::navanax()],
            [
                UnitTypes::flare(),
                UnitTypes::horizon(),
                UnitTypes::zenith(),
                if quad_a.0 { UnitTypes::quad() } else { UnitTypes::antumbra() },
                if quad_a.1 { UnitTypes::quad() } else { UnitTypes::eclipse() },
            ],
        ];

        if air_only {
            species = Structs::filter_array(&species, |v| v[0].unit_type().flying.get());
        }

        if naval {
            species = Structs::filter_array(&species, |v| v[0].unit_type().flying.get() || v[0].unit_type().naval.get());
        } else {
            species = Structs::filter_array(&species, |v| !v[0].unit_type().naval.get());
        }

        let fspec = species.clone();

        // required progression:
        // - extra periodic patterns

        let mut out: Seq<SpawnGroup> = Seq::new();

        // max reasonable wave, after which everything gets boring
        let cap: i32 = 150;

        let shield_start: f32 = 30.0;
        let shields_per_wave: f32 = 20.0 + difficulty * 30.0;
        let scaling: [f32; 5] = [1.0, 2.0, 3.0, 4.0, 5.0];

        let create_progression = |start: i32, rand: &mut Rand, out: &mut Seq<SpawnGroup>| {
            // main sequence
            let mut cur_species: Species = *Structs::random_with(rand, &fspec).unwrap();
            let mut cur_tier: i32 = 0;

            let mut i = start;
            while i < cap {
                let f = i;
                let next = rand.random_int_range(8, 16) + f2i(Mathf::lerp(5.0, 0.0, difficulty)) + cur_tier * 4;

                let shield_amount = java_fmax((i as f32 - shield_start) * shields_per_wave, 0.0);
                let space = if start == 0 { 1 } else { rand.random_int_range(1, 2) };
                let ctier = cur_tier;

                // main progression
                {
                    let mut g = SpawnGroup::new(cur_species[cur_tier.min(cur_species.len() as i32 - 1) as usize]);
                    g.unit_amount = if f == start { 1 } else { 6 / scaling[ctier as usize] as i32 };
                    g.begin = f;
                    g.end = if f + next >= cap { SpawnGroup::never } else { f + next };
                    g.max = 13;
                    g.unit_scaling = (if difficulty < 0.4 { rand.random_range(2.5, 5.0) } else { rand.random_range(1.0, 4.0) })
                        * scaling[ctier as usize];
                    g.shields = shield_amount;
                    g.shield_scaling = shields_per_wave;
                    g.spacing = space;
                    out.add(g);
                }

                // extra progression that tails out, blends in
                {
                    let mut g = SpawnGroup::new(cur_species[cur_tier.min(cur_species.len() as i32 - 1) as usize]);
                    g.unit_amount = 3 / scaling[ctier as usize] as i32;
                    g.begin = f + next - 1;
                    g.end = f + next + rand.random_int_range(6, 10);
                    g.max = 6;
                    g.unit_scaling = rand.random_range(2.0, 4.0);
                    g.spacing = rand.random_int_range(2, 4);
                    g.shields = shield_amount / 2.0;
                    g.shield_scaling = shields_per_wave;
                    out.add(g);
                }

                i += next + 1;
                if cur_tier < 3 || (rand.chance(0.05) && (difficulty as f64) > 0.8) {
                    cur_tier += 1;
                }

                // do not spawn bosses
                cur_tier = cur_tier.min(3);

                // small chance to switch species
                if rand.chance(0.3) {
                    cur_species = *Structs::random_with(rand, &fspec).unwrap();
                }
            }
        };

        create_progression(0, rand, &mut out);

        let mut step = 5 + rand.random_int(5);

        while step <= cap {
            create_progression(step, rand, &mut out);
            step += f2i(rand.random_int_range(15, 30) as f32 * Mathf::lerp(1.0, 0.5, difficulty));
        }

        let boss_wave = f2i(rand.random_int_range(50, 70) as f32 * Mathf::lerp(1.0, 0.5, difficulty));
        let boss_spacing = f2i(rand.random_int_range(25, 40) as f32 * Mathf::lerp(1.0, 0.5, difficulty));

        let boss_tier: usize = if (difficulty as f64) < 0.6 { 3 } else { 4 };

        // main boss progression
        {
            let mut g = SpawnGroup::new(Structs::random_with(rand, &species).unwrap()[boss_tier]);
            g.unit_amount = 1;
            g.begin = boss_wave;
            g.spacing = boss_spacing;
            g.end = SpawnGroup::never;
            g.max = 16;
            g.unit_scaling = boss_spacing as f32;
            g.shield_scaling = shields_per_wave;
            g.effect = Some(StatusEffects::boss());
            out.add(g);
        }

        // alt boss progression
        {
            let mut g = SpawnGroup::new(Structs::random_with(rand, &species).unwrap()[boss_tier]);
            g.unit_amount = 1;
            g.begin = boss_wave + rand.random_int_range(3, 5) * boss_spacing;
            g.spacing = boss_spacing;
            g.end = SpawnGroup::never;
            g.max = 16;
            g.unit_scaling = boss_spacing as f32;
            g.shield_scaling = shields_per_wave;
            g.effect = Some(StatusEffects::boss());
            out.add(g);
        }

        let final_boss_start = 120 + rand.random_int(30);

        // final boss waves
        {
            let mut g = SpawnGroup::new(Structs::random_with(rand, &species).unwrap()[boss_tier]);
            g.unit_amount = 1;
            g.begin = final_boss_start;
            g.spacing = boss_spacing / 2;
            g.end = SpawnGroup::never;
            g.unit_scaling = boss_spacing as f32;
            g.shields = 500.0;
            g.shield_scaling = shields_per_wave * 4.0;
            g.effect = Some(StatusEffects::boss());
            out.add(g);
        }

        // final boss waves (alt)
        {
            let mut g = SpawnGroup::new(Structs::random_with(rand, &species).unwrap()[boss_tier]);
            g.unit_amount = 1;
            g.begin = final_boss_start + 15;
            g.spacing = boss_spacing / 2;
            g.end = SpawnGroup::never;
            g.unit_scaling = boss_spacing as f32;
            g.shields = 500.0;
            g.shield_scaling = shields_per_wave * 4.0;
            g.effect = Some(StatusEffects::boss());
            out.add(g);
        }

        // add megas to heal the base.
        if attack && difficulty >= 0.5 {
            let amount = rand.random_int_range(1, 3 + f2i(difficulty * 2.0));

            for _ in 0..amount {
                let wave = rand.random_int_range(3, 20);
                let mut g = SpawnGroup::new(UnitTypes::mega());
                g.unit_amount = 1;
                g.begin = wave;
                g.end = wave;
                g.max = 16;
                out.add(g);
            }
        }

        // shift back waves on higher difficulty for a harder start
        let shift = f2i(difficulty * 14.0 - 5.0).max(0);

        for group in out.iter_mut() {
            group.begin -= shift;
            group.end -= shift;
        }

        out
    }
}
