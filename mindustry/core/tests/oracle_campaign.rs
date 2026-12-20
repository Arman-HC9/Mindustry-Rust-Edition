//! Oracle for the campaign content (golden: oracle/golden/CampaignOracle.txt): planets, sectors, presets, tech trees.
use arc_core::core::Core;
use arc_core::math::geom::vec3::Vec3;
use arc_core::rt::java::float_to_string as f;
use arc_core::settings::Settings;
use mindustry::content::tech_tree::TechTree;
use mindustry::core::content_loader::ContentLoader;
use mindustry::ctype::content::{ContentExt, ContentT};
use mindustry::ctype::content_type::ContentType;
use mindustry::ctype::unlockable_content::{UnlockableContent, UnlockableT};
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/CampaignOracle.txt");

fn v3(v: &Vec3) -> String {
    format!("{},{},{}", f(v.x), f(v.y), f(v.z))
}

fn uname(c: &dyn ContentT) -> String {
    c.find_class::<UnlockableContent>().unwrap().name.clone()
}

fn name(c: &dyn ContentT) -> String {
    format!("{}:{}", c.get_content_type().name(), uname(c))
}

#[test]
fn oracle_campaign() {
    Vars::set_headless(true);
    Vars::set_content(ContentLoader::new());
    ContentLoader::create_base_content();
    Core::set_settings(Settings::new());

    for p in Vars::content().planets() {
        let c: &dyn ContentT = p;
        c.init();
    }

    let mut out: Vec<String> = Vec::new();
    for p in Vars::content().planets() {
        let gen_name = match p.generator.get() {
            None => "null".to_string(),
            Some(g) => g.class_name().to_string(),
        };
        out.push(format!(
            "planet {} id={} parent={} radius={} orbitRadius={} totalRadius={} orbitTime={} orbitOffset={} sectors={} approx={} children={} solar={} env={} start={} clip={} core={} gen={} tech={} vanilla={} unlocked={}",
            p.name,
            p.id.get(),
            p.parent.get().map_or("null".to_string(), |x| x.name.clone()),
            f(p.radius.get()),
            f(p.orbit_radius.get()),
            f(p.total_radius.get()),
            f(p.orbit_time.get()),
            f(p.orbit_offset.get()),
            p.sectors.borrow().len(),
            f(p.sector_approx_radius.get()),
            p.children.borrow().len(),
            p.solar_system.get().unwrap().name,
            p.default_env.get(),
            p.start_sector.get(),
            f(p.clip_radius.get()),
            p.default_core.get().unwrap().block().name,
            gen_name,
            p.tech_tree.get().map_or("null".to_string(), |t| uname(t.content)),
            p.allow_campaign_rules.get(),
            p.always_unlocked.get(),
        ));
        let sectors = p.sectors.borrow().clone();
        for (i, s) in sectors.iter().enumerate() {
            let mut line = format!(
                "sector {}#{} tile={} edges={} v={} threat={} enemy={} preset={} shield={} size={}",
                p.name,
                s.id,
                s.tile.id,
                s.tile.edge_count,
                v3(&s.tile.v),
                f(s.threat.get()),
                s.generate_enemy_base.get(),
                s.preset.get().map_or("null".to_string(), |x| x.name.clone()),
                s.shield_target.borrow().as_ref().map_or("null".to_string(), |x| x.id.to_string()),
                s.get_size()
            );
            if !s.tile.corners.is_empty() {
                line += &format!(
                    " rect={},{},{},{},{} plane={}",
                    f(s.rect.radius),
                    f(s.rect.rotation),
                    v3(&s.rect.center),
                    v3(&s.rect.top),
                    v3(&s.rect.right),
                    f(s.plane.d)
                );
            }
            if i % 7 == 0 || s.preset.get().is_some() || s.generate_enemy_base.get() || sectors.len() < 5 {
                out.push(line);
            }
        }
    }

    for p in Vars::content().sectors() {
        out.push(format!(
            "preset {} id={} planet={} sector={} orig={} diff={} wave={} req={} hidden={} last={} alwaysUnlocked={} credit={} loadout={} override={} nolight={} attackAfter={} startMult={} shields={} file={}",
            p.name,
            p.id.get(),
            p.planet.get().unwrap().name,
            p.sector().id,
            p.original_position.get(),
            f(p.difficulty.get()),
            p.capture_wave.get(),
            p.require_unlock.get(),
            p.show_hidden.get(),
            p.is_last_sector.get(),
            p.always_unlocked.get(),
            p.credit.borrow().clone().unwrap_or("null".to_string()),
            p.add_starting_items.get(),
            p.override_launch_defaults.get(),
            p.no_lighting.get(),
            p.attack_after_waves.get(),
            f(p.start_wave_time_multiplier.get()),
            p.shield_sectors.borrow().len(),
            if p.generator().map.is_none() { "null" } else { "map" },
        ));
    }

    out.push(format!("tree all={} roots={}", TechTree::all().len(), TechTree::roots().len()));
    for n in TechTree::all() {
        let mut s = format!(
            "node {} depth={} parent={} root={} name={} req={} planet={} children={} items=",
            name(n.content),
            n.depth.get(),
            n.parent.get().map_or("null".to_string(), |p| uname(p.content)),
            n.root_node.map_or("null".to_string(), |p| uname(p.content)),
            n.name.borrow().clone().unwrap_or("null".to_string()),
            n.requires_unlock.get(),
            n.planet.get().map_or("null".to_string(), |p| p.name.clone()),
            n.children.borrow().len()
        );
        for st in n.requirements.borrow().iter() {
            s += &format!("{}x{},", st.item.name, st.amount);
        }
        s += " obj=";
        for o in n.objectives.borrow().iter() {
            s += &format!("{};", o.java_to_string());
        }
        out.push(s);
    }

    for c in Vars::content().get_by(ContentType::block).iter() {
        let u = c.find_class::<UnlockableContent>().unwrap();
        if u.tech_node.get().is_some() && u.tech_nodes.borrow().len() > 1 {
            out.push(format!("multi {} {}", u.name, u.tech_nodes.borrow().len()));
        }
    }
    for t in [ContentType::block, ContentType::unit, ContentType::item, ContentType::liquid] {
        for c in Vars::content().get_by(t).iter() {
            let u = c.find_class::<UnlockableContent>().unwrap();
            if !u.shown_planets.borrow().is_empty() || !u.database_tabs.borrow().is_empty() {
                let tabs = u.database_tabs.borrow();
                out.push(format!(
                    "shown {} planets={} tabs={} tab0={}",
                    u.name,
                    u.shown_planets.borrow().len(),
                    tabs.len(),
                    tabs.first().map_or("-".to_string(), |t| uname(*t as &dyn ContentT))
                ));
            }
        }
    }

    let want: Vec<&str> = GOLDEN.lines().filter(|l| !l.contains('\u{1b}')).collect();
    assert_eq!(out.len(), want.len(), "line count");
    for (i, (a, b)) in out.iter().zip(want.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
}

#[allow(dead_code)]
fn _unused(_: &dyn UnlockableT) {}
