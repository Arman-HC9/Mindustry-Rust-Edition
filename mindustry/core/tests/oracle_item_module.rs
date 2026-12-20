//! Oracle for ItemModule (save format, take rotation, toString) and ItemSeq (JSON) (golden:
//! oracle/golden/ItemModuleOracle.txt).
use arc_core::rt::jio::{DataInputStream, DataOutputStream};
use arc_core::rt::reflect::{ClassOf, FromValue, ToValue};
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use mindustry::content::items::Items;
use mindustry::core::content_loader::ContentLoader;
use mindustry::io::json_io::JsonIO;
use mindustry::type_::item_seq::ItemSeq;
use mindustry::vars::Vars;
use mindustry::world::modules::block_module::BlockModule;
use mindustry::world::modules::item_module::ItemModule;

const GOLDEN: &str = include_str!("../../../oracle/golden/ItemModuleOracle.txt");

fn name(i: Option<&'static mindustry::type_::item::Item>) -> String {
    i.map_or("null".into(), |i| i.name.clone())
}

#[test]
fn oracle_item_module() {
    Vars::set_content(ContentLoader::new());
    Items::load();
    let mut out = Vec::new();

    let m = ItemModule::new();
    m.add(Items::copper(), 5);
    m.add(Items::lead(), 3);
    m.add(Items::silicon(), 10);
    m.add(Items::dormant_cyst(), 2);
    m.remove(Items::lead(), 7);
    m.set(Items::sand(), 4);
    out.push(format!("{m} {} {} {} {}", m.total(), m.has_amount(Items::copper(), 5), m.has_amount(Items::copper(), 6), name(m.first())));
    let mut taken = String::new();
    for _ in 0..6 {
        taken.push_str(&name(m.take()));
        taken.push(' ');
    }
    out.push(format!("{taken}{}", m.total()));

    let mut bytes = Vec::new();
    m.write(&mut Writes::new(DataOutputStream::new(&mut bytes)));
    out.push(bytes.iter().map(|b| format!("{b:02x}")).collect());
    let mut r = ItemModule::new();
    r.read(&mut Reads::new(DataInputStream::new(&bytes[..])));
    out.push(format!("{r} {}", r.total()));

    let legacy: [u8; 11] = [2, 3, 0, 0, 0, 9, 1, 0, 0, 1, 0];
    let mut l = ItemModule::new();
    l.read_legacy(&mut Reads::new(DataInputStream::new(&legacy[..])), true);
    out.push(format!("{l} {}", l.total()));

    let mut s = ItemSeq::new();
    s.add_amount(Items::copper(), 3);
    s.add_amount(Items::sand(), 4);
    s.remove_amount(Items::copper(), 1);
    s.add(Items::graphite());
    let json = JsonIO::write(&s.to_value());
    out.push(format!("{json} {}", s.total));
    let back = ItemSeq::from_value(&JsonIO::read(<ItemSeq as ClassOf>::CLASS, &json));
    let seq: Vec<String> = back.to_seq().iter().map(|st| st.to_string()).collect();
    out.push(format!("[{}] {} {} {}", seq.join(", "), back.total, back.has_seq(&s), s.has_amount(Items::sand(), 5)));
    out.push(s.to_string().replace('\n', "|"));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out, golden);
}
