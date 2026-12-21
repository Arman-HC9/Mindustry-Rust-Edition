// no Java equivalent: a diagnostic for save files (its Java twin loads the same file with the original game)

//! `mindustry-tools dump-save <file>...`: loads each save and prints a summary of the world (tiles, buildings, units, rules) plus a hash of
//! every region of the save format as it would be written back. The output is meant to be compared line by line with the one of the Java
//! game for the same file (`SaveDump.java` of the save tests): a difference is a loading or writing bug of the port.

use std::collections::BTreeMap;

use arc_core::files::fi::Fi;
use arc_core::rt::jio::DataOutputStream;
use mindustry::gen_::Groups;
use mindustry::io::save_io::SaveIO;
use mindustry::vars::Vars;

use crate::tools::headless_setup;

fn region(f: impl FnOnce(&mut DataOutputStream<Vec<u8>>) -> std::io::Result<()>) -> String {
    let mut out = DataOutputStream::new(Vec::<u8>::new());
    match f(&mut out) {
        Ok(()) => {
            let bytes = out.into_inner();
            let mut h: i64 = 0;
            for b in &bytes {
                h = h.wrapping_mul(31).wrapping_add(*b as i64);
            }
            format!("{}:{}", bytes.len(), h)
        }
        Err(e) => format!("error {e}"),
    }
}

/// `dump-save`
pub fn main(args: &[String]) {
    headless_setup::setup();
    for path in args {
        let file = Fi::new(path);
        if let Err(e) = SaveIO::load(&file) {
            println!("{path}: LOAD FAILED {}", e.0);
            continue;
        }
        let state = Vars::state();
        let world = Vars::world();
        let mut sb = String::new();
        sb += &format!("file {}\n", file.name());
        sb += &format!("size {}x{}\n", world.width(), world.height());
        sb += &format!("wave {} wavetime {} tick {}\n", state.wave, arc_core::rt::java::float_to_string(state.wavetime), arc_core::rt::java::float_to_string(state.tick as f32));
        sb += &format!("sector {}\n", state.rules.sector.as_ref().map(|s| format!("{}-{}", s.planet.name, s.id)).unwrap_or_else(|| "none".into()));

        let (mut th, mut builds) = (0i64, 0);
        let mut blocks: BTreeMap<String, i32> = BTreeMap::new();
        for t in world.tiles().iter() {
            th = th.wrapping_mul(31).wrapping_add(t.floor_id() as i64);
            th = th.wrapping_mul(31).wrapping_add(t.overlay_id() as i64);
            th = th.wrapping_mul(31).wrapping_add(t.block_id() as i64);
            th = th.wrapping_mul(31).wrapping_add(t.data.get() as i64);
            if let Some(b) = t.build() {
                if !std::ptr::eq(b.tile().as_ref(), t.as_ref()) {
                    continue;
                }
                builds += 1;
                *blocks.entry(b.block().name.clone()).or_default() += 1;
            }
        }
        sb += &format!("tiles {th} builds {builds}\n");
        let mut bl: Vec<String> = blocks.iter().map(|(k, v)| format!("{k}={v}")).collect();
        bl.sort();
        sb += &format!("blocks {}\n", bl.join(","));

        let mut units: BTreeMap<String, i32> = BTreeMap::new();
        Groups::unit().each(|u| {
            *units.entry(format!("{}@{}", u.type_().name, u.team().id)).or_default() += 1;
        });
        let mut ul: Vec<String> = units.iter().map(|(k, v)| format!("{k}={v}")).collect();
        ul.sort();
        sb += &format!("units {}\n", ul.join(","));
        sb += &format!("groups bullet {} weather {} build {}\n", Groups::bullet().size(), Groups::weather().size(), Groups::build().size());

        if std::env::var_os("SAVE_TRACE").is_some() {
            let team = mindustry::game::team::Team::sharded();
            sb += &format!("cap {} unitcapdata {} variable {} rulescap {}\n", mindustry::entities::units_class::Units::get_cap(team), team.data().unit_cap.get(), state.rules.unit_cap_variable, state.rules.unit_cap);
        }
        if std::env::var_os("BUILD_TRACE").is_some() {
            for t in world.tiles().iter() {
                if let Some(b) = t.build() {
                    if !std::ptr::eq(b.tile().as_ref(), t.as_ref()) {
                        continue;
                    }
                    let mut bytes: Vec<u8> = Vec::new();
                    {
                        let mut wr = arc_core::util::io::writes::Writes::new(DataOutputStream::new(&mut bytes));
                        b.write_all(&mut wr);
                    }
                    let mut h: i64 = 0;
                    for x in &bytes {
                        h = h.wrapping_mul(31).wrapping_add(*x as i64);
                    }
                    sb += &format!("b {} {} {} {}:{}\n", t.x.get(), t.y.get(), b.block().name, bytes.len(), h);
                }
            }
        }
        let w = SaveIO::get_save_writer();
        sb += &format!("region content {}\n", region(|o| w.write_content_header(o)));
        sb += &format!("region map {}\n", region(|o| w.write_map(o)));
        sb += &format!("region entities {}\n", region(|o| w.write_entities(o)));
        sb += &format!("region markers {}\n", region(|o| w.write_markers(o)));
        sb += &format!("region custom {}\n", region(|o| w.write_custom_chunks(o, false)));
        println!("{sb}");
    }
}
