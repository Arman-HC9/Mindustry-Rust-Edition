//! Oracle for SpawnGroup (golden: oracle/golden/SpawnGroupOracle.txt): getSpawned/getShield, JSON write and read.
use arc_core::rt::java::float_to_string as f;
use arc_core::rt::reflect::{ClassOf, FromValue, ToValue};
use arc_core::struct_::seq::Seq;
use mindustry::ai::unit_command::UnitCommand;
use mindustry::ai::unit_stance::UnitStance;
use mindustry::content::blocks::Blocks;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::ContentLoader;
use mindustry::ctype::content::ContentExt;
use mindustry::ctype::content_type::ContentType;
use mindustry::game::spawn_group::SpawnGroup;
use mindustry::game::team::Team;
use mindustry::io::json_io::JsonIO;
use mindustry::type_::item_stack::ItemStack;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/SpawnGroupOracle.txt");

fn desc(g: &SpawnGroup) -> String {
    format!(
        "{} b={} e={} sp={} max={} sc={} sh={} ss={} amt={} spawn={} eff={} items={} team={} payloads={}",
        g.unit_type().name,
        g.begin,
        g.end,
        g.spacing,
        g.max,
        f(g.unit_scaling),
        f(g.shields),
        f(g.shield_scaling),
        g.unit_amount,
        g.spawn,
        g.effect.map_or("null".to_string(), |e| e.name.clone()),
        g.items.as_ref().map_or("null".to_string(), |i| format!("{}x{}", i.item.name, i.amount)),
        g.team.map_or("null".to_string(), |t| t.id.to_string()),
        g.payloads.as_ref().map_or("null".to_string(), |p| p.iter().map(|u| u.name.clone()).collect::<Vec<_>>().join(","))
    )
}

#[test]
fn oracle_spawn_group() {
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
    for c in Vars::content().get_by(ContentType::status).iter() {
        c.find_class::<StatusEffect>().unwrap().init();
    }

    let mut a = SpawnGroup::new(UnitTypes::dagger());
    a.begin = 2;
    a.end = 20;
    a.spacing = 3;
    a.max = 6;
    a.unit_scaling = 1.5;
    a.unit_amount = 2;
    a.shields = 10.0;
    a.shield_scaling = 2.5;
    let mut b = SpawnGroup::new(UnitTypes::flare());
    b.unit_scaling = 2.0;
    b.max = 4;
    b.unit_amount = 9;
    let mut c = SpawnGroup::new(UnitTypes::mace());
    c.spacing = 0;
    c.begin = 1;
    c.unit_amount = 3;
    let mut d = SpawnGroup::new(UnitTypes::fortress());
    d.effect = Some(StatusEffects::boss());
    d.items = Some(ItemStack::new(Items::copper(), 4));
    d.team = Some(Team::malis());
    d.spawn = 77;
    d.payloads = Some(Seq::from(vec![UnitTypes::flare(), UnitTypes::dagger()]));

    let mut out = Vec::new();
    let mut s = String::from("spawned:");
    for g in [&mut a, &mut b, &mut c, &mut d] {
        s += " |";
        for w in 0..30 {
            s += &format!(" {}", g.get_spawned(w));
        }
    }
    out.push(s);
    let mut s = String::from("shield:");
    for w in [0, 1, 2, 5, 10, 25] {
        s += &format!(" {}", f(a.get_shield(w)));
    }
    out.push(format!("{s} spacing-c={}", c.spacing));
    for g in [&a, &b, &c, &d] {
        let json = JsonIO::write(&g.to_value());
        out.push(format!("json {json}"));
        let back = SpawnGroup::from_value(&JsonIO::read(<SpawnGroup as ClassOf>::CLASS, &json));
        out.push(format!("back {} equals={}", desc(&back), back == *g));
    }
    let legacy = [
        "{type:dagger,effect:8}",
        "{type:dagger,effect:3}",
        "{type:nova,effect:overdrive,amount:2,begin:5}",
        "{type:nope}",
        "{}",
        "{type:crawler,effect:\"nonexistent\",items:{item:silicon,amount:7},team:2,payloads:[flare,nope,mace]}",
        "{type:poly,scaling:3,shields:1.5,shieldScaling:0.5,max:9,spawn:5,end:12}",
    ];
    for j in legacy {
        let g = SpawnGroup::from_value(&JsonIO::read(<SpawnGroup as ClassOf>::CLASS, j));
        out.push(format!("read {j} -> {}", desc(&g)));
    }
    out.push(format!("equals {} {} {} {} {}", a == a.copy(), a == b, a.can_spawn(5), d.can_spawn(77), d.can_spawn(1)));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
