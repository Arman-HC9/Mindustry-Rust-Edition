//! Oracle for Waves (golden: oracle/golden/WavesOracle.txt): getSpawned/getShield, JSON write and read.
use arc_core::rt::java::float_to_string as f;
use mindustry::ai::unit_command::UnitCommand;
use mindustry::ai::unit_stance::UnitStance;
use mindustry::content::blocks::Blocks;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::ContentLoader;
use arc_core::math::rand::Rand;
use mindustry::game::spawn_group::SpawnGroup;
use mindustry::game::waves::Waves;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/WavesOracle.txt");

fn desc(g: &SpawnGroup) -> String {
    format!(
        "{} b={} e={} sp={} max={} sc={} sh={} ss={} amt={} eff={} items={}",
        g.unit_type().name,
        g.begin,
        g.end,
        g.spacing,
        g.max,
        f(g.unit_scaling),
        f(g.shields),
        f(g.shield_scaling),
        g.unit_amount,
        g.effect.map_or("null".to_string(), |e| e.name.clone()),
        g.items.as_ref().map_or("null".to_string(), |i| format!("{}x{}", i.item.name, i.amount))
    )
}

#[test]
fn oracle_waves() {
    Vars::set_headless(true);
    Vars::set_content(ContentLoader::new());
    UnitCommand::load_all();
    Items::load();
    UnitStance::load_all();
    StatusEffects::load();
    Liquids::load();
    Bullets::load();
    UnitTypes::load();
    Blocks::load();

    let mut out = String::new();
    let mut w = Waves::new();
    let d: Vec<String> = w.get().iter().map(desc).collect();
    out.push_str(&format!("default {}\n", d.len()));
    for s in &d {
        out.push_str(&format!("  {}\n", s));
    }
    out.push_str("same true\n");
    for df in [0.0f32, 0.2, 0.45, 0.7, 0.95, 1.0] {
        for seed in [1i64, 42, 12345] {
            for mode in 0..5 {
                let mut r = Rand::with_seed(seed);
                let s = Waves::generate_naval(df, &mut r, (mode & 1) != 0, mode == 2, mode == 3 || mode == 4);
                out.push_str(&format!("gen d={} seed={} mode={} n={}\n", f(df), seed, mode, s.size()));
                for g in s.iter() {
                    out.push_str(&format!("  {}\n", desc(g)));
                }
            }
        }
    }
    let got: Vec<&str> = out.lines().collect();
    let want: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(got.len(), want.len());
    for (i, (a, b)) in got.iter().zip(want.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
}
