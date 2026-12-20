//! Oracle for StatusEffects.load() (golden: oracle/golden/StatusEffectsOracle.txt): fields of every effect, the
//! affinity/opposite sets after init().
use arc_core::rt::java::float_to_string as f;
use mindustry::content::status_effects::StatusEffects;
use mindustry::core::content_loader::ContentLoader;
use mindustry::ctype::content::ContentExt;
use mindustry::ctype::content_type::ContentType;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/StatusEffectsOracle.txt");

fn names(list: &[&'static StatusEffect]) -> String {
    let mut l: Vec<&StatusEffect> = list.to_vec();
    l.sort_by_key(|e| e.id.get());
    l.iter().map(|e| e.name.clone()).collect::<Vec<_>>().join(",")
}

#[test]
fn oracle_status_effects() {
    Vars::set_content(ContentLoader::new());
    StatusEffects::load();
    let all: Vec<&'static StatusEffect> =
        Vars::content().get_by(ContentType::status).iter().map(|c| c.find_class::<StatusEffect>().unwrap()).collect();
    for e in &all {
        e.init();
    }
    let mut out = Vec::new();
    for e in &all {
        out.push(format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} [{}] [{}]",
            e.id.get(),
            e.name,
            f(e.damage_multiplier.get()),
            f(e.health_multiplier.get()),
            f(e.speed_multiplier.get()),
            f(e.reload_multiplier.get()),
            f(e.build_speed_multiplier.get()),
            f(e.drag_multiplier.get()),
            f(e.transition_damage.get()),
            e.disarm.get(),
            f(e.damage.get()),
            f(e.interval_damage_time.get()),
            f(e.interval_damage.get()),
            e.interval_damage_pierce.get(),
            f(e.effect_chance.get()),
            e.permanent.get(),
            e.reactive.get(),
            e.dynamic.get(),
            e.show.get(),
            e.color.get(),
            e.effect.get().id,
            e.apply_effect.get().id,
            e.apply_color.get(),
            e.outline.get(),
            e.all_database_tabs.get(),
            names(&e.affinities.borrow()),
            names(&e.opposites.borrow())
        ));
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out, golden);
}
