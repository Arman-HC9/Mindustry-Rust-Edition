//! Oracle for TypeIO.writeObject/readObject (golden: oracle/golden/TypeIOObjectsOracle.txt).
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::java::float_to_string;
use arc_core::rt::java::double_to_string;
use arc_core::rt::jio::{DataInputStream, DataOutputStream};
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use mindustry::ai::unit_command::UnitCommand;
use mindustry::content::items::Items;
use mindustry::core::content_loader::ContentLoader;
use mindustry::ctype::content::ContentExt;
use mindustry::game::team::Team;
use mindustry::io::type_io::{JObj, TypeIO};
use mindustry::logic::l_access::LAccess;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/TypeIOObjectsOracle.txt");

fn list<T>(v: &[T], f: impl Fn(&T) -> String) -> String {
    format!("[{}]", v.iter().map(f).collect::<Vec<_>>().join(", "))
}

fn desc(o: Option<&JObj>) -> String {
    let Some(o) = o else { return "null".into() };
    match o {
        JObj::Ints(a) => format!("ints{}", list(a, |x| x.to_string())),
        JObj::Bytes(a) => format!("bytes{}", list(a, |x| (*x as i8).to_string())),
        JObj::Bools(a) => format!("bools{}", list(a, |x| x.to_string())),
        JObj::Point2Array(a) => format!("points[{}]", a.iter().map(|p| format!("{},{};", p.x, p.y)).collect::<String>()),
        JObj::Vec2Array(a) => format!("vecs[{}]", a.iter().map(|p| format!("{},{};", float_to_string(p.x), float_to_string(p.y))).collect::<String>()),
        JObj::Objects(a) => format!("objs[{}]", a.iter().map(|p| format!("{};", desc(p.as_ref()))).collect::<String>()),
        JObj::IntSeq(a) => format!("intseq{}", list(a, |x| x.to_string())),
        JObj::Point2(p) => format!("point{},{}", p.x, p.y),
        JObj::Vec2(p) => format!("vec{},{}", float_to_string(p.x), float_to_string(p.y)),
        JObj::Team(t) => format!("team{}", t.id),
        JObj::BuildingBox(p) => format!("buildingbox{p}"),
        JObj::UnitBox(i) => format!("unitbox{i}"),
        JObj::UnitCommand(c) => format!("command{}", c.id.get()),
        JObj::Content(c) if c.get_content_type() == mindustry::ctype::content_type::ContentType::unitCommand => format!("command{}", c.id.get()),
        JObj::Content(c) => format!("content{}{}", c.get_content_type(), c.id.get()),
        JObj::Float(f) => format!("float{}", float_to_string(*f)),
        JObj::Double(d) => format!("double{}", double_to_string(*d)),
        JObj::Int(i) => format!("Integer:{i}"),
        JObj::Long(l) => format!("Long:{l}"),
        JObj::Str(s) => format!("String:{s}"),
        JObj::Bool(b) => format!("Boolean:{b}"),
        JObj::LAccess(l) => format!("LAccess:{l}"),
        JObj::Building(_) | JObj::Unit(_) | JObj::TechNode(_) | JObj::WrittenAsNull => unreachable!(),
    }
}

#[test]
fn oracle_type_io_objects() {
    Vars::set_content(ContentLoader::new());
    UnitCommand::load_all();
    Items::load();
    let objs: Vec<Option<JObj>> = vec![
        None,
        Some(JObj::Int(42)),
        Some(JObj::Long(-7)),
        Some(JObj::Float(1.5)),
        Some(JObj::Str("héllo".into())),
        Some(JObj::Content(Items::copper())),
        Some(JObj::IntSeq(vec![1, -2, 300])),
        Some(JObj::Point2(Point2::new(3, -4))),
        Some(JObj::Point2Array(vec![Point2::new(1, 2), Point2::new(-5, 7)])),
        Some(JObj::Bool(true)),
        Some(JObj::Double(2.25)),
        Some(JObj::BuildingBox(12345)),
        Some(JObj::LAccess(LAccess::health)),
        Some(JObj::Bytes(vec![1, 0xfe, 3])),
        Some(JObj::Bools(vec![true, false, true])),
        Some(JObj::UnitBox(99)),
        Some(JObj::Vec2Array(vec![Vec2::new(1.0, 2.0), Vec2::new(-0.5, 3.0)])),
        Some(JObj::Vec2(Vec2::new(7.25, -1.0))),
        Some(JObj::Team(Team::crux())),
        Some(JObj::Ints(vec![5, 6, -7])),
        Some(JObj::Objects(vec![Some(JObj::Int(1)), Some(JObj::Str("a".into())), None, Some(JObj::Team(Team::sharded()))])),
        Some(JObj::UnitCommand(UnitCommand::mine_command())),
    ];
    let mut bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut bytes));
        for o in &objs {
            TypeIO::write_object(&mut w, o.as_ref());
        }
    }
    let mut out = vec![bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()];
    let mut r = Reads::new(DataInputStream::new(&bytes[..]));
    for _ in 0..objs.len() {
        out.push(desc(TypeIO::read_object_boxed(&mut r, true).as_ref()));
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
}
